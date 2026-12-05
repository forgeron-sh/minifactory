//! `minifactory question`: an agent session asks the human, and the human answers
//! (DEC-0017). Both are written to the project's server.

use crate::state::Store;
use anyhow::Result;
use minifactory_model::note::{NoteAuthor, NoteError, NoteScope};
use minifactory_model::{
    Declaration, EntityKind, FixId, MissionId, MissionSnapshot, MissionState, Question,
    QuestionError, QuestionEvent, QuestionId, Role, Route, Session, SessionEnd, SessionId,
    Snapshot, Timestamp,
};
use minifactory_store::Record;
use serde_json::json;

use crate::actor::{Actor, require_human};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::note::{
    check_scope_exists, parse_link, parse_scope, place_of, point_at, scope_refusal, scope_text,
    usage_with,
};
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
    /// What the rules write after a command that has no session of its own to name: a
    /// verdict.
    pub fn rules() -> Self {
        Self {
            what: "cannot write what the rules proposed".to_owned(),
            subject: "what a rule writes",
            verb: "run the command",
        }
    }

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
    pub assumption: Option<String>,
}

const ASK_FIX: &str = "minifactory question ask <TEXT> [--option <TEXT>]... [--scope <SCOPE>] [--link <LINK>]... [--blocking <true|false>] [--assumption <TEXT>]";

/// A refusal of the model at asking: of who you are is exit 3, the rest exit 1.
fn rule(error: QuestionError) -> Failure {
    let refused = matches!(
        error,
        QuestionError::NotAnAgent { .. }
            | QuestionError::Note(
                NoteError::NotItsMission { .. }
                    | NoteError::NotItsInitiative { .. }
                    | NoteError::ProjectScope { .. }
            )
    );
    let failure = Failure::new(ASK, error, Some(ASK_FIX.to_owned()));
    if refused { failure.refused() } else { failure }
}

/// [`rule`] for a refusal met with the store open: a refusal at an initiative also says
/// whether it exists and is active.
fn rule_in(store: &Store, error: QuestionError) -> Failure {
    // Every other refusal says all it has to without the store.
    if let QuestionError::Note(note) = error {
        return scope_refusal(store, ASK, ASK_FIX, note);
    }
    rule(error)
}

fn parse_blocking(input: &str) -> Result<bool, Failure> {
    match input {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(usage_with(
            ASK,
            format!("--blocking {other:?} is neither true nor false"),
            ASK_FIX,
        )),
    }
}

fn with_assumption(
    question: Question,
    assumption: Option<&str>,
) -> Result<Question, QuestionError> {
    match assumption {
        Some(assumption) => question.assuming(assumption),
        None => Ok(question),
    }
}

pub fn ask(asking: &Asking) -> Result<Output> {
    let Asking {
        text,
        options,
        scope,
        links,
        blocking,
        assumption,
    } = asking;
    let actor = Actor::from_env()?;
    let role = role_of(actor);
    // What makes no sense is exit 2, before anything is read.
    let scope = scope
        .as_deref()
        .map(|input| parse_scope(ASK, ASK_FIX, input))
        .transpose()?;
    let links = links
        .iter()
        .map(|link| parse_link(ASK, ASK_FIX, link))
        .collect::<Result<Vec<_>, _>>()?;
    let blocking = blocking.as_deref().map(parse_blocking).transpose()?;
    if actor == Actor::Human && scope.is_none() {
        return Err(usage_with(
            ASK,
            "the human asks at a scope: pass --scope project, --scope <MIS-ID> or --scope <DLV-ID>",
            ASK_FIX,
        )
        .into());
    }
    // An agent asks from the session `run` launched; the human has none.
    let from = FromSession::ask();
    let session = match actor {
        Actor::Human => None,
        Actor::Agent(_) => Some(session_of_env(&from)?),
    };
    // Before the lock and the counter, so a refused question allocates nothing.
    Question::check_content(text, options).map_err(rule)?;
    let store = crate::init::open()?;
    // No loop runs on this machine since DEC-0110, so what passed its delay is assumed by
    // whoever next writes to the questions; a server tick is the follow-up.
    assume_due(&store)?;
    let writer = writer(&store)?;
    let question = retried(ASK, "minifactory list questions", || {
        let (author, place) = match session {
            Some(id) => {
                let live = live_session(writer.store(), id, role, &from)?;
                (
                    NoteAuthor {
                        role,
                        session: Some(id),
                    },
                    live.mission
                        .map(|mission| place_of(writer.store(), mission))
                        .transpose()?,
                )
            }
            None => (
                NoteAuthor {
                    role,
                    session: None,
                },
                None,
            ),
        };
        let scope = match (scope, place) {
            (Some(scope), _) => scope,
            (None, Some(place)) => NoteScope::Mission(place.mission),
            (None, None) => {
                return Err(
                    usage_with(ASK, "a question needs a scope: pass --scope", ASK_FIX).into(),
                );
            }
        };
        // What can block is an agent at its own mission: its calls from before this
        // option keep their meaning.
        let blocking = blocking.unwrap_or_else(|| {
            place.is_some_and(|place| scope == NoteScope::Mission(place.mission))
        });
        // Everything the model checks, before the counter moves.
        Question::write(
            QuestionId::new(u32::MAX),
            author,
            place,
            scope,
            blocking,
            links.clone(),
            text,
            options.clone(),
            now(),
        )
        .and_then(|question| with_assumption(question, assumption.as_deref()))
        .map_err(|error| rule_in(writer.store(), error))?;
        check_scope_exists(ASK, writer.store(), scope)?;
        for link in &links {
            point_at(ASK, writer.store(), link)?;
        }
        let id = writer.allocate::<QuestionId>(role)?;
        let question = Question::write(
            id,
            author,
            place,
            scope,
            blocking,
            links.clone(),
            text,
            options.clone(),
            now(),
        )
        .and_then(|question| with_assumption(question, assumption.as_deref()))
        .map_err(rule)?;
        writer.append::<Question>(id, None, &Record::Created(question.clone()), role)?;
        Ok(question)
    })?;
    // The rules run once, under the same lock, after the question is written (DEC-0050).
    let ran = crate::rules::run_after(&writer, actor, session, &from);
    let scope = scope_text(question.scope());
    let session = shown::session_word(question.session);
    let mut output = Output::new(
        vec![format!(
            "question {} asked {scope} {session} {}",
            question.id,
            question.first_line()
        )],
        json!({
            "id": question.id.to_string(),
            "mission": question.mission.map(|id| id.to_string()),
            "session": question.session.map(|id| id.to_string()),
            "state": question.state().as_str(),
            "scope": scope,
            "blocking": question.blocking,
            "links": question.links.iter().map(ToString::to_string).collect::<Vec<_>>(),
        }),
    )
    .with_human(vec![
        crate::ui::ok(&format!("{} asked  on {scope} by {session}", question.id)),
        crate::ui::note(question.first_line()),
    ]);
    ran.add_to(&mut output, true);
    Ok(output)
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
    answered(&crate::init::open()?, id, text)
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

/// The routed agent's two steps, `answer --from-record` and `decline`: the author's, and
/// the human has `answer` for its own.
fn routed(what: &str, input: &str, command: &str) -> Result<QuestionId, Failure> {
    let actor = Actor::from_env()?;
    if actor != Actor::Agent(Role::Author) {
        return Err(Failure::new(
            what,
            format!("{command} is a step of the author's session, and this actor is {actor}"),
            Some("the human answers with minifactory answer <ID> <TEXT>".to_owned()),
        )
        .refused());
    }
    shown::parse(input, EntityKind::Question)
}

fn routed_write(id: QuestionId, what: &str, event: impl Fn() -> QuestionEvent) -> Result<Question> {
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let fix = format!("minifactory show {id}");
    Ok(retried(what, &fix, || {
        let Some(entry) = writer.store().read::<Question>(id)? else {
            return Err(shown::missing(&id, EntityKind::Question).into());
        };
        let event = event();
        let after = entry.snapshot.apply(&event)?;
        writer.append::<Question>(id, Some(entry.head), &Record::Event(event), Role::Author)?;
        Ok(after)
    })?)
}

fn routed_output(question: &Question, what: &str) -> Output {
    let by = question.answer.as_ref().map(|answer| answer.by.as_str());
    Output::new(
        vec![format!("question {} {what}", question.id)],
        json!({
            "id": question.id.to_string(),
            "state": question.state().as_str(),
            "answered_by": by,
            "route": question.route().map(|route| match route {
                Route::Agent(role) => role.to_string(),
                Route::Human => "human".to_owned(),
            }),
        }),
    )
}

pub fn answer_from_record(input: &str, text: &str, reference: &str) -> Result<Output> {
    let what = "cannot answer a question from the record";
    let id = routed(what, input, "question answer")?;
    let question = routed_write(id, what, || QuestionEvent::AnsweredFromRecord {
        at: now(),
        text: text.to_owned(),
        reference: reference.to_owned(),
    })?;
    Ok(routed_output(&question, "answered from the record"))
}

pub fn decline(input: &str, reason: &str) -> Result<Output> {
    let what = "cannot decline a question";
    let id = routed(what, input, "question decline")?;
    let question = routed_write(id, what, || QuestionEvent::Declined {
        at: now(),
        reason: reason.to_owned(),
    })?;
    Ok(routed_output(&question, "passed to the human"))
}

/// The questions whose delay has passed at `now`: what the orchestrator assumes.
pub fn due(questions: &[Question], delay_days: u32, now: Timestamp) -> Vec<QuestionId> {
    questions
        .iter()
        .filter(|question| question.assumption_due(delay_days, now))
        .map(|question| question.id)
        .collect()
}

/// Becomes `assumed` every question of the store whose delay has passed (DEC-0066), as the
/// human the orchestrator acts for. The delay counts from when the question was asked, so
/// an orchestrator that restarts assumes what it would have assumed.
pub fn assume_due(store: &Store) -> Result<Vec<QuestionId>, Failure> {
    let what = "cannot assume the questions whose delay has passed";
    let delay = store
        .settings()
        .map_err(|err| Failure::store(what, &err))?
        .flow
        .question_delay_days;
    let at = now();
    let mut questions = Vec::new();
    for id in store
        .list::<QuestionId>()
        .map_err(|err| Failure::store(what, &err))?
        .ids
    {
        if let Some(entry) = store
            .read::<Question>(id)
            .map_err(|err| Failure::store(what, &err))?
        {
            questions.push(entry.snapshot);
        }
    }
    let due = due(&questions, delay, at);
    if due.is_empty() {
        return Ok(due);
    }
    let writer = writer(store)?;
    let mut assumed = Vec::new();
    for id in due {
        let fix = format!("minifactory show {id}");
        let done = retried(what, &fix, || {
            let Some(entry) = writer.store().read::<Question>(id)? else {
                return Ok(false);
            };
            // Answered since it was read: nothing to assume.
            if !entry.snapshot.assumption_due(delay, at) {
                return Ok(false);
            }
            let event = QuestionEvent::Assumed { at };
            entry.snapshot.apply(&event)?;
            writer.append::<Question>(
                id,
                Some(entry.head),
                &Record::Event(event),
                role_of(Actor::Human),
            )?;
            Ok(true)
        })?;
        if done {
            assumed.push(id);
        }
    }
    Ok(assumed)
}

const CONTRADICT_FIX: &str = "minifactory question contradict <QST-ID> <TEXT>";

/// What came of a contradiction for the missions that relied on the assumption.
#[derive(Default)]
struct Sent {
    /// Back to running, in a round of fix.
    back: Vec<MissionId>,
    /// Merged already: the work needs a new mission.
    merged: Vec<MissionId>,
    /// Still running: they read the answer in their next session.
    running: Vec<MissionId>,
    /// In problem or held: a human decides what becomes of them, and should know.
    stopped: Vec<MissionId>,
}

/// The end of the latest session of each mission, from the sessions of the store.
fn last_activity(
    store: &Store,
    mission: MissionId,
    what: &str,
) -> Result<Option<Timestamp>, Failure> {
    let listing = store
        .list::<SessionId>()
        .map_err(|err| Failure::store(what, &err))?;
    let mut latest = None;
    for id in listing.ids {
        let Some(entry) = store
            .read::<Session>(id)
            .map_err(|err| Failure::store(what, &err))?
        else {
            continue;
        };
        let session = entry.snapshot;
        if session.mission != Some(mission) {
            continue;
        }
        let end = session.end.map_or(session.last_heartbeat, |end| {
            end.at().max(session.last_heartbeat)
        });
        latest = latest.max(Some(end));
    }
    Ok(latest)
}

fn contradiction_title(question: &Question) -> String {
    format!(
        "{} was contradicted: rework what relied on the assumption",
        question.id
    )
}

fn contradiction_body(question: &Question, answer: &str) -> String {
    let assumed = question
        .superseded
        .as_ref()
        .map_or("", |assumed| assumed.text.as_str());
    format!(
        "The question {} was assumed after its delay, and the work went on with that assumption.\n\n\
         Question: {}\n\nAssumed: {assumed}\n\nThe human's answer: {answer}\n\n\
         Rework what this mission did on the assumption so that it follows the answer, and \
         make the checks pass (minifactory checks).\n",
        question.id,
        question.text.trim()
    )
}

/// Sends `mission` back to running in a round of fix, written as the human.
fn send_back(
    store: &Store,
    mission: MissionId,
    question: &Question,
    answer: &str,
) -> Result<(), Failure> {
    let what = format!("cannot send {mission} back after {}", question.id);
    let fix = format!("minifactory show {mission}");
    let writer = writer(store)?;
    let declaration = |item: FixId| Declaration::Contradict {
        question: question.id,
        fix: item,
        title: contradiction_title(question),
        body: contradiction_body(question, answer),
    };
    retried(&what, &fix, || {
        let read = crate::mission::board(writer.store(), mission, &what)?;
        // Checked first on an identifier no counter reaches, so a refusal allocates nothing.
        read.board().decide(&declaration(FixId::new(u32::MAX)))?;
        let item = writer.allocate::<FixId>(role_of(Actor::Human))?;
        let group = read.board().decide(&declaration(item))?;
        writer.write_group(&read, &group, role_of(Actor::Human))?;
        Ok(())
    })
}

/// `question contradict`: the human answers an assumed question, and the missions that
/// ran on the assumption go back to be reworked (DEC-0066). An answered question is not
/// contradicted: its answer stands.
pub fn contradict(input: &str, text: &str) -> Result<Output> {
    let actor = Actor::from_env()?;
    require_human(actor, "question contradict")?;
    let id: QuestionId = shown::parse(input, EntityKind::Question)?;
    let what = format!("cannot contradict {id}");
    if text.trim().is_empty() {
        return Err(Failure::new(
            &what,
            "an answer cannot be blank",
            Some(CONTRADICT_FIX.to_owned()),
        )
        .into());
    }
    let store = crate::init::open()?;
    let at = now();
    let event = QuestionEvent::Contradicted {
        at,
        text: text.to_owned(),
    };
    // The question as it will be, before anything is written: the missions are sent back
    // first and the answer is written last, so a failure on a mission leaves the question
    // assumed and the command can be run again.
    let Some(entry) = store
        .read::<Question>(id)
        .map_err(|err| Failure::store(&what, &err))?
    else {
        return Err(shown::missing(&id, EntityKind::Question).into());
    };
    let question = entry
        .snapshot
        .apply(&event)
        .map_err(|refusal| Failure::new(&what, refusal, Some(format!("minifactory show {id}"))))?;
    let mut sent = Sent::default();
    let listing = store
        .list::<MissionId>()
        .map_err(|err| Failure::store(&what, &err))?;
    for mission in listing.ids {
        let Some(entry) = store
            .read::<MissionSnapshot>(mission)
            .map_err(|err| Failure::store(&what, &err))?
        else {
            continue;
        };
        let ran = last_activity(&store, mission, &what)?;
        if !question.relied_on_by(&entry.snapshot, ran) {
            continue;
        }
        match entry.snapshot.state {
            MissionState::Running => sent.running.push(mission),
            MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Done => {
                let merged = entry.snapshot.state == MissionState::Done
                    && store
                        .branch_merged(mission)
                        .map_err(|err| Failure::store(&what, &err))?;
                if merged {
                    sent.merged.push(mission);
                } else {
                    send_back(&store, mission, &question, text)?;
                    sent.back.push(mission);
                }
            }
            MissionState::Problem | MissionState::Held => sent.stopped.push(mission),
            MissionState::Draft | MissionState::Ready | MissionState::Abandoned => {}
        }
    }
    let writer = writer(&store)?;
    let fix = format!("minifactory show {id}");
    let question = retried(&what, &fix, || {
        let Some(entry) = writer.store().read::<Question>(id)? else {
            return Err(shown::missing(&id, EntityKind::Question).into());
        };
        let after = entry.snapshot.apply(&event)?;
        writer.append::<Question>(
            id,
            Some(entry.head),
            &Record::Event(event.clone()),
            role_of(Actor::Human),
        )?;
        Ok(after)
    })?;
    Ok(contradicted_output(&question, &sent))
}

fn contradicted_output(question: &Question, sent: &Sent) -> Output {
    let list = |ids: &[MissionId]| {
        ids.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut lines = vec![format!("question {} contradicted", question.id)];
    if !sent.back.is_empty() {
        lines.push(format!("sent back to running: {}", list(&sent.back)));
    }
    if !sent.merged.is_empty() {
        lines.push(format!(
            "already merged, a new mission takes the rework up: {}",
            list(&sent.merged)
        ));
    }
    if !sent.running.is_empty() {
        lines.push(format!("still running, unchanged: {}", list(&sent.running)));
    }
    if !sent.stopped.is_empty() {
        lines.push(format!(
            "in problem or held, they relied on it too: {}",
            list(&sent.stopped)
        ));
    }
    let ids = |ids: &[MissionId]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
    Output::new(
        lines.clone(),
        json!({
            "id": question.id.to_string(),
            "state": question.state().as_str(),
            "sent_back": ids(&sent.back),
            "merged": ids(&sent.merged),
            "running": ids(&sent.running),
            "stopped": ids(&sent.stopped),
        }),
    )
    .with_human(lines.iter().map(|line| crate::ui::ok(line)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use minifactory_model::MissionId;

    const ASKED: u64 = 1_000_000;
    const DAY: u64 = 86_400;

    fn assuming(id: u32, blocking: bool) -> Question {
        let asked = Question::ask(
            QuestionId::new(id),
            MissionId::new(1),
            SessionId::new(1),
            Role::Coder,
            "Keep the old flag?",
            Vec::new(),
            Timestamp::from_unix_seconds(ASKED),
        )
        .unwrap();
        if blocking {
            return asked;
        }
        Question {
            blocking: false,
            ..asked
        }
        .assuming("keep it")
        .unwrap()
    }

    #[test]
    fn only_the_non_blocking_questions_past_the_delay_are_due() {
        let questions = [assuming(1, false), assuming(2, true)];
        let at = |seconds| Timestamp::from_unix_seconds(ASKED + seconds);
        assert_eq!(due(&questions, 1, at(DAY - 1)), Vec::<QuestionId>::new());
        assert_eq!(due(&questions, 1, at(DAY)), vec![QuestionId::new(1)]);
        // An orchestrator that restarts reads the same questions and finds the same ones.
        assert_eq!(due(&questions, 1, at(3 * DAY)), vec![QuestionId::new(1)]);
        assert!(due(&questions, 7, at(3 * DAY)).is_empty());
    }
}
