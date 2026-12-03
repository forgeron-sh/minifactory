//! The Project page (DEC-0068): how the project is set up, as data. Every fact is read by
//! the code the commands use (`init`, `sync`, `run --dry-run`, `rules check`), so the page
//! and the commands cannot disagree. Pure of the screen, so it is tested without one.

use std::path::Path;

use minifactory_model::Role;
use minifactory_store::Store;

/// How an item stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Set up, or nothing to do.
    Done,
    /// Not there yet: the item says which command sets it up.
    Missing,
    /// There, and a command refuses it, or it could not be read.
    Refused,
    /// A fact with no state to judge.
    Plain,
}

/// One line of a section: what, its value, and the command that changes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub label: String,
    pub value: String,
    pub state: State,
    /// The command that changes it, shown as `→ <command>`.
    pub next: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub title: &'static str,
    pub items: Vec<Item>,
}

/// The four sections of the page, and what the warning line and the sidebar's count are
/// made of.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Project {
    pub sections: Vec<Section>,
    /// The project has no authority, or one `sync` refuses.
    pub no_authority: bool,
    /// The refs of this clone the authority is not known to hold.
    pub unsent: usize,
    /// The roles `run` could not launch now.
    pub cannot_run: Vec<Role>,
}

/// Reads the page for `store`. `agent` is the place of `agent.toml`, resolved once by the
/// caller from the environment.
pub fn read(_store: &Store, _agent: Result<&Path, &str>) -> Project {
    Project::default()
}
