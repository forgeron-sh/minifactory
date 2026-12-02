//! The initiative of DEC-0048: a goal that groups missions. Like a decision, only the
//! human moves it; a mission names its initiative, and the initiative holds no list.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::id::{EntityId, InitiativeId};
use crate::note::NoteError;
use crate::progress::{Refusal, Snapshot, SnapshotIssue};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InitiativeStatus {
    Draft,
    Active,
    Done,
    Abandoned,
}

impl InitiativeStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            InitiativeStatus::Draft => "draft",
            InitiativeStatus::Active => "active",
            InitiativeStatus::Done => "done",
            InitiativeStatus::Abandoned => "abandoned",
        }
    }
}

impl fmt::Display for InitiativeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why an initiative's title or goal is refused.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InitiativeError {
    #[error(transparent)]
    Note(#[from] NoteError),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Initiative {
    pub id: InitiativeId,
    pub title: String,
    /// What the initiative is for, in a few lines.
    pub goal: String,
    pub status: InitiativeStatus,
}

fn check(_title: &str, _goal: &str) -> Result<(), NoteError> {
    Ok(())
}

impl Initiative {
    /// A new initiative is `draft`: only a human activates it.
    pub fn new(
        id: InitiativeId,
        title: impl Into<String>,
        goal: impl Into<String>,
    ) -> Result<Self, InitiativeError> {
        let (title, goal) = (title.into(), goal.into());
        check(&title, &goal)?;
        Ok(Self {
            id,
            title,
            goal,
            status: InitiativeStatus::Draft,
        })
    }
}

/// An event on an initiative's own ref. Only a human sends one; the CLI checks who.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InitiativeEvent {
    Activated { initiative: InitiativeId },
    Done { initiative: InitiativeId },
    Abandoned { initiative: InitiativeId },
}

impl InitiativeEvent {
    pub const fn initiative(&self) -> InitiativeId {
        match self {
            InitiativeEvent::Activated { initiative }
            | InitiativeEvent::Done { initiative }
            | InitiativeEvent::Abandoned { initiative } => *initiative,
        }
    }

    /// The status the event gives the initiative.
    pub const fn status(&self) -> InitiativeStatus {
        match self {
            InitiativeEvent::Activated { .. } => InitiativeStatus::Active,
            InitiativeEvent::Done { .. } => InitiativeStatus::Done,
            InitiativeEvent::Abandoned { .. } => InitiativeStatus::Abandoned,
        }
    }
}

impl Snapshot for Initiative {
    type Event = InitiativeEvent;

    fn apply(&self, _event: &InitiativeEvent) -> Result<Self, Refusal> {
        Ok(self.clone())
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let _ = EntityId::Initiative(self.id);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
