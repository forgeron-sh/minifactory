//! The state of the screen and what each key does to it. No terminal here.

use crossterm::event::KeyEvent;
use minifactory_model::Timestamp;

use super::model::{Selection, Snapshot};

/// What a key asks for (DEC-0027). Nothing else is bound in this first version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Tab,
    Enter,
    Esc,
    Refresh,
    Quit,
}

/// The action a key asks for, if it asks for one.
pub fn action(_key: KeyEvent) -> Option<Action> {
    None
}

/// What the loop does after a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    /// Read the store now.
    Reread,
    Quit,
}

/// An open detail: the text of `board` or `show` for one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detail {
    pub id: String,
    pub text: String,
    pub scroll: u16,
}

pub struct App {
    pub snapshot: Snapshot,
    pub selection: Selection,
    pub detail: Option<Detail>,
}

impl App {
    pub fn new(snapshot: Snapshot) -> Self {
        Self {
            snapshot,
            selection: Selection::first(),
            detail: None,
        }
    }

    pub fn handle(&mut self, _action: Action) -> Flow {
        Flow::Continue
    }

    /// Takes a new reading, keeping the place and refreshing an open detail.
    pub fn refresh(&mut self, _snapshot: Snapshot) {}

    /// The clock the rows are drawn at: the time of the last reading.
    pub const fn now(&self) -> Timestamp {
        self.snapshot.read_at
    }
}
