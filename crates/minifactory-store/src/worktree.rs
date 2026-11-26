//! A mission's worktree and branch (DEC-0022): `minifactory/<MIS-ID>`, checked out at
//! `.minifactory/worktrees/<MIS-ID>/` under the main worktree's root.

use std::path::PathBuf;

use minifactory_model::MissionId;

use crate::{Store, StoreError};

/// The worktree of a mission, after an add.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionWorktree {
    pub path: PathBuf,
    /// False when the worktree was already there on the mission's branch.
    pub created: bool,
}

/// What a removal did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removal {
    pub path: PathBuf,
    /// False when no worktree existed.
    pub removed: bool,
}

impl Store {
    /// Creates the mission's branch and worktree, or finds them.
    pub fn add_mission_worktree(&self, mission: MissionId) -> Result<MissionWorktree, StoreError> {
        Err(StoreError::WorktreeHeld {
            path: PathBuf::from(mission.to_string()),
            reason: "not implemented".to_owned(),
        })
    }

    /// Removes the mission's worktree and keeps its branch.
    pub fn remove_mission_worktree(&self, mission: MissionId) -> Result<Removal, StoreError> {
        Err(StoreError::WorktreeHeld {
            path: PathBuf::from(mission.to_string()),
            reason: "not implemented".to_owned(),
        })
    }
}
