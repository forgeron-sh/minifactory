//! The tickets of DEC-0060 as data: what a record opens into, its tabs, and what each tab
//! reads from the store. No terminal here, so it is tested without one.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use crate::state::{DriveSave, Store};
use minifactory_model::{
    DriveId, EntityId, Finding, FixState, MilestoneSnapshot, MilestoneState, Mission, MissionEvent,
    MissionSnapshot, MissionState, Resolution, Role, Scope, SessionId, Verdict,
};
use minifactory_store::Record;

use super::model::{Snapshot, detail};
use super::pages::{SessionCard, sessions};
use crate::failure::Failure;
use crate::read::{
    EventLine, NoteLinkView, NoteView, link_views, mission_events, missions_of, note_view_in,
};

/// What the picks of a mission's Checks tab begin with: they name a run, not a record.
pub const RUN_PREFIX: &str = "run:";

/// The runs of the change of mission `id`, newest first.
pub fn mission_runs<'a>(snapshot: &'a Snapshot, id: &str) -> Vec<&'a minifactory_model::RunRecord> {
    snapshot
        .runs
        .iter()
        .filter(|run| run.mission.to_string() == id)
        .collect()
}

/// The run a pick of the Checks tab names: its mission and number.
pub fn run_of_pick(pick: &str) -> Option<(String, u64)> {
    let (mission, number) = pick.strip_prefix(RUN_PREFIX)?.split_once(':')?;
    Some((mission.to_owned(), number.parse().ok()?))
}

/// What the PR tab says of a mission's change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrFacts {
    pub title: String,
    pub labels: Vec<&'static str>,
    /// The host's number for it; none before the server opened it.
    pub number: Option<String>,
    pub state: &'static str,
    pub review: String,
}

/// The change as the model writes it for the host (DEC-0064): its title and label, its
/// state and where its review stands. The host's own text is not kept by the store, so the
/// body is not shown here.
pub fn pr_facts(mission: &MissionSnapshot, body: &MissionBody) -> PrFacts {
    let title = minifactory_model::change_text(
        &mission.mission,
        &[],
        &minifactory_model::ChangeReport::default(),
        minifactory_model::Rounds {
            fix: mission.round,
            merge: mission.merge_rounds,
        },
    )
    .title;
    let number = body.events.iter().find_map(|line| match &line.record {
        Record::Event(MissionEvent::ChangeOpened { change, .. }) => Some(change.to_string()),
        Record::Event(_) | Record::Created(_) => None,
    });
    let state = match (number.is_some(), mission.state) {
        (false, _) => "none yet",
        (true, MissionState::Abandoned) => "closed",
        (true, _) if body.merged => "merged",
        (true, MissionState::Done) => "approved, merging",
        (true, _) => "open",
    };
    let verdict = body.events.iter().find_map(|line| match &line.record {
        Record::Event(MissionEvent::Verdict { verdict, .. }) => Some(*verdict),
        Record::Event(_) | Record::Created(_) => None,
    });
    let review = match (verdict, mission.state) {
        (_, MissionState::Checks) => "waiting for the checks".to_owned(),
        (_, MissionState::Human) => "waiting for a human".to_owned(),
        (_, MissionState::Review) => "in review".to_owned(),
        (Some(verdict), _) => format!("last verdict {verdict}"),
        (None, _) => "not reviewed yet".to_owned(),
    };
    PrFacts {
        title,
        labels: vec![minifactory_model::CHANGE_LABEL],
        number,
        state,
        review,
    }
}

/// What a ticket is about. Each kind has its own tabs and properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Mission,
    Session,
    Drive,
    Decision,
    Question,
    Delivery,
    /// A note of any of the six types of DEC-0046.
    Note,
    /// A record DEC-0060 lists no ticket for, such as a milestone: its `show`.
    Other,
}

impl Kind {
    /// The kind of the record `id` names; anything that is not an identifier is `Other`.
    pub fn of(id: &str) -> Self {
        match id.parse::<EntityId>() {
            Ok(EntityId::Mission(_)) => Self::Mission,
            Ok(EntityId::Session(_)) => Self::Session,
            Ok(EntityId::Drive(_)) => Self::Drive,
            Ok(EntityId::Decision(_)) => Self::Decision,
            Ok(EntityId::Question(_)) => Self::Question,
            Ok(EntityId::Delivery(_)) => Self::Delivery,
            Ok(EntityId::Trap(_)) => Self::Note,
            Ok(
                EntityId::Milestone(_)
                | EntityId::Fix(_)
                | EntityId::Initiative(_)
                | EntityId::Ticket(_)
                | EntityId::Product(_)
                | EntityId::Research(_)
                | EntityId::Bench(_)
                | EntityId::Architecture(_)
                | EntityId::Pitch(_),
            )
            | Err(_) => Self::Other,
        }
    }

    /// The tabs of the kind, in the order Tab goes through them (DEC-0060). A mission's
    /// first tab is Phases while it is running or in review (DEC-0098), and its last
    /// otherwise, so the other tabs keep their places; `state` is none for any other kind.
    pub const fn tabs(self, state: Option<MissionState>) -> &'static [&'static str] {
        match self {
            Self::Mission => match state {
                Some(
                    MissionState::Running
                    | MissionState::Checks
                    | MissionState::Review
                    | MissionState::Human,
                ) => &[
                    "Phases", "Overview", "Activity", "Sessions", "Live", "Drive", "PR", "Checks",
                ],
                Some(
                    MissionState::Draft
                    | MissionState::Ready
                    | MissionState::Done
                    | MissionState::Problem
                    | MissionState::Held
                    | MissionState::Abandoned,
                )
                | None => &[
                    "Overview", "Activity", "Sessions", "Live", "Drive", "Phases", "PR", "Checks",
                ],
            },
            Self::Session => &["Log", "Drive"],
            Self::Drive => &["Files", "History"],
            Self::Delivery => &["Overview", "Missions"],
            Self::Decision => &["Decision", "Delta"],
            Self::Question | Self::Note | Self::Other => &["Text"],
        }
    }

    /// The page the kind is listed on, for the breadcrumb.
    pub const fn page(self) -> &'static str {
        match self {
            Self::Mission => "Missions",
            Self::Session => "Sessions",
            Self::Drive => "Drives",
            Self::Decision => "Decisions",
            Self::Question => "Questions",
            Self::Delivery => "Deliveries",
            Self::Note => "Notes",
            Self::Other => "Records",
        }
    }
}

/// How a sentence of the Activity tab is toned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Good,
    Bad,
    Held,
    Plain,
}

/// One event of a mission's log in words, for the Activity tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sentence {
    pub text: String,
    pub mood: Mood,
}

/// The sentence of a record of a mission's log and who wrote it: the actor as `Role`
/// displays it, `unknown` when the commit names none.
pub fn sentence(record: &Record<Mission, MissionEvent>, actor: Option<Role>) -> Sentence {
    let who = actor.map_or_else(|| "unknown".to_owned(), |role| role.to_string());
    let plain = |text: String| Sentence {
        text,
        mood: Mood::Plain,
    };
    let event = match record {
        Record::Created(_) => return plain(format!("{who} created the mission")),
        Record::Event(event) => event,
    };
    match event {
        MissionEvent::Validated { .. } => plain(format!("{who} validated it")),
        MissionEvent::Started { .. } => plain(format!("{who} started the first milestone")),
        MissionEvent::ReviewRequested { .. } => plain(format!("{who} asked for a review")),
        MissionEvent::ChangeOpened { change, .. } => plain(format!("{who} opened change {change}")),
        MissionEvent::ChecksRecorded { run, .. } => {
            plain(format!("{who}: checks run {} is {}", run.run, run.state()))
        }
        MissionEvent::ChecksPassed { .. } => plain(format!("{who}: the checks passed")),
        MissionEvent::ChecksFailed {
            fixes, findings, ..
        } => {
            let text = if !fixes.is_empty() {
                format!(
                    "{who}: the checks failed, a fix round of {}",
                    counted(fixes.len(), "item")
                )
            } else {
                format!(
                    "{who}: the checks failed after the last round, {}",
                    counted(findings.len(), "failure")
                )
            };
            Sentence {
                text,
                mood: Mood::Bad,
            }
        }
        MissionEvent::HumanRequested { .. } => plain(format!("{who} asked for a human's approval")),
        MissionEvent::HumanApproved { .. } => plain(format!("{who} approved it")),
        MissionEvent::Merged { .. } => plain("the change was merged by squash".to_owned()),
        MissionEvent::Verdict {
            verdict,
            fixes,
            findings,
            ..
        } => match verdict {
            Verdict::Valid => Sentence {
                text: format!("{who}: valid"),
                mood: Mood::Good,
            },
            Verdict::NotValid => {
                let text = if !fixes.is_empty() {
                    format!(
                        "{who}: not valid, a fix round of {}",
                        counted(fixes.len(), "item")
                    )
                } else if !findings.is_empty() {
                    format!(
                        "{who}: not valid after the last round, {}",
                        counted(findings.len(), "finding")
                    )
                } else {
                    format!("{who}: not valid")
                };
                Sentence {
                    text,
                    mood: Mood::Bad,
                }
            }
        },
        MissionEvent::Resolved { resolution, .. } => match resolution {
            Resolution::Done => Sentence {
                text: format!("{who} resolved it: done"),
                mood: Mood::Good,
            },
            Resolution::Abandoned => plain(format!("{who} resolved it: abandoned")),
        },
        MissionEvent::Held { reason, next, .. } => Sentence {
            text: format!("{who} held it: {reason} · next {next}"),
            mood: Mood::Held,
        },
        MissionEvent::Released { .. } => plain(format!("{who} released it")),
        MissionEvent::Abandoned { .. } => plain(format!("{who} abandoned it")),
        MissionEvent::Conflicted { paths, fix, .. } => {
            let text = if paths.is_empty() {
                format!("merge conflicted: merge round opened with {fix}")
            } else {
                format!(
                    "merge conflicted in {}: merge round opened with {fix}",
                    paths.join(", ")
                )
            };
            Sentence {
                text,
                mood: Mood::Bad,
            }
        }
        MissionEvent::Contradicted { question, fix, .. } => Sentence {
            text: format!("{question} was contradicted: a round of fix opened with {fix}"),
            mood: Mood::Bad,
        },
    }
}

/// `1 item`, `2 items`.
pub fn counted(count: usize, word: &str) -> String {
    format!("{count} {word}{}", if count == 1 { "" } else { "s" })
}

/// The findings the last `not valid` verdict or failed run kept, from `events` newest
/// first: none when the last verdict is any other, or when the log holds neither.
pub fn last_findings(events: &[EventLine]) -> Option<&[Finding]> {
    let (verdict, findings) = events.iter().find_map(|line| match &line.record {
        Record::Event(MissionEvent::Verdict {
            verdict, findings, ..
        }) => Some((*verdict, findings)),
        // A failed run after the last round stops the mission with its failures kept.
        Record::Event(MissionEvent::ChecksFailed { findings, .. }) => {
            Some((Verdict::NotValid, findings))
        }
        // Any other event is neither, which is all this looks for.
        Record::Created(_) | Record::Event(_) => None,
    })?;
    match verdict {
        Verdict::NotValid => Some(findings.as_slice()),
        Verdict::Valid => None,
    }
}

/// How many lines of a log a ticket keeps to scroll through.
const LOG_KEPT: usize = 500;

/// A milestone or a fix item and whether it is done: a line of the Overview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub id: String,
    pub title: String,
    pub done: bool,
}

/// The fix items of one round of fix or one merge round, under the round's name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    pub name: String,
    pub items: Vec<Checked>,
}

/// The session of a mission that Live shows and the end of its log: the newest live one,
/// else the newest that ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Live {
    pub session: String,
    /// The end of the log; none when an ended session has no log anywhere.
    pub lines: Option<Vec<String>>,
    /// How the session ended, in words (`exited 0`, `lost`), when it is not live.
    pub ended: Option<String>,
}

/// What a mission ticket reads from the store.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MissionBody {
    pub milestones: Vec<Checked>,
    pub rounds: Vec<Round>,
    /// The events of `minifactory log`, newest first.
    pub events: Vec<EventLine>,
    pub live: Option<Live>,
    /// The mission is done and its branch is merged, as `orchestrate` reads it.
    pub merged: bool,
    /// What its own drive holds, when it has one.
    pub drive: Option<DriveBody>,
    /// Why the reading stopped, when it did.
    pub problem: Option<String>,
}

/// What a session ticket reads from the store.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionBody {
    /// The end of the log as `minifactory logs` shows it; none when it has no log.
    pub lines: Option<Vec<String>>,
    /// What the drive bound to the session holds, when it has one.
    pub drive: Option<DriveBody>,
    pub problem: Option<String>,
}

/// What a drive's ticket reads: its last save, and the saves. Nothing is restored to a
/// folder: the files come from the commit (DEC-0028 keeps drives out of the view's acts).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DriveBody {
    /// The files of the last save, with their bytes, sorted by path.
    pub files: Vec<(String, Vec<u8>)>,
    /// The saves, oldest first.
    pub saves: Vec<DriveSave>,
    pub problem: Option<String>,
}

/// What a ticket reads from the store besides the snapshot.
#[derive(Debug, Clone, Default)]
pub enum Body {
    #[default]
    Nothing,
    /// The `show` of a record that has no ticket of its own.
    Text(String),
    Mission(Box<MissionBody>),
    Session(SessionBody),
    Drive(Box<DriveBody>),
    Note(Box<NoteView>),
    /// The links of a question, worded as a note's.
    Links(Vec<NoteLinkView>),
}

/// An open ticket and the place in it.
#[derive(Debug, Clone)]
pub struct Ticket {
    pub id: String,
    pub kind: Kind,
    pub tab: usize,
    /// The tabs of the record as the last reading found them: a mission's depend on its
    /// state.
    tabs: &'static [&'static str],
    pub sel: usize,
    pub scroll: usize,
    /// The folders of a drive tree that are open: they start closed.
    pub open: BTreeSet<String>,
    /// The file of a drive tree that is shown instead of the tree.
    pub file: Option<String>,
    pub body: Body,
    /// How far the tab can be scrolled, as the last drawing found: the drawing knows the
    /// room, the keys need the bound.
    pub reach: Cell<usize>,
}

/// Whether the snapshot holds the record `id` of `kind`.
fn exists(snapshot: &Snapshot, kind: Kind, id: &str) -> bool {
    let ledger = &snapshot.ledger;
    match kind {
        Kind::Mission => snapshot.missions.contains_key(id),
        Kind::Session => snapshot
            .sessions
            .iter()
            .any(|session| session.id.to_string() == id),
        Kind::Drive => ledger
            .drives
            .iter()
            .any(|info| info.drive.id.to_string() == id),
        Kind::Decision => ledger
            .decisions
            .iter()
            .any(|decision| decision.id.to_string() == id),
        Kind::Question => ledger
            .questions
            .iter()
            .any(|question| question.id.to_string() == id),
        Kind::Delivery => ledger
            .deliveries
            .iter()
            .any(|delivery| delivery.id.to_string() == id),
        Kind::Note => ledger.notes.iter().any(|note| note.id == id),
        Kind::Other => true,
    }
}

/// The state of the mission `id`, for the tabs of its ticket; none for any other kind.
fn state_of(snapshot: &Snapshot, kind: Kind, id: &str) -> Option<MissionState> {
    match kind {
        Kind::Mission => snapshot.missions.get(id).map(|mission| mission.state),
        Kind::Session
        | Kind::Drive
        | Kind::Decision
        | Kind::Question
        | Kind::Delivery
        | Kind::Note
        | Kind::Other => None,
    }
}

impl Ticket {
    /// The ticket of the record `id`, read from the repository `snapshot` came from; none
    /// when the snapshot does not hold the record.
    pub fn open(snapshot: &Snapshot, id: &str) -> Option<Self> {
        let kind = Kind::of(id);
        if !exists(snapshot, kind, id) {
            return None;
        }
        let mut ticket = Self {
            id: id.to_owned(),
            kind,
            tab: 0,
            tabs: kind.tabs(state_of(snapshot, kind, id)),
            sel: 0,
            scroll: 0,
            open: BTreeSet::new(),
            file: None,
            body: Body::Nothing,
            reach: Cell::new(0),
        };
        ticket.reread(snapshot);
        Some(ticket)
    }

    /// Reads again what the ticket shows from the store, keeping the place in it.
    pub fn reread(&mut self, snapshot: &Snapshot) {
        // A change of state can reorder the tabs: the ticket stays on the one it shows.
        let tabs = self.kind.tabs(state_of(snapshot, self.kind, &self.id));
        if tabs != self.tabs {
            let name = self.tab_name();
            self.tab = tabs.iter().position(|found| *found == name).unwrap_or(0);
            self.tabs = tabs;
        }
        self.body = match self.kind {
            Kind::Other => Body::Text(detail(snapshot, &self.id)),
            Kind::Mission => Body::Mission(Box::new(read_mission(snapshot, &self.id))),
            Kind::Session => Body::Session(read_session(snapshot, &self.id)),
            Kind::Drive => Body::Drive(Box::new(read_drive_ticket(snapshot, &self.id))),
            Kind::Note => read_note(snapshot, &self.id),
            Kind::Question => read_question(snapshot, &self.id),
            Kind::Decision | Kind::Delivery => Body::Nothing,
        };
        let rows = self.rows(snapshot);
        self.sel = self.sel.min(rows.saturating_sub(1));
        // A file that the new save no longer holds goes back to the tree.
        if let Some(path) = &self.file
            && !self
                .drive_body()
                .is_some_and(|drive| drive.files.iter().any(|(name, _)| name == path))
        {
            self.file = None;
        }
    }

    pub const fn tabs(&self) -> &'static [&'static str] {
        self.tabs
    }

    /// The next tab, or the first after the last.
    pub fn next_tab(&mut self) {
        self.go_to((self.tab + 1) % self.tabs().len().max(1));
    }

    /// The previous tab, or the last before the first.
    pub fn previous_tab(&mut self) {
        let count = self.tabs().len().max(1);
        self.go_to((self.tab + count - 1) % count);
    }

    /// A tab starts at its top, with nothing selected and no file open.
    fn go_to(&mut self, tab: usize) {
        self.tab = tab;
        self.sel = 0;
        self.scroll = 0;
        self.file = None;
    }
}

impl Ticket {
    /// The name of the tab shown.
    pub fn tab_name(&self) -> &'static str {
        self.tabs().get(self.tab).copied().unwrap_or_default()
    }

    /// The records the selection of the tab picks among, which Enter opens.
    pub fn picks(&self, snapshot: &Snapshot) -> Vec<String> {
        match (self.kind, self.tab_name()) {
            (Kind::Mission, "Sessions") => mission_sessions(snapshot, &self.id)
                .into_iter()
                .flatten()
                .map(|card| card.id)
                .collect(),
            (Kind::Delivery, "Missions") => delivery_missions(snapshot, &self.id),
            // The runs of the mission's change, which Enter opens over the ticket.
            (Kind::Mission, "Checks") => mission_runs(snapshot, &self.id)
                .iter()
                .map(|run| format!("{RUN_PREFIX}{}:{}", run.mission, run.run.run))
                .collect(),
            // The session's mission: the one record a log has to open.
            (Kind::Session, "Log") => snapshot
                .sessions
                .iter()
                .find(|session| session.id.to_string() == self.id)
                .and_then(|session| session.mission)
                .map(|mission| mission.to_string())
                .filter(|mission| snapshot.missions.contains_key(mission))
                .into_iter()
                .collect(),
            (Kind::Note | Kind::Question, _) => match &self.body {
                Body::Note(view) => view
                    .links
                    .iter()
                    .filter_map(|link| link.opens.clone())
                    .collect(),
                Body::Links(links) => links.iter().filter_map(|link| link.opens.clone()).collect(),
                Body::Nothing
                | Body::Text(_)
                | Body::Mission(_)
                | Body::Session(_)
                | Body::Drive(_) => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    /// The records the links of the body open, which the selection of a note or a question
    /// goes through.
    fn picks_in_body(&self) -> Vec<&str> {
        match &self.body {
            Body::Note(view) => view
                .links
                .iter()
                .filter_map(|link| link.opens.as_deref())
                .collect(),
            Body::Links(links) => links
                .iter()
                .filter_map(|link| link.opens.as_deref())
                .collect(),
            Body::Nothing
            | Body::Text(_)
            | Body::Mission(_)
            | Body::Session(_)
            | Body::Drive(_) => Vec::new(),
        }
    }

    /// The drive the tab shows: the ticket's own, or the mission's.
    pub fn drive_body(&self) -> Option<&DriveBody> {
        match (&self.body, self.kind) {
            (Body::Drive(drive), Kind::Drive) => Some(drive),
            (Body::Mission(mission), Kind::Mission) => mission.drive.as_ref(),
            (Body::Session(session), Kind::Session) => session.drive.as_ref(),
            _ => None,
        }
    }

    /// Whether the tab is a drive's file tree.
    pub fn browses(&self) -> bool {
        matches!(
            (self.kind, self.tab_name()),
            (Kind::Drive, "Files") | (Kind::Mission | Kind::Session, "Drive")
        )
    }

    /// The visible nodes of the tree of the drive the tab shows.
    pub fn nodes(&self) -> Vec<Node> {
        self.drive_body()
            .map_or_else(Vec::new, |drive| tree(&drive.files, &self.open))
    }

    /// How many rows the selection of the tab moves among.
    fn rows(&self, snapshot: &Snapshot) -> usize {
        if self.browses() {
            self.nodes().len()
        } else {
            self.picks(snapshot).len()
        }
    }

    /// Whether Up and Down move a selection in the tab, and not the text.
    pub fn selects(&self) -> bool {
        if self.browses() {
            // A file shown is text, which scrolls.
            return self.file.is_none();
        }
        match (self.kind, self.tab_name()) {
            (Kind::Mission, "Sessions" | "Checks") | (Kind::Delivery, "Missions") => true,
            (Kind::Note | Kind::Question, _) => !self.picks_in_body().is_empty(),
            _ => false,
        }
    }

    /// Whether the tab shows the end of a log, which Up scrolls back from.
    pub fn is_log(&self) -> bool {
        matches!(
            (self.kind, self.tab_name()),
            (Kind::Mission, "Live") | (Kind::Session, "Log")
        )
    }

    pub fn up(&mut self) {
        if self.selects() {
            self.sel = self.sel.saturating_sub(1);
        } else if self.is_log() {
            self.scroll = (self.scroll + 1).min(self.reach.get());
        } else {
            self.scroll = self.scroll.saturating_sub(1);
        }
    }

    pub fn down(&mut self, snapshot: &Snapshot) {
        if self.selects() {
            let rows = self.rows(snapshot);
            self.sel = (self.sel + 1).min(rows.saturating_sub(1));
        } else if self.is_log() {
            self.scroll = self.scroll.saturating_sub(1);
        } else {
            self.scroll = (self.scroll + 1).min(self.reach.get());
        }
    }

    /// Enter: in a drive's tree it opens or closes a folder or shows a file; elsewhere it
    /// gives the record to open over this ticket, when the selection is on one.
    pub fn enter(&mut self, snapshot: &Snapshot) -> Option<String> {
        if self.browses() {
            if self.file.is_none()
                && let Some(node) = self.nodes().get(self.sel)
            {
                if node.dir {
                    if !self.open.remove(&node.path) {
                        self.open.insert(node.path.clone());
                    }
                } else {
                    self.file = Some(node.path.clone());
                    self.scroll = 0;
                }
            }
            return None;
        }
        self.picks(snapshot).into_iter().nth(self.sel)
    }

    /// Left in a tree: closes the folder, or goes to the folder that holds the selection.
    pub fn left(&mut self) {
        if !self.browses() || self.file.is_some() {
            return;
        }
        let nodes = self.nodes();
        let Some(node) = nodes.get(self.sel) else {
            return;
        };
        if node.dir && self.open.remove(&node.path) {
            return;
        }
        if let Some((parent, _)) = node.path.rsplit_once('/')
            && let Some(at) = nodes.iter().position(|found| found.path == parent)
        {
            self.sel = at;
        }
    }

    /// Right in a tree: opens the folder.
    pub fn right(&mut self) {
        if !self.browses() || self.file.is_some() {
            return;
        }
        if let Some(node) = self.nodes().get(self.sel)
            && node.dir
        {
            self.open.insert(node.path.clone());
        }
    }
}

/// The sessions of a mission in the four columns of the Sessions page.
pub fn mission_sessions(snapshot: &Snapshot, mission: &str) -> Vec<Vec<SessionCard>> {
    sessions(snapshot, snapshot.read_at)
        .into_iter()
        .map(|column| {
            column
                .into_iter()
                .filter(|card| card.mission == mission)
                .collect()
        })
        .collect()
}

/// The missions of an delivery, in identifier order.
pub fn delivery_missions(snapshot: &Snapshot, delivery: &str) -> Vec<String> {
    snapshot
        .ledger
        .deliveries
        .iter()
        .find(|found| found.id.to_string() == delivery)
        .map(|found| {
            missions_of(snapshot.missions.values(), found.id)
                .into_iter()
                .map(|mission| mission.mission.id.to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// The first line of a failure: what a ticket says when it could not read.
fn said(failure: &Failure) -> String {
    failure
        .to_string()
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned()
}

fn store_of(snapshot: &Snapshot) -> Result<Store, Failure> {
    Store::discover(&snapshot.repository)
        .map_err(|err| Failure::store("cannot open the git repository", &err))
}

fn read_mission(snapshot: &Snapshot, id: &str) -> MissionBody {
    mission_body(snapshot, id).unwrap_or_else(|failure| MissionBody {
        problem: Some(said(&failure)),
        ..MissionBody::default()
    })
}

fn mission_body(snapshot: &Snapshot, id: &str) -> Result<MissionBody, Failure> {
    let Some(mission) = snapshot.missions.get(id) else {
        return Ok(MissionBody::default());
    };
    let store = store_of(snapshot)?;
    let definition = &mission.mission;
    let mut milestones = Vec::new();
    for milestone in &definition.milestones {
        let entry = store
            .read::<MilestoneSnapshot>(*milestone)
            .map_err(|err| Failure::store("cannot read the milestones", &err))?;
        if let Some(entry) = entry {
            milestones.push(Checked {
                id: milestone.to_string(),
                title: entry.snapshot.milestone.title.clone(),
                done: matches!(entry.snapshot.state, MilestoneState::Done { .. }),
            });
        }
    }
    Ok(MissionBody {
        milestones,
        rounds: rounds_of(&store, mission)?,
        events: newest_first(mission_events(&store, definition.id)?),
        live: live_of(snapshot, &store, definition.id)?,
        // Only a done mission can have been merged; a store that cannot say has not merged.
        merged: mission.state == MissionState::Done
            && store.branch_merged(definition.id).unwrap_or(false),
        drive: definition
            .drive
            .map(|drive| read_drive(snapshot, &store, drive)),
        problem: None,
    })
}

fn newest_first(mut events: Vec<EventLine>) -> Vec<EventLine> {
    events.reverse();
    events
}

/// The fix items of the mission by round of fix, then by merge round, as `show` groups
/// them (DEC-0042).
fn rounds_of(store: &Store, mission: &MissionSnapshot) -> Result<Vec<Round>, Failure> {
    let fixes = store.fixes_of(mission.mission.id).map_err(|err| {
        Failure::store(
            format!("cannot read the fix items of {}", mission.mission.id),
            &err,
        )
    })?;
    // Merge rounds sort after the rounds of fix.
    let mut rounds: BTreeMap<(bool, u8), Vec<Checked>> = BTreeMap::new();
    for fix in fixes {
        let item = &fix.snapshot.item;
        let key = if item.merge_round > 0 {
            (true, item.merge_round)
        } else {
            (false, item.round)
        };
        rounds.entry(key).or_default().push(Checked {
            id: item.id.to_string(),
            title: item.title.clone(),
            done: matches!(fix.snapshot.state, FixState::Done { .. }),
        });
    }
    Ok(rounds
        .into_iter()
        .map(|((merge, number), mut items)| {
            items.sort_by(|a, b| a.id.cmp(&b.id));
            Round {
                name: format!("{} round {number}", if merge { "Merge" } else { "Fix" }),
                items,
            }
        })
        .collect())
}

/// The mission's latest live session, which `logs MIS-ID` follows, and its log; when none
/// is live, the newest session of the mission, ended, so its log stays until another one
/// starts.
fn live_of(
    snapshot: &Snapshot,
    store: &Store,
    mission: minifactory_model::MissionId,
) -> Result<Option<Live>, Failure> {
    let newest = |sessions: &[minifactory_model::Session]| {
        sessions
            .iter()
            .filter(|session| session.mission == Some(mission))
            .max_by_key(|session| (session.started_at, session.id))
            .cloned()
    };
    if let Some(session) = newest(&snapshot.running) {
        let lines = crate::logs::shown(store, session.id, LOG_KEPT)?.unwrap_or_default();
        return Ok(Some(Live {
            session: session.id.to_string(),
            lines: Some(lines),
            ended: None,
        }));
    }
    let Some(session) = newest(&snapshot.sessions) else {
        return Ok(None);
    };
    Ok(Some(Live {
        session: session.id.to_string(),
        lines: crate::logs::shown(store, session.id, LOG_KEPT)?,
        ended: Some(crate::shown::session_words(&session)),
    }))
}

/// The drive of scope `session` bound to the session `id`: the lowest identifier when
/// several are.
pub fn session_drive(snapshot: &Snapshot, id: &str) -> Option<DriveId> {
    snapshot
        .ledger
        .drives
        .iter()
        .filter(|info| {
            info.drive.scope == Scope::Session
                && info
                    .drive
                    .session
                    .is_some_and(|session| session.to_string() == id)
        })
        .map(|info| info.drive.id)
        .min()
}

fn read_session(snapshot: &Snapshot, id: &str) -> SessionBody {
    let Ok(session) = id.parse::<SessionId>() else {
        return SessionBody::default();
    };
    let read = store_of(snapshot).and_then(|store| {
        let lines = crate::logs::shown(&store, session, LOG_KEPT)?;
        let drive = session_drive(snapshot, id).map(|drive| read_drive(snapshot, &store, drive));
        Ok((lines, drive))
    });
    match read {
        Ok((lines, drive)) => SessionBody {
            lines,
            drive,
            problem: None,
        },
        Err(failure) => SessionBody {
            lines: None,
            drive: None,
            problem: Some(said(&failure)),
        },
    }
}

/// A node of a drive's file tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub path: String,
    pub name: String,
    pub dir: bool,
    pub depth: usize,
}

/// The visible nodes of the tree of `files`: the folders first, then the files, each by
/// name, and the content of a folder only when it is in `open`.
pub fn tree(files: &[(String, Vec<u8>)], open: &BTreeSet<String>) -> Vec<Node> {
    let paths: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    let mut nodes = Vec::new();
    walk(&paths, "", 0, open, &mut nodes);
    nodes
}

fn walk(paths: &[&str], prefix: &str, depth: usize, open: &BTreeSet<String>, out: &mut Vec<Node>) {
    let mut dirs = BTreeSet::new();
    let mut leaves = BTreeSet::new();
    for path in paths {
        match path.strip_prefix(prefix).map(|rest| rest.split_once('/')) {
            Some(Some((dir, _))) => {
                dirs.insert(dir);
            }
            Some(None) => {
                if let Some(leaf) = path.strip_prefix(prefix) {
                    leaves.insert(leaf);
                }
            }
            None => {}
        }
    }
    for dir in dirs {
        let path = format!("{prefix}{dir}");
        out.push(Node {
            path: path.clone(),
            name: dir.to_owned(),
            dir: true,
            depth,
        });
        if open.contains(&path) {
            walk(paths, &format!("{path}/"), depth + 1, open, out);
        }
    }
    for leaf in leaves {
        out.push(Node {
            path: format!("{prefix}{leaf}"),
            name: leaf.to_owned(),
            dir: false,
            depth,
        });
    }
}

/// What the drive `id` holds: its last save read from the commit, and its saves. A cleaned
/// drive has no content, only the saves the store still has.
fn read_drive(snapshot: &Snapshot, store: &Store, id: DriveId) -> DriveBody {
    let cleaned = snapshot
        .ledger
        .drives
        .iter()
        .any(|info| info.drive.id == id && info.drive.cleaned.is_some());
    let failed = |err: minifactory_store::StoreError| DriveBody {
        problem: Some(said(&Failure::store(format!("cannot read {id}"), &err))),
        ..DriveBody::default()
    };
    if cleaned {
        return match store.drive_history(id) {
            Ok(saves) => DriveBody {
                saves,
                ..DriveBody::default()
            },
            Err(err) => failed(err),
        };
    }
    let role = crate::drive::role_of(crate::actor::Actor::Human);
    let read = match store.drive_read(id, role) {
        Ok(read) => read,
        Err(err) => return failed(err),
    };
    let saves = read.history().to_vec();
    let files = if saves.is_empty() {
        Ok(Vec::new())
    } else {
        read.files(saves.len())
    };
    match files {
        Ok(files) => DriveBody {
            files,
            saves,
            problem: None,
        },
        Err(err) => failed(err),
    }
}

fn read_drive_ticket(snapshot: &Snapshot, id: &str) -> DriveBody {
    let Ok(drive) = id.parse::<DriveId>() else {
        return DriveBody::default();
    };
    match store_of(snapshot) {
        Ok(store) => read_drive(snapshot, &store, drive),
        Err(failure) => DriveBody {
            problem: Some(said(&failure)),
            ..DriveBody::default()
        },
    }
}

fn read_question(snapshot: &Snapshot, id: &str) -> Body {
    let Some(question) = snapshot
        .ledger
        .questions
        .iter()
        .find(|question| question.id.to_string() == id)
        .filter(|question| !question.links.is_empty())
    else {
        return Body::Nothing;
    };
    match store_of(snapshot) {
        Ok(store) => Body::Links(link_views(&store, &question.links)),
        Err(failure) => Body::Text(said(&failure)),
    }
}

fn read_note(snapshot: &Snapshot, id: &str) -> Body {
    let Ok(entity) = id.parse::<EntityId>() else {
        return Body::Nothing;
    };
    match store_of(snapshot).and_then(|store| note_view_in(&store, entity)) {
        Ok(Some(view)) => Body::Note(Box::new(view)),
        Ok(None) => Body::Nothing,
        Err(failure) => Body::Text(said(&failure)),
    }
}
