//! Missions and decisions, and the links between them.

use std::fmt;
use std::str::FromStr;

use thiserror::Error;

use crate::id::{DecisionId, DriveId, MissionId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionStatus {
    Proposed,
    Accepted,
    Rejected,
    Superseded,
}

impl DecisionStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            DecisionStatus::Proposed => "proposed",
            DecisionStatus::Accepted => "accepted",
            DecisionStatus::Rejected => "rejected",
            DecisionStatus::Superseded => "superseded",
        }
    }
}

impl fmt::Display for DecisionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown decision status {0:?}")]
pub struct DecisionStatusError(String);

impl FromStr for DecisionStatus {
    type Err = DecisionStatusError;

    fn from_str(input: &str) -> Result<Self, DecisionStatusError> {
        [
            DecisionStatus::Proposed,
            DecisionStatus::Accepted,
            DecisionStatus::Rejected,
            DecisionStatus::Superseded,
        ]
        .into_iter()
        .find(|status| status.as_str() == input)
        .ok_or_else(|| DecisionStatusError(input.to_owned()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub id: DecisionId,
    pub title: String,
    pub status: DecisionStatus,
}

impl Decision {
    /// A new decision is `proposed`: only a human accepts it.
    pub fn new(id: DecisionId, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            status: DecisionStatus::Proposed,
        }
    }

    /// Work may build on a decision only once it is accepted.
    pub const fn is_settled(&self) -> bool {
        match self.status {
            DecisionStatus::Accepted => true,
            DecisionStatus::Proposed | DecisionStatus::Rejected | DecisionStatus::Superseded => {
                false
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mission {
    pub id: MissionId,
    pub title: String,
    /// Decisions the mission treats as closed.
    pub decided: Vec<DecisionId>,
    /// Drives the mission declares besides its own automatic one.
    pub drives: Vec<DriveId>,
}

impl Mission {
    pub fn new(id: MissionId, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            decided: Vec::new(),
            drives: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
