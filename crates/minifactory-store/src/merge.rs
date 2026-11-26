//! Merging a mission's branch into the base in a temporary worktree, then moving the base
//! (DEC-0022, DEC-0024).

use std::path::PathBuf;

use minifactory_model::MissionId;

use crate::{Head, Removal, Store, StoreError};

/// A merge commit made in a temporary worktree, not yet applied to the base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedMerge {
    /// The base branch, without `refs/heads/`.
    pub base: String,
    pub commit: Head,
    /// The base's tip the merge started from.
    pub tip: Head,
    /// The temporary worktree.
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prepared {
    AlreadyMerged,
    Ready(PreparedMerge),
}

impl Store {
    pub fn prepare_merge(&self, _mission: MissionId) -> Result<Prepared, StoreError> {
        Err(unwritten())
    }

    pub fn move_base(&self, _merge: &PreparedMerge) -> Result<(), StoreError> {
        Err(unwritten())
    }

    pub fn remove_merge_worktree(&self, _mission: MissionId) -> Result<Removal, StoreError> {
        Err(unwritten())
    }
}

fn unwritten() -> StoreError {
    StoreError::Missing {
        reference: "the merge".to_owned(),
    }
}
