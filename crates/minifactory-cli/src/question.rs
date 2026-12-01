//! `minifactory question`: an agent session asks the human, and the human answers
//! (DEC-0017). Both write locally; `sync` sends them.

use anyhow::Result;
use minifactory_model::{
    EntityKind, Question, QuestionEvent, QuestionId, Role, Session, SessionEnd, SessionId, Snapshot,
};
use minifactory_store::{Record, Store};
use serde_json::json;

use crate::actor::{Actor, require_human};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::run::SESSION_VAR;
use crate::shown;
use crate::time::utc;
use crate::write::{Fault, now, retried, writer};

const ASK: &str = "cannot ask a question";

/// What a command that writes from an agent session says in the session checks: the
/// failure, what comes from the session, and what the agent does to fix it.
pub struct FromSession {
    pub what: String,
    /// "a question", as in "a question comes from a live session".
    pub subject: &'static str,
    /// "ask", as in "ask from the agent session minifactory run launched".
    pub verb: &'static str,
}

impl FromSession {
    fn ask() -> Self {
        Self {
            what: ASK.to_owned(),
            subject: "a question",
            verb: "ask",
        }
    }
}

/// The session this process runs in, as `run` named it.
pub fn session_of_env(from: &FromSession) -> Result<SessionId, Failure> {
    let FromSession {
        what,
        subject,
        verb,
    } = from;
    let Some(value) = std::env::var_os(SESSION_VAR) else {
        return Err(Failure::new(
            what,
            format!("{SESSION_VAR} is not set: {subject} comes from a session that run launched"),
            Some(format!(
                "{verb} from the agent session minifactory run launched"
            )),
        ));
    };
    let value = value.to_string_lossy();
    value.parse::<SessionId>().map_err(|err| {
        Failure::new(
            what,
            format!("{SESSION_VAR}={value:?} is not a session identifier: {err}"),
            Some(format!(
                "{verb} from the agent session minifactory run launched"
            )),
        )
    })
}

/// The session a command writes from: it exists, has not ended, and runs `role`, so
/// its mission is the one the agent works on.
pub fn live_session(
    store: &Store,
    id: SessionId,
    role: Role,
    from: &FromSession,
) -> Result<Session, Fault> {
    let FromSession { what, subject, .. } = from;
    let fix = || Some(format!("minifactory show {id}"));
    let Some(entry) = store.read::<Session>(id)? else {
        return Err(Failure::new(
            what,
            format!("{SESSION_VAR} names {id}, which does not exist in this repository"),
            Some("minifactory list sessions".to_owned()),
        )
        .into());
    };
    let session = entry.snapshot;
    let why = match session.end {
        Some(SessionEnd::Ended { .. }) => Some(format!(
            "{id} has ended: {subject} comes from a live session"
        )),
        Some(SessionEnd::Lost { .. }) => Some(format!(
            "{id} was lost: {subject} comes from a live session"
        )),
        None if session.role != role => Some(format!(
            "{id} is a session of the {}, and this session's role is {role}",
            session.role
        )),
        None => None,
    };
    match why {
        // A session of another role is a refusal; an ended one is a failure.
        Some(why) if session.role != role && session.end.is_none() => {
            Err(Failure::new(what, why, fix()).refused().into())
        }
        Some(why) => Err(Failure::new(what, why, fix()).into()),
        None => Ok(session),
    }
}

/// What `question ask` was given, as written.
pub struct Asking {
    pub text: String,
    pub options: Vec<String>,
    pub scope: Option<String>,
    pub links: Vec<String>,
    pub blocking: Option<String>,
}

pub fn ask(asking: &Asking) -> Result<Output> {
    let Asking { text, options, .. } = asking;
    let (text, options) = (text.as_str(), options.clone());
    let role = match Actor::from_env()? {
        Actor::Human => {
            return Err(Failure::new(
                ASK,
                "a human decides and does not ask: a question comes from an agent session (DEC-0017)",
                Some("answer an agent's question with minifactory answer <QST-ID> <TEXT>".to_owned()),
            )
            .refused()
            .into());
        }
        Actor::Agent(role) => role,
    };
    let from = FromSession::ask();
    let session = session_of_env(&from)?;
    let rule = |err| {
        Failure::new(
            ASK,
            err,
            Some("minifactory question ask <TEXT> [--option <TEXT>]...".to_owned()),
        )
    };
    // Before the lock and the counter, so a refused question allocates nothing.
    Question::check(role, text, &options).map_err(rule)?;
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let question = retried(ASK, "minifactory list questions", || {
        let live = live_session(writer.store(), session, role, &from)?;
        let id = writer.allocate::<QuestionId>(role)?;
        let question = Question::ask(
            id,
            live.mission,
            session,
            role,
            text,
            options.clone(),
            now(),
        )
        .map_err(rule)?;
        writer.append::<Question>(id, None, &Record::Created(question.clone()), role)?;
        Ok(question)
    })?;
    Ok(Output::new(
        vec![format!(
            "question {} asked {} {} {}",
            question.id,
            shown::mission_word(question.mission),
            shown::session_word(question.session),
            question.first_line()
        )],
        json!({
            "id": question.id.to_string(),
            "mission": question.mission.map(|id| id.to_string()),
            "session": question.session.map(|id| id.to_string()),
            "state": question.state().as_str(),
        }),
    )
    .with_human(vec![
        crate::ui::ok(&format!(
            "{} asked  on {} by {}",
            question.id,
            shown::mission_word(question.mission),
            shown::session_word(question.session)
        )),
        crate::ui::note(question.first_line()),
    ]))
}

/// The question an answer is for, once the gate and the text are checked.
fn answerable(actor: Actor, input: &str, text: &str) -> Result<QuestionId, Failure> {
    require_human(actor, "answer")?;
    let id: QuestionId = shown::parse(input, EntityKind::Question)?;
    if text.trim().is_empty() {
        return Err(Failure::new(
            format!("cannot answer {id}"),
            "an answer cannot be blank",
            Some(format!("minifactory answer {id} <TEXT>")),
        ));
    }
    Ok(id)
}

pub fn answer(input: &str, text: &str) -> Result<Output> {
    let id = answerable(Actor::from_env()?, input, text)?;
    answered(&crate::init::open()?, id, text).map(crate::sync::unsent)
}

/// [`answer`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn answer_in(store: &Store, actor: Actor, input: &str, text: &str) -> Result<Output> {
    answered(store, answerable(actor, input, text)?, text)
}

fn answered(store: &Store, id: QuestionId, text: &str) -> Result<Output> {
    let what = format!("cannot answer {id}");
    let writer = writer(store)?;
    let fix = format!("minifactory show {id}");
    let question = retried(&what, &fix, || {
        let Some(entry) = writer.store().read::<Question>(id)? else {
            return Err(shown::missing(&id, EntityKind::Question).into());
        };
        if let Some(answer) = &entry.snapshot.answer {
            return Err(Failure::new(
                &what,
                format!(
                    "it was already answered at {}: a question is answered once",
                    utc(answer.at)
                ),
                Some(fix.clone()),
            )
            .into());
        }
        let event = QuestionEvent::Answered {
            at: now(),
            text: text.to_owned(),
        };
        let after = entry.snapshot.apply(&event)?;
        writer.append::<Question>(
            id,
            Some(entry.head),
            &Record::Event(event),
            role_of(Actor::Human),
        )?;
        Ok(after)
    })?;
    let at = question.answer.as_ref().map(|answer| answer.at);
    Ok(Output::new(
        vec![
            format!(
                "question {id} {} {}",
                question.state(),
                at.map_or_else(String::new, utc)
            )
            .trim_end()
            .to_owned(),
        ],
        json!({
            "id": id.to_string(),
            "state": question.state().as_str(),
            "answered_at": at.map(|at| at.as_unix_seconds()),
        }),
    )
    .with_human(vec![crate::ui::ok(&format!(
        "{id} {}  {}",
        question.state(),
        at.map_or_else(String::new, utc)
    ))]))
}
