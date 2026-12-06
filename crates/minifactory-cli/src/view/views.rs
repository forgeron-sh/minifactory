//! Saved views (DEC-0061): a view is a name and a filter over the rows of one page. The
//! defaults are fixed here; the human's own come from `views.toml` (see `saved`). Pure
//! functions of the rows, so they are tested without a terminal.

use std::collections::{BTreeMap, BTreeSet};

use super::ledger::{DecisionRow, DeliveryRow, DriveRow};
use super::model::{Section, Snapshot};
use super::pages::{MissionCard, Page, SessionCard};
use super::tickets::{Scope, TicketRow};
use minifactory_model::TicketType;

/// The pages that have views: every page with rows of its own (DEC-0061).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ViewPage {
    Deliveries,
    Missions,
    Sessions,
    Drives,
    Decisions,
    Tickets,
    Bugs,
    Incidents,
    Risks,
    Debt,
    Tasks,
    Requests,
}

impl ViewPage {
    pub const ALL: [Self; 12] = [
        Self::Deliveries,
        Self::Missions,
        Self::Sessions,
        Self::Drives,
        Self::Decisions,
        Self::Tickets,
        Self::Bugs,
        Self::Incidents,
        Self::Risks,
        Self::Debt,
        Self::Tasks,
        Self::Requests,
    ];

    /// The page's name in `views.toml`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Deliveries => "deliveries",
            Self::Missions => "missions",
            Self::Sessions => "sessions",
            Self::Drives => "drives",
            Self::Decisions => "decisions",
            Self::Tickets => "tickets",
            Self::Bugs => "bugs",
            Self::Incidents => "incidents",
            Self::Risks => "risks",
            Self::Debt => "debt",
            Self::Tasks => "tasks",
            Self::Requests => "requests",
        }
    }

    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|page| page.key() == word)
    }

    /// The page of the shell this is, when it has views: Inbox has none, and Home has no
    /// rows of its own.
    pub const fn of(page: Page) -> Option<Self> {
        match page {
            Page::Deliveries => Some(Self::Deliveries),
            Page::Missions => Some(Self::Missions),
            Page::Sessions => Some(Self::Sessions),
            Page::Drives => Some(Self::Drives),
            Page::Decisions => Some(Self::Decisions),
            Page::Tickets => Some(Self::Tickets),
            Page::Bugs => Some(Self::Bugs),
            Page::Incidents => Some(Self::Incidents),
            Page::Risks => Some(Self::Risks),
            Page::Debt => Some(Self::Debt),
            Page::Tasks => Some(Self::Tasks),
            Page::Requests => Some(Self::Requests),
            Page::Home
            | Page::Inbox
            | Page::Product
            | Page::Checks
            | Page::Settings
            | Page::Preferences => None,
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|page| *page == self).unwrap_or(0)
    }

    /// The fields a filter of this page can set, each with its values, in the order the
    /// editor lists them (DEC-0061's first table).
    pub const fn fields(self) -> &'static [(Field, &'static [&'static str])] {
        match self {
            Self::Deliveries => &[(Field::State, &["draft", "active", "done", "abandoned"])],
            Self::Missions => &[
                (
                    Field::State,
                    &[
                        "draft",
                        "ready",
                        "running",
                        "review",
                        "done",
                        "problem",
                        "held",
                        "abandoned",
                    ],
                ),
                (Field::Difficulty, &["low", "medium", "high"]),
            ],
            Self::Sessions => &[
                (Field::State, &["running", "waiting", "ended", "failed"]),
                (
                    Field::Role,
                    &["author", "coder", "reviewer", "fixer", "steward"],
                ),
            ],
            Self::Drives => &[
                (Field::Scope, &["project", "delivery", "mission", "session"]),
                (Field::State, &["active", "cleaned"]),
            ],
            Self::Decisions => &[(
                Field::State,
                &["proposed", "accepted", "superseded", "rejected"],
            )],
            Self::Tickets => &[
                (
                    Field::Type,
                    &["bug", "incident", "risk", "debt", "task", "request"],
                ),
                (Field::State, TICKET_STATES),
                (Field::Priority, &["urgent", "high", "medium", "low"]),
            ],
            Self::Bugs
            | Self::Incidents
            | Self::Risks
            | Self::Debt
            | Self::Tasks
            | Self::Requests => &[(Field::State, TICKET_STATES)],
        }
    }
}

/// The statuses of a ticket, the values of its `state` field.
const TICKET_STATES: &[&str] = &[
    "triage",
    "backlog",
    "shaping",
    "planned",
    "in_progress",
    "done",
    "wont_do",
];

impl ViewPage {
    /// What a page of tickets lists, none for the other pages.
    pub const fn ticket_scope(self) -> Option<Scope> {
        match self {
            Self::Tickets => Some(Scope::All),
            Self::Bugs => Some(Scope::Type(TicketType::Bug)),
            Self::Incidents => Some(Scope::Type(TicketType::Incident)),
            Self::Risks => Some(Scope::Type(TicketType::Risk)),
            Self::Debt => Some(Scope::Type(TicketType::Debt)),
            Self::Tasks => Some(Scope::Type(TicketType::Task)),
            Self::Requests => Some(Scope::Type(TicketType::Request)),
            Self::Deliveries | Self::Missions | Self::Sessions | Self::Drives | Self::Decisions => {
                None
            }
        }
    }
}

/// What a filter can test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    State,
    Difficulty,
    Role,
    Scope,
    /// A ticket's type.
    Type,
    Priority,
}

impl Field {
    /// The field's name in `views.toml`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::State => "state",
            Self::Difficulty => "difficulty",
            Self::Role => "role",
            Self::Scope => "scope",
            Self::Type => "type",
            Self::Priority => "priority",
        }
    }
}

/// For some fields, the values a row may have: a row is kept when, for every field with a
/// set, its value is in the set. A field without a set keeps everything.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter(pub BTreeMap<Field, BTreeSet<&'static str>>);

impl Filter {
    /// A filter of these fields and the values each allows. An empty set sets nothing.
    pub fn of(sets: &[(Field, &[&'static str])]) -> Self {
        Self(
            sets.iter()
                .filter(|(_, values)| !values.is_empty())
                .map(|(field, values)| (*field, values.iter().copied().collect()))
                .collect(),
        )
    }
}

/// A saved view of one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub name: String,
    pub filter: Filter,
    /// "Needs you": a fixed rule of the Missions page, not a field (DEC-0061).
    pub needs_you: bool,
    /// Made by the human, so it can be edited and deleted.
    pub own: bool,
}

impl View {
    /// A view the human made.
    pub fn own(name: impl Into<String>, filter: Filter) -> Self {
        Self {
            name: name.into(),
            filter,
            needs_you: false,
            own: true,
        }
    }
}

/// The statuses of a ticket that is not closed.
const OPEN: &[&str] = &["triage", "backlog", "shaping", "planned", "in_progress"];

/// The default views of `page`, the same for everyone (DEC-0061's second table).
pub fn defaults(page: ViewPage) -> Vec<View> {
    let named = |name: &str, sets: &[(Field, &[&'static str])]| View {
        name: name.to_owned(),
        filter: Filter::of(sets),
        needs_you: false,
        own: false,
    };
    let state = |name: &str, values: &[&'static str]| named(name, &[(Field::State, values)]);
    let all = named("All", &[]);
    match page {
        ViewPage::Deliveries => vec![
            all,
            state("Active", &["active"]),
            state("Planned", &["draft"]),
            state("Done", &["done"]),
        ],
        ViewPage::Missions => vec![
            all,
            state("Active", &["running", "review"]),
            state("Backlog", &["draft", "ready"]),
            // A rule of `status`, not a field: it cannot be copied into a filter.
            View {
                needs_you: true,
                ..named("Needs you", &[])
            },
            state("Done", &["done", "abandoned"]),
        ],
        ViewPage::Sessions => vec![
            all,
            state("Running", &["running"]),
            state("Waiting", &["waiting"]),
            state("Ended", &["ended"]),
            state("Failed", &["failed"]),
        ],
        ViewPage::Drives => vec![
            all,
            state("Active", &["active"]),
            named("Shared", &[(Field::Scope, &["project"])]),
            state("Cleaned", &["cleaned"]),
        ],
        ViewPage::Decisions => vec![
            all,
            state("Accepted", &["accepted"]),
            state("Pending", &["proposed"]),
            state("Expired", &["superseded"]),
            state("Rejected", &["rejected"]),
        ],
        // DEC-0084: seven views of Tickets, and Open and Closed on each type's page.
        ViewPage::Tickets => vec![
            named("Open", &[(Field::State, OPEN)]),
            state("Triage", &["triage"]),
            state("Backlog", &["backlog"]),
            state("Active", &["planned", "in_progress"]),
            named("Bugs", &[(Field::Type, &["bug", "incident"])]),
            named("Requests", &[(Field::Type, &["request"])]),
            state("Closed", &["done", "wont_do"]),
        ],
        ViewPage::Bugs
        | ViewPage::Incidents
        | ViewPage::Risks
        | ViewPage::Debt
        | ViewPage::Tasks
        | ViewPage::Requests => vec![
            named("Open", &[(Field::State, OPEN)]),
            state("Closed", &["done", "wont_do"]),
        ],
    }
}

impl Filter {
    /// Whether a row is kept: for every field with a set, `value` of the row is in it. A row
    /// with no value for a field with a set is not kept.
    fn keeps<'a>(&self, value: impl Fn(Field) -> Option<&'a str>) -> bool {
        self.0
            .iter()
            .all(|(field, set)| value(*field).is_some_and(|value| set.contains(value)))
    }
}

/// `text` as a value, when there is one.
fn some(text: &str) -> Option<&str> {
    (!text.is_empty()).then_some(text)
}

fn mission_value(card: &MissionCard, field: Field) -> Option<&str> {
    match field {
        Field::State => Some(card.state.as_str()),
        Field::Difficulty => some(&card.difficulty),
        Field::Role | Field::Scope | Field::Type | Field::Priority => None,
    }
}

fn session_value(card: &SessionCard, field: Field) -> Option<&str> {
    match field {
        Field::State => Some(card.column.word()),
        Field::Role => some(&card.role),
        Field::Difficulty | Field::Scope | Field::Type | Field::Priority => None,
    }
}

fn delivery_value(row: &DeliveryRow, field: Field) -> Option<&str> {
    match field {
        Field::State => Some(row.status.as_str()),
        Field::Difficulty | Field::Role | Field::Scope | Field::Type | Field::Priority => None,
    }
}

fn drive_value(row: &DriveRow, field: Field) -> Option<&str> {
    match field {
        Field::State => Some(row.state),
        Field::Scope => Some(row.scope),
        Field::Difficulty | Field::Role | Field::Type | Field::Priority => None,
    }
}

fn decision_value(row: &DecisionRow, field: Field) -> Option<&str> {
    match field {
        Field::State => Some(row.status.as_str()),
        Field::Difficulty | Field::Role | Field::Scope | Field::Type | Field::Priority => None,
    }
}

fn ticket_value(row: &TicketRow, field: Field) -> Option<&str> {
    match field {
        Field::State => Some(row.status.as_str()),
        Field::Type => Some(row.ticket_type.as_str()),
        Field::Priority => Some(row.priority),
        Field::Difficulty | Field::Role | Field::Scope => None,
    }
}

/// The missions of each column that `view` keeps: a board shows the same filter as the
/// list, column by column. "Needs you" is the missions the Needs-you section holds.
pub fn filter_missions(
    columns: Vec<Vec<MissionCard>>,
    view: &View,
    snapshot: &Snapshot,
) -> Vec<Vec<MissionCard>> {
    columns
        .into_iter()
        .map(|cards| {
            cards
                .into_iter()
                .filter(|card| {
                    (!view.needs_you || snapshot.places.get(&card.id) == Some(&Section::Waiting))
                        && view.filter.keeps(|field| mission_value(card, field))
                })
                .collect()
        })
        .collect()
}

pub fn filter_sessions(columns: Vec<Vec<SessionCard>>, view: &View) -> Vec<Vec<SessionCard>> {
    columns
        .into_iter()
        .map(|cards| {
            cards
                .into_iter()
                .filter(|card| view.filter.keeps(|field| session_value(card, field)))
                .collect()
        })
        .collect()
}

pub fn filter_deliveries(rows: Vec<DeliveryRow>, view: &View) -> Vec<DeliveryRow> {
    rows.into_iter()
        .filter(|row| view.filter.keeps(|field| delivery_value(row, field)))
        .collect()
}

pub fn filter_drives(rows: Vec<DriveRow>, view: &View) -> Vec<DriveRow> {
    rows.into_iter()
        .filter(|row| view.filter.keeps(|field| drive_value(row, field)))
        .collect()
}

pub fn filter_decisions(rows: Vec<DecisionRow>, view: &View) -> Vec<DecisionRow> {
    rows.into_iter()
        .filter(|row| view.filter.keeps(|field| decision_value(row, field)))
        .collect()
}

/// The tickets of each column that `view` keeps, the last column being what is off the
/// board.
pub fn filter_tickets(columns: Vec<Vec<TicketRow>>, view: &View) -> Vec<Vec<TicketRow>> {
    columns
        .into_iter()
        .map(|rows| {
            rows.into_iter()
                .filter(|row| view.filter.keeps(|field| ticket_value(row, field)))
                .collect()
        })
        .collect()
}
