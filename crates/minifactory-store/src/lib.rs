//! What Minifactory does to the code in git: worktrees, the base branch, the local merge
//! and the content hash of files. The factory's own state is the server's (DEC-0109):
//! this crate holds none of it. Only this crate and the CLI do I/O: every rule comes from
//! `minifactory-model`.

mod config;
mod error;
mod folder;
mod git;
mod hash;
pub mod layout;
mod merge;
mod worktree;

use std::fmt;
use std::path::Path;

use gix::ObjectId;

pub use error::StoreError;
pub use folder::{File, fit_folder, folder_error, make_writable, read_folder, remove};
pub use merge::{Prepared, PreparedMerge};
pub use minifactory_model::stored::{Record, RecordOf, Stored};
pub use worktree::{MissionWorktree, Removal};

/// A commit of the code, as read by a caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Head(ObjectId);

impl fmt::Display for Head {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// A head printed by [`Head`]'s `Display`.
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

/// One git repository.
pub struct Store {
    repo: gix::Repository,
}

impl Store {
    /// Opens the repository at `path`, its working tree or its git directory.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let repo =
            gix::open(path.as_ref()).map_err(StoreError::git("cannot open the repository"))?;
        Ok(Self { repo })
    }
}
