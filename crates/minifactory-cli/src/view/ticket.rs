//! The tickets of DEC-0060 as data: what a record opens into, its tabs, and what each tab
//! reads from the store. No terminal here, so it is tested without one.

use std::collections::BTreeSet;

use super::model::Snapshot;

/// What a ticket is about. Each kind has its own tabs and properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Mission,
    Session,
    Drive,
    Decision,
    Question,
    Initiative,
    /// A note of any of the six types of DEC-0046.
    Note,
    /// A record the mission does not list a ticket for, such as a milestone: its `show`.
    Other,
}

/// What a ticket reads from the store besides the snapshot.
#[derive(Debug, Clone, Default)]
pub enum Body {
    #[default]
    Nothing,
}

/// An open ticket and the place in it.
#[derive(Debug, Clone)]
pub struct Ticket {
    pub id: String,
    pub kind: Kind,
    pub tab: usize,
    pub sel: usize,
    pub scroll: usize,
    /// The folders of a drive tree that are open: they start closed.
    pub open: BTreeSet<String>,
    /// The file of a drive tree that is shown instead of the tree.
    pub file: Option<String>,
    pub body: Body,
}

impl Ticket {
    /// The ticket of the record `id`, read from the repository `snapshot` came from.
    pub fn open(_snapshot: &Snapshot, _id: &str) -> Option<Self> {
        None
    }
}
