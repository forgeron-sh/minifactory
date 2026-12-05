//! What the client returns: the model's snapshots with the sequence they were read at.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use minifactory_model::{Board, EntityId, Role, Timestamp};

/// How many records an entity holds: what a writer gives back to append after what it
/// read, and what the server compares to refuse a write on an entity that moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Head(u64);

impl Head {
    pub const fn new(sequence: u64) -> Self {
        Self(sequence)
    }

    pub const fn sequence(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Head {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Head {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

/// An entity as read: its snapshot, and the sequence it was read at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<S> {
    pub head: Head,
    pub snapshot: S,
}

/// One record of an entity's history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logged<R> {
    pub head: Head,
    /// When it was written, by the server's clock.
    pub at: Timestamp,
    pub record: R,
    pub actor: Option<Role>,
    /// The id of the token that wrote it.
    pub token: String,
}

/// The board of one mission and the sequence of every entity it was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardRead {
    board: Board,
    heads: BTreeMap<EntityId, Head>,
}

impl BoardRead {
    pub(super) const fn new(board: Board, heads: BTreeMap<EntityId, Head>) -> Self {
        Self { board, heads }
    }

    pub const fn board(&self) -> &Board {
        &self.board
    }

    /// The sequence an entity of the board was read at; `None` for one outside it.
    pub fn head(&self, id: EntityId) -> Option<Head> {
        self.heads.get(&id).copied()
    }

    pub(super) fn heads(&self) -> impl Iterator<Item = (EntityId, Head)> + '_ {
        self.heads.iter().map(|(id, head)| (*id, *head))
    }
}
