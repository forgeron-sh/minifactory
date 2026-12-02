//! Saved views (DEC-0061): a view is a name and a filter over the rows of one page. The
//! defaults are fixed here; the human's own come from `views.toml` (see `saved`). Pure
//! functions of the rows, so they are tested without a terminal.

use std::collections::{BTreeMap, BTreeSet};

use super::ledger::{DecisionRow, DriveRow, InitiativeRow, NoteRow, QuestionRow};
use super::model::Snapshot;
use super::pages::{MissionCard, Page, SessionCard};

/// The pages that have views: every page with rows of its own (DEC-0061).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ViewPage {
    Initiatives,
    Missions,
    Sessions,
    Drives,
    Notebooks,
    Decisions,
    Questions,
}

impl ViewPage {
    pub const ALL: [Self; 7] = [
        Self::Initiatives,
        Self::Missions,
        Self::Sessions,
        Self::Drives,
        Self::Notebooks,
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
            Self::Notebooks => "notebooks",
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
            Page::Notebooks => Some(Self::Notebooks),
            Page::Decisions => Some(Self::Decisions),
            Page::Questions => Some(Self::Questions),
            Page::Home | Page::Inbox => None,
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
            Self::Notebooks => &[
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

/// The default views of `page`, the same for everyone.
pub fn defaults(_page: ViewPage) -> Vec<View> {
    Vec::new()
}

pub fn filter_missions(
    columns: Vec<Vec<MissionCard>>,
    _view: &View,
    _snapshot: &Snapshot,
) -> Vec<Vec<MissionCard>> {
    columns
}

pub fn filter_sessions(columns: Vec<Vec<SessionCard>>, _view: &View) -> Vec<Vec<SessionCard>> {
    columns
}

pub fn filter_initiatives(rows: Vec<InitiativeRow>, _view: &View) -> Vec<InitiativeRow> {
    rows
}

pub fn filter_drives(rows: Vec<DriveRow>, _view: &View) -> Vec<DriveRow> {
    rows
}

pub fn filter_notes(rows: Vec<NoteRow>, _view: &View) -> Vec<NoteRow> {
    rows
}

pub fn filter_decisions(rows: Vec<DecisionRow>, _view: &View) -> Vec<DecisionRow> {
    rows
}

pub fn filter_questions(rows: Vec<QuestionRow>, _view: &View) -> Vec<QuestionRow> {
    rows
}
