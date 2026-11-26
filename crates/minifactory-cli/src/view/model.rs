//! The screen as data: a reading of the store into four sections, the selection among
//! their items, and the text to draw. No terminal here, so it is tested without one.

use minifactory_model::{MissionSnapshot, Session, Timestamp};
use minifactory_store::Store;

use crate::failure::Failure;
use crate::inbox::Waiting;

/// The four sections, in the order they are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Running,
    Waiting,
    Queued,
    Done,
}

impl Section {
    pub const ALL: [Self; 4] = [Self::Running, Self::Waiting, Self::Queued, Self::Done];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Waiting => "Waiting on you",
            Self::Queued => "Queued",
            Self::Done => "Recently done",
        }
    }
}

/// A mission that is `done` or `abandoned`, and when its last event was written.
#[derive(Debug, Clone)]
pub struct Finished {
    pub snapshot: MissionSnapshot,
    pub at: Timestamp,
}

/// One reading of the store.
pub struct Snapshot {
    pub repo: String,
    pub base: String,
    pub read_at: Timestamp,
    /// Sessions in state `running` or `stale`, in identifier order.
    pub running: Vec<Session>,
    pub waiting: Vec<Waiting>,
    /// The missions of the queue of `orchestrate`, in its order.
    pub queued: Vec<MissionSnapshot>,
    pub done: Vec<Finished>,
}

/// One row of a section: the entity its detail is about, and the text drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub text: String,
}

/// Reads the four sections from `store` at the clock `now`.
pub fn read(_store: &Store, _now: Timestamp) -> Result<Snapshot, Failure> {
    Ok(Snapshot {
        repo: String::new(),
        base: String::new(),
        read_at: Timestamp::from_unix_seconds(0),
        running: Vec::new(),
        waiting: Vec::new(),
        queued: Vec::new(),
        done: Vec::new(),
    })
}

/// The rows of `section` at the clock `now`.
pub fn items(_snapshot: &Snapshot, _section: Section, _now: Timestamp) -> Vec<Item> {
    Vec::new()
}

/// The selected item: a section and a row in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub section: Section,
    pub row: usize,
}

impl Selection {
    pub const fn first() -> Self {
        Self {
            section: Section::Running,
            row: 0,
        }
    }

    pub fn up(self, _snapshot: &Snapshot) -> Self {
        self
    }

    pub fn down(self, _snapshot: &Snapshot) -> Self {
        self
    }

    pub fn tab(self, _snapshot: &Snapshot) -> Self {
        self
    }

    /// The same place after a new reading: kept when it still exists.
    pub fn settle(self, _snapshot: &Snapshot) -> Self {
        self
    }
}

/// What Enter opens: the text of `board` for a mission, of `show` for anything else.
pub fn detail(_id: &str) -> String {
    String::new()
}
