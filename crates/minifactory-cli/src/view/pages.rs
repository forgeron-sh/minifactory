//! The pages of the shell as data (DEC-0060): the sidebar's entries, Home's counts and
//! cards, the Inbox rows, and the boards and lists of Missions and Sessions. Pure
//! functions of a [`Snapshot`], so they are tested without a terminal.

use minifactory_model::{
    Ending, MissionSnapshot, MissionState, Session, SessionEnd, SessionState, TicketType, Timestamp,
};

use super::icons::Icon;
use super::model::{Section, Snapshot, count, how_text, orphan_note, span};
use super::tickets::{Scope, open_count};

/// The pages that are built, in the order of the sidebar (DEC-0076). A page of DEC-0076
/// whose records do not exist yet has no variant: its slot in [`SLOTS`] says so, and the
/// mission that builds its records adds it here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Inbox,
    Deliveries,
    Decisions,
    Tickets,
    Bugs,
    Incidents,
    Risks,
    Debt,
    Tasks,
    Requests,
    Product,
    Missions,
    Checks,
    Sessions,
    Drives,
    Settings,
    Preferences,
}

impl Page {
    pub const ALL: [Self; 18] = [
        Self::Home,
        Self::Inbox,
        Self::Deliveries,
        Self::Decisions,
        Self::Tickets,
        Self::Bugs,
        Self::Incidents,
        Self::Risks,
        Self::Debt,
        Self::Tasks,
        Self::Requests,
        Self::Product,
        Self::Missions,
        Self::Checks,
        Self::Sessions,
        Self::Drives,
        Self::Settings,
        Self::Preferences,
    ];

    /// What a Tickets page lists, none for the other pages.
    pub const fn ticket_scope(self) -> Option<Scope> {
        match self {
            Self::Tickets => Some(Scope::All),
            Self::Bugs => Some(Scope::Type(TicketType::Bug)),
            Self::Incidents => Some(Scope::Type(TicketType::Incident)),
            Self::Risks => Some(Scope::Type(TicketType::Risk)),
            Self::Debt => Some(Scope::Type(TicketType::Debt)),
            Self::Tasks => Some(Scope::Type(TicketType::Task)),
            Self::Requests => Some(Scope::Type(TicketType::Request)),
            Self::Home
            | Self::Inbox
            | Self::Deliveries
            | Self::Decisions
            | Self::Product
            | Self::Missions
            | Self::Checks
            | Self::Sessions
            | Self::Drives
            | Self::Settings
            | Self::Preferences => None,
        }
    }

    /// The slot that declares the page.
    pub fn slot(self) -> Option<&'static Slot> {
        SLOTS.iter().find(|slot| slot.page == Some(self))
    }

    pub fn title(self) -> &'static str {
        self.slot().map_or("", |slot| slot.name)
    }

    /// The mark of the sidebar's entry.
    pub const fn glyph(self) -> Icon {
        match self {
            Self::Home => Icon::Home,
            Self::Inbox => Icon::Needs,
            Self::Deliveries => Icon::Delivery,
            Self::Decisions => Icon::Decision,
            Self::Tickets
            | Self::Bugs
            | Self::Incidents
            | Self::Risks
            | Self::Debt
            | Self::Tasks
            | Self::Requests => Icon::Note,
            Self::Product => Icon::File,
            Self::Missions => Icon::Running,
            Self::Checks => Icon::Check,
            Self::Sessions => Icon::Session,
            Self::Drives => Icon::Drive,
            Self::Settings | Self::Preferences => Icon::Preferences,
        }
    }

    /// Whether the page can be a board and a list (`t`, DEC-0081).
    pub const fn has_layouts(self) -> bool {
        match self {
            Self::Missions
            | Self::Sessions
            | Self::Tickets
            | Self::Bugs
            | Self::Incidents
            | Self::Risks
            | Self::Debt
            | Self::Tasks
            | Self::Requests => true,
            Self::Home
            | Self::Inbox
            | Self::Deliveries
            | Self::Decisions
            | Self::Product
            | Self::Checks
            | Self::Drives
            | Self::Settings
            | Self::Preferences => false,
        }
    }

    /// The number on the right of the sidebar's entry.
    pub fn count(self, snapshot: &Snapshot) -> Option<usize> {
        match self {
            Self::Home | Self::Settings | Self::Preferences => None,
            Self::Inbox => Some(inbox_count(snapshot)),
            Self::Deliveries => Some(snapshot.ledger.deliveries.len()),
            Self::Decisions => Some(snapshot.ledger.decisions.len()),
            Self::Product => snapshot
                .ledger
                .product
                .as_ref()
                .map(|product| product.features.len()),
            Self::Tickets => Some(open_count(snapshot, Scope::All)),
            Self::Bugs => Some(open_count(snapshot, Scope::Type(TicketType::Bug))),
            Self::Incidents => Some(open_count(snapshot, Scope::Type(TicketType::Incident))),
            Self::Risks => Some(open_count(snapshot, Scope::Type(TicketType::Risk))),
            Self::Debt => Some(open_count(snapshot, Scope::Type(TicketType::Debt))),
            Self::Tasks => Some(open_count(snapshot, Scope::Type(TicketType::Task))),
            Self::Requests => Some(open_count(snapshot, Scope::Type(TicketType::Request))),
            Self::Missions => Some(snapshot.missions.len()),
            Self::Checks => Some(super::checks::count(snapshot)),
            Self::Sessions => Some(snapshot.sessions.len()),
            Self::Drives => Some(snapshot.ledger.drives.len()),
        }
    }
}

/// Where a slot sits in the sidebar (DEC-0076).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// Home and Inbox.
    Top,
    /// Deliveries, Decisions and Tickets, after a blank row.
    Steer,
    Knowledge,
    Discovery,
    Build,
    Factory,
    /// Preferences, apart: one person's, not the factory's.
    Bottom,
}

impl Group {
    /// The name drawn above the group's pages, for the four sections.
    pub const fn title(self) -> Option<&'static str> {
        match self {
            Self::Knowledge => Some("Knowledge"),
            Self::Discovery => Some("Discovery"),
            Self::Build => Some("Build"),
            Self::Factory => Some("Factory"),
            Self::Top | Self::Steer | Self::Bottom => None,
        }
    }
}

/// A page of DEC-0076's table, declared once: the sidebar, the digits and the help read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub name: &'static str,
    pub group: Group,
    pub key: Option<char>,
    /// The page once it is built; until then the slot is not shown and its key says so.
    pub page: Option<Page>,
    /// A ticket type's page: shown under Tickets only while Tickets or one of them is open.
    pub ticket_type: bool,
}

const fn slot(name: &'static str, group: Group, key: Option<char>, page: Option<Page>) -> Slot {
    Slot {
        name,
        group,
        key,
        page,
        ticket_type: false,
    }
}

/// A ticket type whose records have no page yet.
const fn ticket_type_unbuilt(name: &'static str) -> Slot {
    Slot {
        name,
        group: Group::Steer,
        key: None,
        page: None,
        ticket_type: true,
    }
}

const fn ticket_type(name: &'static str, page: Page) -> Slot {
    Slot {
        name,
        group: Group::Steer,
        key: None,
        page: Some(page),
        ticket_type: true,
    }
}

/// Every page of DEC-0076, in the sidebar's order, with its digit and whether it is built.
pub const SLOTS: [Slot; 29] = [
    slot("Home", Group::Top, Some('1'), Some(Page::Home)),
    slot("Inbox", Group::Top, Some('2'), Some(Page::Inbox)),
    // The page of DEC-0048's deliveries, until MIS-0126 splits them into deliveries and
    // the strategic deliveries of DEC-0063.
    slot(
        "Deliveries",
        Group::Steer,
        Some('3'),
        Some(Page::Deliveries),
    ),
    slot("Decisions", Group::Steer, None, Some(Page::Decisions)),
    slot("Tickets", Group::Steer, Some('4'), Some(Page::Tickets)),
    ticket_type_unbuilt("Questions"),
    ticket_type("Bugs", Page::Bugs),
    ticket_type("Incidents", Page::Incidents),
    ticket_type("Risks", Page::Risks),
    ticket_type("Debt", Page::Debt),
    ticket_type("Tasks", Page::Tasks),
    ticket_type("Requests", Page::Requests),
    slot("Product", Group::Knowledge, Some('5'), Some(Page::Product)),
    slot("Architecture", Group::Knowledge, None, None),
    slot("Shaping", Group::Discovery, Some('6'), None),
    slot("Research", Group::Discovery, None, None),
    slot("Sketches", Group::Discovery, None, None),
    slot("Bench", Group::Discovery, None, None),
    slot("Deliveries", Group::Build, None, None),
    slot("Missions", Group::Build, Some('7'), Some(Page::Missions)),
    slot("Checks", Group::Build, None, Some(Page::Checks)),
    slot("Releases", Group::Build, None, None),
    slot("Production", Group::Factory, Some('8'), None),
    slot("Health", Group::Factory, Some('9'), None),
    slot("Cost", Group::Factory, Some('0'), None),
    slot("Sessions", Group::Factory, None, Some(Page::Sessions)),
    slot("Drives", Group::Factory, None, Some(Page::Drives)),
    slot("Settings", Group::Factory, None, Some(Page::Settings)),
    slot("Preferences", Group::Bottom, None, Some(Page::Preferences)),
];

/// The slot a digit names.
pub fn slot_of_key(c: char) -> Option<&'static Slot> {
    SLOTS.iter().find(|slot| slot.key == Some(c))
}

/// Whether the ticket types' pages show: while Tickets or one of them is open.
fn tickets_open(current: Page) -> bool {
    current
        .slot()
        .is_some_and(|slot| slot.ticket_type || slot.name == "Tickets")
}

/// One row of the sidebar's list of pages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// A blank row: between the top pages and the rest, before each section's name, and
    /// before Preferences. The first rows to go when the list does not fit.
    Blank,
    /// A section's name.
    Title(&'static str),
    Entry(Entry),
}

/// How a page shows the records it has (DEC-0081).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Board,
    List,
}

impl Layout {
    /// The word `view.toml` keeps.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Board => "board",
            Self::List => "list",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        [Self::Board, Self::List]
            .into_iter()
            .find(|layout| layout.key() == key)
    }

    pub const fn other(self) -> Self {
        match self {
            Self::Board => Self::List,
            Self::List => Self::Board,
        }
    }
}

/// One entry of the sidebar and the number shown on its right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub page: Page,
    pub count: Option<usize>,
}

/// The sidebar below the project's name: the rows of its pages, and the two counts at the
/// bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sidebar {
    pub project: String,
    pub lines: Vec<Line>,
    /// The line under the project selector, when the project has a fault.
    pub warning: Option<String>,
    pub running: usize,
    pub queued: usize,
}

impl Sidebar {
    /// The pages in the order the sidebar lists them.
    pub fn pages(&self) -> Vec<Page> {
        self.lines
            .iter()
            .filter_map(|line| match line {
                Line::Entry(entry) => Some(entry.page),
                Line::Blank | Line::Title(_) => None,
            })
            .collect()
    }

    /// The lines for `rows` rows: every line when they fit, else without the blank rows
    /// (DEC-0076).
    pub fn fitted(&self, rows: usize) -> Vec<Line> {
        if self.lines.len() <= rows {
            self.lines.clone()
        } else {
            self.lines
                .iter()
                .filter(|line| !matches!(line, Line::Blank))
                .cloned()
                .collect()
        }
    }
}

/// The sidebar with `current` open: the built pages of [`SLOTS`] by group, a section's name
/// over the first page it shows, and nothing for a section with no page built.
pub fn sidebar(snapshot: &Snapshot, current: Page) -> Sidebar {
    let mut lines = Vec::new();
    let mut group = Group::Top;
    for slot in &SLOTS {
        let Some(page) = slot.page else {
            continue;
        };
        if slot.ticket_type && !tickets_open(current) {
            continue;
        }
        if slot.group != group {
            group = slot.group;
            lines.push(Line::Blank);
            if let Some(title) = group.title() {
                lines.push(Line::Title(title));
            }
        }
        lines.push(Line::Entry(Entry {
            page,
            count: page.count(snapshot),
        }));
    }
    Sidebar {
        project: snapshot.repo.clone(),
        lines,
        warning: snapshot
            .project
            .as_ref()
            .and_then(super::project::Project::warning),
        running: snapshot.running.len(),
        queued: snapshot.queued.len(),
    }
}

/// How many records the Inbox lists, each once (DEC-0083).
pub fn inbox_count(snapshot: &Snapshot) -> usize {
    inbox(snapshot, snapshot.read_at)
        .iter()
        .map(|row| row.id.as_str())
        .collect::<std::collections::BTreeSet<_>>()
        .len()
}

/// Home's counts line. `need you` and `queued` are what `status` and `view --all` count;
/// `running` is the live sessions of "Running now", every role included, so the two agree
/// (DEC-0098); `done` and `abandoned` split the Done section, so they add up to `status`'s
/// `done`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub need: usize,
    pub running: usize,
    pub queued: usize,
    pub done: usize,
    pub abandoned: usize,
}

pub fn counts(snapshot: &Snapshot) -> Counts {
    Counts {
        need: count(snapshot, Section::Waiting),
        running: snapshot.running.len(),
        queued: snapshot.queued.len(),
        done: count(snapshot, Section::Done).saturating_sub(snapshot.abandoned_total),
        abandoned: snapshot.abandoned_total,
    }
}

/// A row of the Inbox: what `status` lists, in its order and words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboxRow {
    pub id: String,
    pub title: String,
    /// The state and what the row waits for, as `status` says them.
    pub reason: String,
    /// The short fact of Home's card: the mission of a question, `proposed`, `draft to
    /// validate`, `held: ` and its reason.
    pub short: String,
    pub age: String,
    pub mission: Option<String>,
}

/// The mark of an Inbox row, from the kind of its identifier.
pub fn kind_icon(id: &str) -> Icon {
    match crate::ui::kind_word(id) {
        "mission" => Icon::Mission,
        "question" => Icon::Question,
        "alert" => Icon::Alert,
        "delivery" => Icon::Delivery,
        "decision" => Icon::Decision,
        // What waits on the human and has no glyph of its own.
        _ => Icon::Needs,
    }
}

pub fn inbox(snapshot: &Snapshot, now: Timestamp) -> Vec<InboxRow> {
    let at = now.as_unix_seconds();
    let waiting = snapshot.waiting.iter().map(|item| {
        let held = item
            .held
            .as_ref()
            .map_or_else(String::new, |hold| format!(": {}", hold.reason));
        let state = item.row.state_text();
        let short = match crate::ui::kind_word(&item.row.id) {
            "question" => item
                .mission
                .map_or_else(|| "question".to_owned(), |mission| mission.to_string()),
            "decision" => snapshot
                .ledger
                .decisions
                .iter()
                .find(|decision| decision.id.to_string() == item.row.id)
                .and_then(|decision| decision.template.as_ref())
                .map_or_else(
                    || "proposed".to_owned(),
                    |template| {
                        format!(
                            "proposed {} {}",
                            template.kind.as_str(),
                            template.size.as_str()
                        )
                    },
                ),
            "mission" => match (state, &item.held) {
                ("draft", _) => "draft to validate".to_owned(),
                (_, Some(hold)) => format!("held: {}", hold.reason),
                ("problem", _) => "needs a decision".to_owned(),
                _ => state.to_owned(),
            },
            "delivery" => "draft delivery".to_owned(),
            // A raised alert: its level says how soon.
            "alert" => snapshot
                .ledger
                .notes
                .iter()
                .find(|note| note.id == item.row.id)
                .and_then(|note| note.level)
                .map_or_else(|| state.to_owned(), |level| format!("{state} {level}")),
            // A ticket the triage agent recommended on says what and by whom.
            _ => snapshot
                .ledger
                .tickets
                .iter()
                .find(|ticket| ticket.id.to_string() == item.row.id)
                .and_then(|ticket| ticket.recommendation.as_ref())
                .map_or_else(
                    || state.to_owned(),
                    |recommendation| {
                        format!(
                            "recommended {} by {}",
                            crate::ticket::advice_words(&recommendation.advice),
                            recommendation.by.as_str()
                        )
                    },
                ),
        };
        InboxRow {
            id: item.row.id.clone(),
            short,
            title: item.row.title.clone(),
            reason: format!(
                "{} · waits for {}{held}",
                item.row.state_text(),
                item.waits_for
            ),
            age: span(at.saturating_sub(item.since.as_unix_seconds())),
            mission: item
                .mission
                .map(|mission| mission.to_string())
                .or_else(|| item.row.id.starts_with("MIS-").then(|| item.row.id.clone())),
        }
    });
    let orphans = snapshot.orphans.iter().map(|mission| InboxRow {
        id: mission.mission.id.to_string(),
        title: mission.mission.title.clone(),
        reason: orphan_note(mission),
        short: orphan_note(mission),
        age: String::new(),
        mission: Some(mission.mission.id.to_string()),
    });
    let mut rows: Vec<InboxRow> = waiting.chain(orphans).collect();
    // A failed run that did not go back to a coder is the human's to look at (DEC-0078). A
    // mission already listed says so on its own row, so it is not listed twice.
    for record in snapshot.runs.iter().filter(|run| run.needs_the_human()) {
        let id = record.mission.to_string();
        let said = format!("run #{} failed and nothing went back", record.run.run);
        match rows.iter_mut().find(|row| row.id == id) {
            Some(row) => row.reason = format!("{} · {said}", row.reason),
            None => rows.push(InboxRow {
                id: id.clone(),
                title: snapshot
                    .missions
                    .get(&id)
                    .map(|mission| mission.mission.title.clone())
                    .unwrap_or_default(),
                reason: said,
                short: format!("run #{} failed", record.run.run),
                age: span(at.saturating_sub(record.at.as_unix_seconds())),
                mission: Some(id),
            }),
        }
    }
    rows
}

/// The glyph of a mission's own state, in every column, row, card and ticket (DEC-0060).
pub const fn mission_glyph(state: MissionState) -> Icon {
    match state {
        MissionState::Draft => Icon::Draft,
        MissionState::Ready => Icon::Ready,
        MissionState::Running | MissionState::Checks => Icon::Running,
        MissionState::Review | MissionState::Human => Icon::Review,
        MissionState::Done => Icon::Done,
        MissionState::Problem => Icon::Problem,
        MissionState::Held => Icon::Held,
        MissionState::Abandoned => Icon::Abandoned,
    }
}

/// The five columns of the Missions board (DEC-0060).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissionColumn {
    Draft,
    Ready,
    InProgress,
    InReview,
    Done,
}

impl MissionColumn {
    pub const ALL: [Self; 5] = [
        Self::Draft,
        Self::Ready,
        Self::InProgress,
        Self::InReview,
        Self::Done,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Ready => "Ready",
            Self::InProgress => "In progress",
            Self::InReview => "In review",
            Self::Done => "Done",
        }
    }

    pub const fn glyph(self) -> Icon {
        match self {
            Self::Draft => mission_glyph(MissionState::Draft),
            Self::Ready => mission_glyph(MissionState::Ready),
            Self::InProgress => mission_glyph(MissionState::Running),
            Self::InReview => mission_glyph(MissionState::Review),
            Self::Done => mission_glyph(MissionState::Done),
        }
    }
}

/// The column of a state: Running, Problem and Held are in progress. Abandoned is off the
/// board: it shows only in a list (DEC-0081).
pub const fn mission_column(state: MissionState) -> Option<MissionColumn> {
    match state {
        MissionState::Draft => Some(MissionColumn::Draft),
        MissionState::Ready => Some(MissionColumn::Ready),
        MissionState::Running
        | MissionState::Checks
        | MissionState::Problem
        | MissionState::Held => Some(MissionColumn::InProgress),
        MissionState::Review | MissionState::Human => Some(MissionColumn::InReview),
        MissionState::Done => Some(MissionColumn::Done),
        MissionState::Abandoned => None,
    }
}

/// A mission as a card of the board and a row of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionCard {
    pub id: String,
    pub title: String,
    pub state: MissionState,
    /// None for a mission off the board.
    pub column: Option<MissionColumn>,
    /// The top-right fact of a card: the phase and duration of a live session, `queued
    /// 1st`, the round, or the head of a merge.
    pub corner: String,
    /// What the column does not already say.
    pub line: String,
    pub difficulty: String,
    pub round: u8,
    /// How many merge rounds the mission has had (DEC-0042).
    pub merge_rounds: u8,
    /// The age at the far right of a row.
    pub age: String,
    /// The mission waits on its blocking question.
    pub asked: bool,
    /// A session of the mission is live.
    pub live: bool,
    /// The milestones done and all of them, for a mission that is not closed.
    pub progress: Option<(usize, usize)>,
}

/// `1st`, `2nd`, `3rd`, `4th`, ...
fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

fn card_of(snapshot: &Snapshot, mission: &MissionSnapshot, now: Timestamp) -> MissionCard {
    let id = mission.mission.id.to_string();
    let mission_id = id.clone();
    let at = now.as_unix_seconds();
    let live = snapshot
        .running
        .iter()
        .filter(|session| session.mission == Some(mission.mission.id))
        .max_by_key(|session| (session.started_at, session.id));
    let queued = snapshot
        .queued
        .iter()
        .position(|queued| queued.mission.id == mission.mission.id);
    let finished = snapshot
        .done
        .iter()
        .find(|finished| finished.snapshot.mission.id == mission.mission.id);
    let waiting = snapshot
        .waiting
        .iter()
        .find(|item| item.row.id == id)
        .map(|item| item.since);
    let question = snapshot.waiting.iter().find(|item| {
        !item.non_blocking
            && item.mission == Some(mission.mission.id)
            && item.row.id.starts_with("QST-")
    });
    let live_span =
        live.map(|session| span(at.saturating_sub(session.started_at.as_unix_seconds())));
    let corner = if let (Some(session), Some(span)) = (live, &live_span) {
        // The phase is the role, as the Phases tab and `run` name it.
        format!("{} {span}", session.role)
    } else if let Some(position) = queued {
        format!("queued {}", ordinal(position + 1))
    } else if let Some(finished) = finished {
        finished.head.clone()
    } else if mission.round > 0 {
        format!("round {}", mission.round)
    } else {
        String::new()
    };
    let line = if let Some(hold) = &mission.held {
        format!("held: {}", hold.reason)
    } else if let Some(question) = question {
        format!("{} waits on you", question.row.id)
    } else if let Some(session) = live {
        format!("{} {}", session.role, session.id)
    } else {
        match mission.state {
            MissionState::Draft => "to validate".to_owned(),
            MissionState::Problem => "needs a decision".to_owned(),
            MissionState::Abandoned => "abandoned".to_owned(),
            MissionState::Checks => "checks running".to_owned(),
            MissionState::Review => "in review".to_owned(),
            MissionState::Human => "waits for a human".to_owned(),
            MissionState::Running
                if snapshot
                    .orphans
                    .iter()
                    .any(|o| o.mission.id == mission.mission.id) =>
            {
                orphan_note(mission)
            }
            MissionState::Done if queued.is_some() => "merge to do".to_owned(),
            MissionState::Ready
            | MissionState::Running
            | MissionState::Done
            | MissionState::Held => String::new(),
        }
    };
    let age = if let Some(span) = live_span {
        span
    } else if let Some(since) = waiting {
        span(at.saturating_sub(since.as_unix_seconds()))
    } else if let Some(finished) = finished {
        span(at.saturating_sub(finished.at.as_unix_seconds()))
    } else {
        String::new()
    };
    MissionCard {
        id,
        title: mission.mission.title.clone(),
        state: mission.state,
        column: mission_column(mission.state),
        corner,
        line,
        difficulty: mission
            .mission
            .difficulty
            .map_or_else(String::new, |difficulty| difficulty.to_string()),
        round: mission.round,
        merge_rounds: mission.merge_rounds,
        age,
        asked: question.is_some(),
        live: live.is_some(),
        progress: snapshot.milestones.get(&mission_id).copied(),
    }
}

/// Every mission, by column and then by identifier, and last the missions off the board:
/// the list shows these in this order, a board its columns.
pub fn missions(snapshot: &Snapshot, now: Timestamp) -> Vec<Vec<MissionCard>> {
    let cards: Vec<MissionCard> = snapshot
        .missions
        .values()
        .map(|mission| card_of(snapshot, mission, now))
        .collect();
    MissionColumn::ALL
        .into_iter()
        .map(Some)
        .chain([None])
        .map(|column| {
            cards
                .iter()
                .filter(|card| card.column == column)
                .cloned()
                .collect()
        })
        .collect()
}

/// The four columns of the Sessions board (DEC-0060).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionColumn {
    Running,
    Waiting,
    Ended,
    Failed,
}

impl SessionColumn {
    pub const ALL: [Self; 4] = [Self::Running, Self::Waiting, Self::Ended, Self::Failed];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Waiting => "Waiting",
            Self::Ended => "Ended",
            Self::Failed => "Failed",
        }
    }

    /// The state this column holds, as a view's filter names it.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Ended => "ended",
            Self::Failed => "failed",
        }
    }

    /// The mark of the column. A running session spins where it is drawn.
    pub const fn glyph(self) -> Icon {
        match self {
            Self::Running => Icon::Running,
            Self::Waiting => Icon::Wait,
            Self::Ended => Icon::Check,
            Self::Failed => Icon::Fail,
        }
    }
}

/// The column of a session: live ones in Running, `Waiting` in Waiting, an exit with code
/// 0 in Ended, and any other end in Failed, as a session that was lost.
pub fn session_column(session: &Session, now: Timestamp) -> SessionColumn {
    match session.state(now) {
        SessionState::Running | SessionState::Stale => SessionColumn::Running,
        SessionState::Lost => SessionColumn::Failed,
        SessionState::Ended => match session.end {
            Some(SessionEnd::Ended { how, .. }) => match how {
                Ending::Waiting => SessionColumn::Waiting,
                Ending::Exited { code: 0 } => SessionColumn::Ended,
                Ending::Exited { .. } | Ending::TimedOut | Ending::Interrupted | Ending::Failed => {
                    SessionColumn::Failed
                }
            },
            Some(SessionEnd::Lost { .. }) | None => SessionColumn::Failed,
        },
    }
}

/// A session as a card of the board and a row of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCard {
    pub id: String,
    pub mission: String,
    pub mission_title: String,
    pub mission_state: Option<MissionState>,
    pub role: String,
    pub host: String,
    pub column: SessionColumn,
    /// How long it ran, or has run so far.
    pub corner: String,
    /// What the column does not already say: why it failed, how it was silent, or the
    /// mission it works on.
    pub line: String,
}

fn session_card(snapshot: &Snapshot, session: &Session, now: Timestamp) -> SessionCard {
    let at = now.as_unix_seconds();
    let state = session.state(now);
    let column = session_column(session, now);
    let ended = session.end.map_or(at, |end| end.at().as_unix_seconds());
    let mission = crate::shown::mission_word(session.mission);
    let found = snapshot.missions.get(&mission);
    let title = found.map_or_else(String::new, |found| found.mission.title.clone());
    let line = match column {
        SessionColumn::Failed => how_text(session, state),
        SessionColumn::Running => match state {
            SessionState::Stale => format!(
                "silent for {}",
                span(at.saturating_sub(session.last_heartbeat.as_unix_seconds()))
            ),
            SessionState::Running | SessionState::Ended | SessionState::Lost => title.clone(),
        },
        // What it waits on: the question it asked, when it is still open.
        SessionColumn::Waiting => snapshot
            .asked_by
            .get(&session.id.to_string())
            .map_or_else(|| title.clone(), |question| format!("on {question}")),
        SessionColumn::Ended => title.clone(),
    };
    SessionCard {
        id: session.id.to_string(),
        mission_title: title,
        mission_state: found.map(|found| found.state),
        mission,
        role: session.role.to_string(),
        host: session.host.clone(),
        column,
        corner: span(ended.saturating_sub(session.started_at.as_unix_seconds())),
        line,
    }
}

/// Every session, by column and then newest first.
pub fn sessions(snapshot: &Snapshot, now: Timestamp) -> Vec<Vec<SessionCard>> {
    let mut ordered: Vec<&Session> = snapshot.sessions.iter().collect();
    ordered.sort_by_key(|session| std::cmp::Reverse((session.started_at, session.id)));
    SessionColumn::ALL
        .into_iter()
        .map(|column| {
            ordered
                .iter()
                .filter(|session| session_column(session, now) == column)
                .map(|session| session_card(snapshot, session, now))
                .collect()
        })
        .collect()
}

/// One live session of Home's second card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningNow {
    pub id: String,
    pub mission: String,
    pub role: String,
    pub title: String,
    pub duration: String,
}

pub fn running_now(snapshot: &Snapshot, now: Timestamp) -> Vec<RunningNow> {
    let at = now.as_unix_seconds();
    snapshot
        .running
        .iter()
        .map(|session| RunningNow {
            id: session.id.to_string(),
            mission: crate::shown::mission_word(session.mission),
            role: session.role.to_string(),
            title: snapshot
                .missions
                .get(&crate::shown::mission_word(session.mission))
                .map_or_else(String::new, |found| found.mission.title.clone()),
            duration: span(at.saturating_sub(session.started_at.as_unix_seconds())),
        })
        .collect()
}
