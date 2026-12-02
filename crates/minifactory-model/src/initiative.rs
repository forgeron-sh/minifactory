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
    /// The rule on a title, checked before an identifier is allocated: one line, not blank.
    pub fn check(title: &str) -> Result<(), InitiativeError> {
        if title.trim().is_empty() {
            return Err(InitiativeError::BlankTitle);
        }
        if title.chars().any(char::is_control) {
            return Err(InitiativeError::ControlInTitle);
        }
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
    /// each, `None` for a mission that cannot be read: it is neither unstarted nor
    /// finished, so it keeps the initiative active.
    pub fn derive(
        states: impl IntoIterator<Item = Option<MissionState>>,
    ) -> (InitiativeState, InitiativeProgress) {
        let (mut total, mut done) = (0, 0);
        let (mut all_unstarted, mut all_finished) = (true, true);
        for state in states {
            total += 1;
            if state == Some(MissionState::Done) {
                done += 1;
            }
            all_unstarted &= state.is_some_and(unstarted);
            all_finished &= state.is_some_and(finished);
        }
        let state = if all_unstarted {
            // No mission is also here: nothing has started.
            InitiativeState::Planned
        } else if all_finished {
            InitiativeState::Done
        } else {
            InitiativeState::Active
        };
        (state, InitiativeProgress { done, total })
    }
}

/// A mission nobody has started: it counts as planned work.
const fn unstarted(state: MissionState) -> bool {
    match state {
        MissionState::Draft | MissionState::Ready => true,
        MissionState::Running
        | MissionState::Review
        | MissionState::Done
        | MissionState::Problem
        | MissionState::Abandoned
        | MissionState::Held => false,
    }
}

/// A mission that needs nothing more: done, or given up.
const fn finished(state: MissionState) -> bool {
    match state {
        MissionState::Done | MissionState::Abandoned => true,
        MissionState::Draft
        | MissionState::Ready
        | MissionState::Running
        | MissionState::Review
        | MissionState::Problem
        | MissionState::Held => false,
    }
}

impl Snapshot for Initiative {
    type Event = InitiativeEvent;

    fn apply(&self, event: &InitiativeEvent) -> Result<Self, Refusal> {
        let initiative = self.id;
        let mut next = self.clone();
        match event {
            InitiativeEvent::MissionAdded { mission } => {
                if self.missions.contains(mission) {
                    return Err(Refusal::InitiativeHoldsMission {
                        initiative,
                        mission: *mission,
                    });
                }
                next.missions.push(*mission);
            }
            InitiativeEvent::MissionRemoved { mission } => {
                let Some(position) = self.missions.iter().position(|held| held == mission) else {
                    return Err(Refusal::InitiativeLacksMission {
                        initiative,
                        mission: *mission,
                    });
                };
                next.missions.remove(position);
            }
        }
        Ok(next)
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let initiative = self.id;
        Self::check(&self.title)
            .map_err(|error| SnapshotIssue::Initiative { initiative, error })?;
        for (index, mission) in self.missions.iter().enumerate() {
            if self.missions.iter().take(index).any(|held| held == mission) {
                return Err(SnapshotIssue::InitiativeMissionTwice {
                    initiative,
                    mission: *mission,
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
