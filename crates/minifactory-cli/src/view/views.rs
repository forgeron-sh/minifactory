//! Saved views (DEC-0061): a view is a name and a filter over the rows of one page. The
//! defaults are fixed here; the human's own come from `views.toml` (see `saved`). Pure
//! functions of the rows, so they are tested without a terminal.

use std::collections::{BTreeMap, BTreeSet};

use super::ledger::{DecisionRow, DriveRow, InitiativeRow, NoteRow, QuestionRow};
use super::model::{Section, Snapshot};
use super::pages::{MissionCard, Page, SessionCard};

/// The pages that have views: every page with rows of its own (DEC-0061).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ViewPage {
    Initiatives,
    Missions,
    Sessions,
    Drives,
    Notes,
    Decisions,
    Questions,
}

impl ViewPage {
    pub const ALL: [Self; 7] = [
        Self::Initiatives,
        Self::Missions,
        Self::Sessions,
        Self::Drives,
        Self::Notes,
        Self::Decisions,
        Self::Questions,
    ];

    /// The page's name in `views.toml`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Initiatives => "initiatives",
            Self::Missions => "missions",
            Self::Sessions => "sessions",
            Self::Drives => "drives",
            Self::Notes => "notes",
            Self::Decisions => "decisions",
            Self::Questions => "questions",
        }
    }

    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|page| page.key() == word)
    }

    /// The page of the shell this is, when it has views: Inbox has none, and Home has no
    /// rows of its own.
    pub const fn of(page: Page) -> Option<Self> {
        match page {
            Page::Initiatives => Some(Self::Initiatives),
            Page::Missions => Some(Self::Missions),
            Page::Sessions => Some(Self::Sessions),
            Page::Drives => Some(Self::Drives),
            Page::Notes => Some(Self::Notes),
            Page::Decisions => Some(Self::Decisions),
            Page::Questions => Some(Self::Questions),
            Page::Home | Page::Inbox | Page::Project | Page::Settings => None,
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|page| *page == self).unwrap_or(0)
    }

    /// The fields a filter of this page can set, each with its values, in the order the
    /// editor lists them (DEC-0061's first table).
    pub const fn fields(self) -> &'static [(Field, &'static [&'static str])] {
        match self {
            Self::Initiatives => &[(Field::State, &["draft", "active", "done", "abandoned"])],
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
                (Field::Lane, &["light", "full"]),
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
                (
                    Field::Scope,
                    &["project", "initiative", "mission", "session"],
                ),
                (Field::State, &["active", "cleaned"]),
            ],
            Self::Notes => &[
                (
                    Field::Type,
                    &["note", "defect", "debt", "risk", "trap", "alert"],
                ),
                (
                    Field::Status,
                    &[
                        "open",
                        "active",
                        "raised",
                        "acknowledged",
                        "fixed",
                        "mitigated",
                        "accepted",
                        "archived",
                        "obsolete",
                        "closed",
                    ],
                ),
                (Field::Scope, &["project", "initiative", "mission"]),
                (Field::Level, &["warning", "critical"]),
                (Field::Severity, &["critical", "high", "medium", "low"]),
                (Field::Priority, &["urgent", "high", "medium", "low"]),
            ],
            Self::Decisions => &[(
                Field::State,
                &["proposed", "accepted", "superseded", "rejected"],
            )],
            Self::Questions => &[
                (Field::State, &["open", "answered"]),
                (Field::Blocking, &["yes", "no"]),
                (
                    Field::AskedBy,
                    &["author", "coder", "reviewer", "fixer", "steward", "human"],
                ),
            ],
        }
    }
}

/// What a filter can test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    State,
    Lane,
    Difficulty,
    Role,
    Scope,
    Type,
    Status,
    Blocking,
    AskedBy,
    Level,
    Severity,
    Priority,
}

impl Field {
    /// The field's name in `views.toml`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::State => "state",
            Self::Lane => "lane",
            Self::Difficulty => "difficulty",
            Self::Role => "role",
            Self::Scope => "scope",
            Self::Type => "type",
            Self::Status => "status",
            Self::Blocking => "blocking",
            Self::AskedBy => "asked_by",
            Self::Level => "level",
            Self::Severity => "severity",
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
        ViewPage::Initiatives => vec![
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
            state("Done", &["done"]),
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
        ViewPage::Notes => vec![
            all,
            named(
                "Open",
                &[(Field::Status, &["open", "active", "raised", "acknowledged"])],
            ),
            named("Fixed", &[(Field::Status, &["fixed"])]),
        ],
        ViewPage::Decisions => vec![
            all,
            state("Accepted", &["accepted"]),
            state("Pending", &["proposed"]),
            state("Expired", &["superseded"]),
            state("Rejected", &["rejected"]),
        ],
        ViewPage::Questions => vec![
            all,
            state("Open", &["open"]),
            state("Answered", &["answered"]),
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
        Field::Lane => some(&card.lane),
        Field::Difficulty => some(&card.difficulty),
        Field::Role
        | Field::Scope
        | Field::Type
        | Field::Status
        | Field::Blocking
        | Field::AskedBy
        | Field::Level
        | Field::Severity
        | Field::Priority => None,
    }
}

fn session_value(card: &SessionCard, field: Field) -> Option<&str> {
    match field {
        Field::State => Some(card.column.word()),
        Field::Role => some(&card.role),
        Field::Lane
        | Field::Difficulty
        | Field::Scope
        | Field::Type
        | Field::Status
        | Field::Blocking
        | Field::AskedBy
        | Field::Level
        | Field::Severity
        | Field::Priority => None,
    }
}

fn initiative_value(row: &InitiativeRow, field: Field) -> Option<&str> {
    match field {
        Field::State => Some(row.status.as_str()),
        Field::Lane
        | Field::Difficulty
        | Field::Role
        | Field::Scope
        | Field::Type
        | Field::Status
        | Field::Blocking
        | Field::AskedBy
        | Field::Level
        | Field::Severity
        | Field::Priority => None,
    }
}

fn drive_value(row: &DriveRow, field: Field) -> Option<&str> {
    match field {
        Field::State => Some(row.state),
        Field::Scope => Some(row.scope),
        Field::Lane
        | Field::Difficulty
        | Field::Role
        | Field::Type
        | Field::Status
        | Field::Blocking
        | Field::AskedBy
        | Field::Level
        | Field::Severity
        | Field::Priority => None,
    }
}

fn note_value(row: &NoteRow, field: Field) -> Option<&str> {
    match field {
        Field::Type => Some(row.word),
        Field::Status => Some(row.status),
        Field::Scope => Some(row.scope_kind),
        Field::Level => row.level,
        Field::Severity => row.severity,
        Field::Priority => row.priority,
        Field::State
        | Field::Lane
        | Field::Difficulty
        | Field::Role
        | Field::Blocking
        | Field::AskedBy => None,
    }
}

fn decision_value(row: &DecisionRow, field: Field) -> Option<&str> {
    match field {
        Field::State => Some(row.status.as_str()),
        Field::Lane
        | Field::Difficulty
        | Field::Role
        | Field::Scope
        | Field::Type
        | Field::Status
        | Field::Blocking
        | Field::AskedBy
        | Field::Level
        | Field::Severity
        | Field::Priority => None,
    }
}

fn question_value(row: &QuestionRow, field: Field) -> Option<&str> {
    match field {
        Field::State => Some(if row.open { "open" } else { "answered" }),
        Field::Blocking => Some(if row.blocking { "yes" } else { "no" }),
        Field::AskedBy => Some(row.asked_by),
        Field::Lane
        | Field::Difficulty
        | Field::Role
        | Field::Scope
        | Field::Type
        | Field::Status
        | Field::Level
        | Field::Severity
        | Field::Priority => None,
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

pub fn filter_initiatives(rows: Vec<InitiativeRow>, view: &View) -> Vec<InitiativeRow> {
    rows.into_iter()
        .filter(|row| view.filter.keeps(|field| initiative_value(row, field)))
        .collect()
}

pub fn filter_drives(rows: Vec<DriveRow>, view: &View) -> Vec<DriveRow> {
    rows.into_iter()
        .filter(|row| view.filter.keeps(|field| drive_value(row, field)))
        .collect()
}

pub fn filter_notes(rows: Vec<NoteRow>, view: &View) -> Vec<NoteRow> {
    rows.into_iter()
        .filter(|row| view.filter.keeps(|field| note_value(row, field)))
        .collect()
}

pub fn filter_decisions(rows: Vec<DecisionRow>, view: &View) -> Vec<DecisionRow> {
    rows.into_iter()
        .filter(|row| view.filter.keeps(|field| decision_value(row, field)))
        .collect()
}

pub fn filter_questions(rows: Vec<QuestionRow>, view: &View) -> Vec<QuestionRow> {
    rows.into_iter()
        .filter(|row| view.filter.keeps(|field| question_value(row, field)))
        .collect()
}
