//! Minifactory's model in git refs (DEC-0006, DEC-0009).
//!
//! Every entity has its own ref under `refs/minifactory/`. Each event is a commit whose
//! tree holds `event.json` and `state.json`, the snapshot after that event, so a reader
//! shows an entity from its latest commit and the parent chain is its history. This
//! crate and the CLI are the only ones that do I/O: every rule comes from
//! `minifactory-model`.

mod allocate;
mod config;
mod drive;
mod error;
mod group;
mod hash;
pub mod layout;
mod lock;
mod log;
mod merge;
mod read;
mod transport;
mod worktree;
mod write;

use std::cell::Cell;
use std::fmt;
use std::path::Path;
use std::time::Duration;

use gix::ObjectId;

pub use config::AUTHORITY_KEY;
pub use drive::{Changes, DriveRead, DriveSave, DriveSize, Saved, fit_folder};
pub use error::StoreError;
use lock::LOCK_WAIT;
pub use lock::{Writer, set_lock_hook};
pub use log::LogKept;
pub use merge::{Prepared, PreparedMerge};
pub use minifactory_model::stored::{Record, RecordOf, Stored};
pub use read::{BoardRead, Entry, Listing, Logged, Mismatch, Stray, StrayReason};
pub use transport::{Fetched, Flagged, Pushed, Synced};
pub use worktree::{MissionWorktree, Removal};

/// The commit a ref points to, as read by a caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Head(ObjectId);

impl fmt::Display for Head {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// A head printed by [`Head`]'s `Display`, as a caller keeps it in a file.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a commit id")]
pub struct HeadError(String);

impl std::str::FromStr for Head {
    type Err = HeadError;

    fn from_str(text: &str) -> Result<Self, HeadError> {
        ObjectId::from_hex(text.as_bytes())
            .map(Head)
            .map_err(|_| HeadError(text.to_owned()))
    }
}

/// One git repository holding Minifactory's refs.
pub struct Store {
    repo: gix::Repository,
    /// Whether this value holds the store lock now. The value is not `Send`, so a plain
    /// cell is enough: a method that takes the lock while it is held would wait for its
    /// own holder (NB-0036).
    holds_lock: Cell<bool>,
    /// How long a writer waits for another writer's lock before it reports it.
    lock_wait: Duration,
}

impl Store {
    /// Opens the repository at `path`, its working tree or its git directory.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let repo =
            gix::open(path.as_ref()).map_err(StoreError::git("cannot open the repository"))?;
        Ok(Self {
            repo,
            holds_lock: Cell::new(false),
            lock_wait: LOCK_WAIT,
        })
    }

    /// This store with `wait` as its lock wait in place of the default.
    #[must_use]
    pub const fn with_lock_wait(mut self, wait: Duration) -> Self {
        self.lock_wait = wait;
        self
    }

    /// How long a writer waits for a held lock before it reports it.
    pub const fn lock_wait(&self) -> Duration {
        self.lock_wait
    }
}
