//! The initiative of DEC-0047: an aim larger than a mission. It holds missions as events
//! on its own ref, and its state is derived from theirs, never stored.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::flow::MissionState;
use crate::id::{InitiativeId, MissionId};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};

/// Why an initiative cannot be created.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InitiativeError {
    #[error("the title of an initiative cannot be blank")]
    BlankTitle,
    #[error("the title of an initiative holds a control character, such as a line break")]
    ControlInTitle,
}

/// An initiative as created, then as its events leave it: `missions` is the set they
/// give, in the order the missions were added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Initiative {
    pub id: InitiativeId,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
    pub missions: Vec<MissionId>,
}

/// An event on an initiative's ref. Its creation is the first commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InitiativeEvent {
    MissionAdded { mission: MissionId },
    MissionRemoved { mission: MissionId },
}

/// What an initiative has come to, derived from its missions (DEC-0047).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InitiativeState {
    Planned,
    Active,
    Done,
}

impl InitiativeState {
    pub const ALL: [InitiativeState; 3] = [
        InitiativeState::Planned,
        InitiativeState::Active,
        InitiativeState::Done,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            InitiativeState::Planned => "planned",
            InitiativeState::Active => "active",
            InitiativeState::Done => "done",
        }
    }
}

impl fmt::Display for InitiativeState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The missions `Done` over all the missions of an initiative, abandoned ones included
/// in the total.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitiativeProgress {
    pub done: usize,
    pub total: usize,
}

impl fmt::Display for InitiativeProgress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.done, self.total)
    }
}

impl Initiative {
    pub fn check(title: &str) -> Result<(), InitiativeError> {
        let _ = title;
        Ok(())
    }

    pub fn new(
        id: InitiativeId,
        title: impl Into<String>,
        body: impl Into<String>,
        created_at: Timestamp,
    ) -> Result<Self, InitiativeError> {
        let title = title.into();
        Self::check(&title)?;
        Ok(Self {
            id,
            title,
            body: body.into(),
            created_at,
            missions: Vec::new(),
        })
    }

    /// The state and the progress of an initiative whose missions are in `states`, one
    /// each, `None` for a mission that cannot be read.
    pub fn derive(
        states: impl IntoIterator<Item = Option<MissionState>>,
    ) -> (InitiativeState, InitiativeProgress) {
        let _ = states.into_iter().count();
        (
            InitiativeState::Planned,
            InitiativeProgress { done: 0, total: 0 },
        )
    }
}

impl Snapshot for Initiative {
    type Event = InitiativeEvent;

    fn apply(&self, event: &InitiativeEvent) -> Result<Self, Refusal> {
        let _ = event;
        Ok(self.clone())
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        Ok(())
    }
}

#[cfg(test)]
mod tests;
