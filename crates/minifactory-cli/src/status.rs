//! `minifactory status`: what waits on a human, in the Inbox's order (DEC-0083).

use crate::state::Store;
use anyhow::Result;
use minifactory_model::flow::Hold;
use minifactory_model::note::NoteScope;
use minifactory_model::{
    Decision, DecisionStatus, Initiative, InitiativeStatus, MissionId, MissionSnapshot,
    MissionState, Question, QuestionState, Route, Ticket, TicketStatus, Timestamp,
};
use serde_json::json;

use crate::failure::Failure;
use crate::output::Output;
use crate::shown::{Row, Shown, plural};
#[cfg(test)]
use crate::time::utc;

pub(crate) struct Waiting {
    pub(crate) row: Row,
    pub(crate) waits_for: &'static str,
    /// When the entity's latest commit was written. Nothing moves a proposed decision, a
    /// draft mission or a mission in problem but the human, so it is when it began to wait.
    /// A question records when it was asked, which is used instead.
    pub(crate) since: Timestamp,
    /// The mission a question is asked on.
    pub(crate) mission: Option<MissionId>,
    /// The reason and the next command of a held mission.
    pub(crate) held: Option<Hold>,
    /// A question that blocks nothing (DEC-0049): it waits after every other item and
    /// holds no mission in NEEDS YOU.
    pub(crate) non_blocking: bool,
}

impl Waiting {
    /// The item as `status` prints it.
    #[cfg(test)]
    pub(crate) fn line(&self) -> String {
        let mission = self
            .mission
            .map_or_else(String::new, |mission| format!("{mission}  "));
        let held = self.held.as_ref().map_or_else(String::new, |hold| {
            format!(": {} (next: {})", hold.reason, hold.next)
        });
        format!(
            "{}  {}  {:<9} waits for {}  {mission}{}{held}",
            utc(self.since),
            self.row.id,
            self.row.state_text(),
            self.waits_for,
            self.row.title
        )
    }
}

impl Waiting {
    /// The command that settles the wait, for the `→` line and the `next` line.
    pub(crate) fn command(&self) -> String {
        let id = &self.row.id;
        match crate::ui::kind_word(id) {
            "decision" => format!("minifactory decision accept {id}"),
            "question" => format!("minifactory answer {id} <text>"),
            "defect" | "alert" | "risk" | "debt" | "task" | "request" => {
                format!("minifactory ticket accept {id}")
            }
            // Before the state is read: a draft initiative is not a draft mission.
            "initiative" => format!("minifactory initiative activate {id}"),
            _ => match self.row.state_text() {
                "draft" => format!("minifactory mission ready {id}"),
                "held" => self.held.as_ref().map_or_else(
                    || format!("minifactory mission release {id}"),
                    |hold| hold.next.clone(),
                ),
                _ => format!("minifactory mission resolve {id} done|abandoned"),
            },
        }
    }
}

/// The command that settles the record `id`, if `status` prints a `next` line for it: an
/// item of the gathering, or an orphan. The one source of the `next` and `→` lines of
/// `status` and of what the view shows.
pub(crate) fn next_command(
    found: &[Waiting],
    orphans: &[MissionSnapshot],
    id: &str,
) -> Option<String> {
    found
        .iter()
        .find(|waiting| waiting.row.id == id)
        .map(Waiting::command)
        .or_else(|| {
            orphans
                .iter()
                .find(|orphan| orphan.mission.id.to_string() == id)
                .map(|orphan| format!("minifactory run {}", orphan.mission.id))
        })
}

/// What waits on a human, oldest first, and the entities that could not be read.
pub(crate) struct Gathered {
    pub(crate) found: Vec<Waiting>,
    pub(crate) strays: Vec<String>,
}

/// What a mission in this state waits on the human for, if anything.
const fn mission_waits(state: MissionState) -> Option<&'static str> {
    match state {
        MissionState::Draft => Some("ready"),
        MissionState::Problem => Some("a decision on what to do"),
        MissionState::Held => Some("release"),
        MissionState::Ready
        | MissionState::Running
        | MissionState::Checks
        | MissionState::Review
        | MissionState::Human
        | MissionState::Done
        | MissionState::Abandoned => None,
    }
}

/// What a question waits for from the human: a blocking one, an answer the role stopped
/// on; any other, an answer that can come later. One still routed to an agent (DEC-0066)
/// waits on that agent and is not in the Inbox yet.
fn question_waits(question: &Question) -> Option<&'static str> {
    match (question.state(), question.route(), question.blocking) {
        (QuestionState::Open, Some(Route::Human), true) => Some("an answer"),
        (QuestionState::Open, Some(Route::Human), false) => Some("a non-blocking answer"),
        (QuestionState::Open, Some(Route::Agent(_)) | None, true | false) => None,
        (QuestionState::Answered | QuestionState::Assumed, _, true | false) => None,
    }
}

/// A ticket in triage waits for the human's gate (DEC-0065, DEC-0083); once it left
/// triage it waits on the missions that close it, not on the human.
const fn ticket_waits(status: TicketStatus) -> Option<&'static str> {
    match status {
        TicketStatus::Triage => Some("triage"),
        TicketStatus::Backlog
        | TicketStatus::Shaping
        | TicketStatus::Planned
        | TicketStatus::InProgress
        | TicketStatus::Done
        | TicketStatus::WontDo => None,
    }
}

/// What an entity records of its own wait: when it began, and the mission it is about.
/// Only a question and a ticket record either.
#[derive(Default)]
struct Own {
    since: Option<Timestamp>,
    mission: Option<MissionId>,
    held: Option<Hold>,
    non_blocking: bool,
}

const fn decision_waits(status: DecisionStatus) -> Option<&'static str> {
    match status {
        DecisionStatus::Proposed => Some("accept or reject"),
        DecisionStatus::Draft => Some("rewrite or reject"),
        DecisionStatus::Accepted | DecisionStatus::Rejected | DecisionStatus::Superseded => None,
    }
}

/// A draft initiative waits for the human to activate it (DEC-0048, DEC-0010).
const fn initiative_waits(status: InitiativeStatus) -> Option<&'static str> {
    match status {
        InitiativeStatus::Draft => Some("activate"),
        InitiativeStatus::Active | InitiativeStatus::Done | InitiativeStatus::Abandoned => None,
    }
}

fn waiting<S: Shown>(
    store: &Store,
    waits: impl Fn(&S) -> Option<&'static str>,
    own: impl Fn(&S) -> Own,
    found: &mut Vec<Waiting>,
    strays: &mut Vec<String>,
) -> Result<(), Failure> {
    let kind = <S::Id as minifactory_model::NumberedId>::KIND;
    let listing = store
        .list::<S::Id>()
        .map_err(|err| Failure::store(format!("cannot list {}", plural(kind)), &err))?;
    for id in listing.ids {
        let entry = match store.read::<S>(id) {
            Ok(Some(entry)) => entry,
            Ok(None) => continue,
            // Shown here, so a broken entity does not hide the rest of the status.
            Err(err) if err.is_about_content() => {
                strays.push(format!("{id}: {err}"));
                continue;
            }
            Err(err) => return Err(crate::shown::unreadable(&id, &err)),
        };
        if let Some(waits_for) = waits(&entry.snapshot) {
            let own = own(&entry.snapshot);
            let since = match own.since {
                Some(since) => since,
                None => store
                    .written_at::<S>(id, entry.head)
                    .map_err(|err| crate::shown::unreadable(&id, &err))?,
            };
            found.push(Waiting {
                row: Row::of(&entry.snapshot),
                waits_for,
                since,
                mission: own.mission,
                held: own.held,
                non_blocking: own.non_blocking,
            });
        }
    }
    Ok(())
}

/// Reads the store for what waits on a human: the one gathering of `status` and of the view.
pub(crate) fn gather(store: &Store) -> Result<Gathered, Failure> {
    let mut found = Vec::new();
    let mut strays = Vec::new();
    waiting::<MissionSnapshot>(
        store,
        |mission| mission_waits(mission.state),
        |mission| Own {
            held: mission.held.clone(),
            ..Own::default()
        },
        &mut found,
        &mut strays,
    )?;
    waiting::<Decision>(
        store,
        |decision| decision_waits(decision.status),
        |_| Own::default(),
        &mut found,
        &mut strays,
    )?;
    waiting::<Initiative>(
        store,
        |initiative| initiative_waits(initiative.status),
        |_| Own::default(),
        &mut found,
        &mut strays,
    )?;
    waiting::<Question>(
        store,
        question_waits,
        |question| Own {
            since: Some(question.asked_at),
            mission: question.mission,
            held: None,
            non_blocking: !question.blocking,
        },
        &mut found,
        &mut strays,
    )?;
    // A ticket records when it was written, which is when it began to wait, and the
    // mission of its scope when it has one.
    waiting::<Ticket>(
        store,
        |ticket| ticket_waits(ticket.status),
        |ticket| Own {
            since: Some(ticket.base.written_at),
            mission: match ticket.base.scope {
                NoteScope::Mission(mission) => Some(mission),
                NoteScope::Project | NoteScope::Initiative(_) => None,
            },
            held: None,
            non_blocking: false,
        },
        &mut found,
        &mut strays,
    )?;
    found.sort_by_key(|waiting| {
        let (kind, rank) = place(waiting);
        (kind.rank(), rank, waiting.since)
    });
    Ok(Gathered { found, strays })
}

/// The kinds the Inbox lists, in its order (DEC-0083). A kind this repository has no
/// record of yet stays empty: the mission that adds the record gives it its rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InboxKind {
    Question,
    Initiative,
    Delivery,
    Ticket,
    Decision,
    Mission,
    Pitch,
    Release,
    Improvement,
    Sketch,
    Bench,
    CheckRun,
}

impl InboxKind {
    pub(crate) const ALL: [Self; 12] = [
        Self::Question,
        Self::Initiative,
        Self::Delivery,
        Self::Ticket,
        Self::Decision,
        Self::Mission,
        Self::Pitch,
        Self::Release,
        Self::Improvement,
        Self::Sketch,
        Self::Bench,
        Self::CheckRun,
    ];

    /// The kind's place in the order.
    pub(crate) fn rank(self) -> usize {
        Self::ALL
            .iter()
            .position(|kind| *kind == self)
            .unwrap_or(Self::ALL.len())
    }
}

/// Where `waiting` goes in the Inbox and in `status`: its kind, then its rank within the
/// kind. Within a rank, the oldest first.
pub(crate) fn place(waiting: &Waiting) -> (InboxKind, u8) {
    match crate::ui::kind_word(&waiting.row.id) {
        // Those a mission is blocked on first, then the rest (DEC-0083, DEC-0049).
        "question" => (InboxKind::Question, u8::from(waiting.non_blocking)),
        // DEC-0048's initiative is DEC-0063's delivery: a draft waits for its start.
        "initiative" => (InboxKind::Delivery, 0),
        // A ticket in triage waits for the human's gate, incidents first (DEC-0065).
        "alert" => (InboxKind::Ticket, 0),
        "defect" | "risk" | "debt" | "task" | "request" => (InboxKind::Ticket, 1),
        "decision" => (InboxKind::Decision, 0),
        // A draft to validate, then held, then at a human gate.
        _ => match waiting.row.state_text() {
            "draft" => (InboxKind::Mission, 0),
            "held" => (InboxKind::Mission, 1),
            _ => (InboxKind::Mission, 2),
        },
    }
}

/// `minifactory status`: what waits on a human, then what runs and what is queued.
pub fn run() -> Result<Output> {
    let store = crate::init::open()?;
    // The same reading as the view, so a mission is counted once, in the one section
    // `place` gives it (NB-0194, NB-0214).
    let snapshot = crate::view::model::read(&store, crate::write::now())?;
    let mut output = waiting_output(&store, &snapshot.orphans)?;
    let (running, queued) = (snapshot.running_count(), snapshot.queued.len());
    use crate::view::model::{Section, count};
    let (waiting, done) = (
        count(&snapshot, Section::Waiting),
        count(&snapshot, Section::Done),
    );
    output.push_both(
        format!("running {running}\nqueued {queued}\nwaiting {waiting}\ndone {done}"),
        format!("\n{running} running · {queued} queued · {done} done"),
    );
    output.insert("running", json!(running));
    output.insert("queued", json!(queued));
    Ok(output)
}

/// What waits on a human, oldest first: the part of `status` the view mirrors, then the
/// `orphans`, the missions `running` whose agent ended mid-way.
pub(crate) fn waiting_output(store: &Store, orphans: &[MissionSnapshot]) -> Result<Output> {
    let Gathered { found, strays } = gather(store)?;
    let mut text: Vec<String> = Vec::new();
    for waiting in &found {
        text.push(format!(
            "waits {} {} {} {}",
            waiting.row.id,
            waiting.row.state_text(),
            crate::ui::token(waiting.waits_for),
            waiting.row.title
        ));
        if let Some(hold) = &waiting.held {
            text.push(format!("reason {}", hold.reason));
        }
        text.push(format!("next {}", waiting.command()));
    }
    for orphan in orphans {
        text.push(format!(
            "waits {} {} {} {}",
            orphan.mission.id,
            orphan.state,
            crate::ui::token(&crate::view::model::orphan_note(orphan)),
            orphan.mission.title
        ));
        let command = next_command(&found, orphans, &orphan.mission.id.to_string());
        text.push(format!("next {}", command.unwrap_or_default()));
    }
    if found.is_empty() && orphans.is_empty() {
        text.push("waits none".to_owned());
    }
    text.extend(strays.iter().map(|stray| format!("stray {stray}")));
    let mut human = Vec::new();
    if found.is_empty() && orphans.is_empty() {
        human.push(crate::ui::ok("nothing waits on you"));
    } else {
        let count = crate::view::model::waiting_missions(&found, orphans);
        human.push(format!(
            "{} {count} {}",
            crate::ui::waits(),
            if count == 1 { "needs you" } else { "need you" }
        ));
        human.push(String::new());
        let width = found
            .iter()
            .map(|waiting| crate::ui::state_width(waiting.row.state_text()))
            .max()
            .unwrap_or(0);
        for waiting in &found {
            human.push(format!(
                "  {}  {}  {}",
                waiting.row.id,
                crate::ui::state_cell(waiting.row.state_text(), width),
                waiting.row.title
            ));
            let pad = " ".repeat(waiting.row.id.chars().count() + 4);
            if let Some(hold) = &waiting.held {
                human.push(format!(
                    "{pad}{}",
                    crate::ui::paint(crate::ui::Tone::Dim, &hold.reason)
                ));
            }
            human.push(format!(
                "{pad}{}",
                crate::ui::paint(crate::ui::Tone::Dim, &format!("→ {}", waiting.command()))
            ));
        }
        for orphan in orphans {
            human.push(format!(
                "  {}  {}  {}",
                orphan.mission.id,
                crate::ui::state_cell(orphan.state.as_str(), width),
                crate::view::model::orphan_note(orphan)
            ));
            let pad = " ".repeat(orphan.mission.id.to_string().chars().count() + 4);
            let command = next_command(&found, orphans, &orphan.mission.id.to_string());
            human.push(format!(
                "{pad}{}",
                crate::ui::paint(
                    crate::ui::Tone::Dim,
                    &format!("→ {}", command.unwrap_or_default())
                )
            ));
        }
    }
    human.extend(strays.iter().map(|stray| format!("stray {stray}")));
    Ok(Output::new(
        text,
        json!({
            "items": found
                .iter()
                .map(|waiting| {
                    let mut item = json!({
                        "id": waiting.row.id,
                        "title": waiting.row.title,
                        "state": waiting.row.state,
                        "waits_for": waiting.waits_for,
                        "since": waiting.since.as_unix_seconds(),
                    });
                    if let (Some(mission), serde_json::Value::Object(map)) =
                        (waiting.mission, &mut item)
                    {
                        map.insert("mission".to_owned(), json!(mission.to_string()));
                    }
                    if let (Some(hold), serde_json::Value::Object(map)) =
                        (&waiting.held, &mut item)
                    {
                        map.insert("reason".to_owned(), json!(hold.reason));
                        map.insert("next".to_owned(), json!(hold.next));
                    }
                    item
                })
                .collect::<Vec<_>>(),
            "strays": strays,
        }),
    )
    .with_human(human))
}
