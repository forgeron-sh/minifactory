//! The initiative of DEC-0048: a goal that groups missions. Like a decision, only the
//! human moves it; a mission names its initiative, and the initiative holds no list.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::id::{EntityId, EntityKind, InitiativeId};
use crate::note::{self, NoteError};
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
    #[error("{link} is not a note: an initiative gathers notes, questions and alerts only")]
    LinkNotANote { link: EntityId },
    #[error("{link} is linked twice: a note is gathered once")]
    LinkTwice { link: EntityId },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Initiative {
    pub id: InitiativeId,
    pub title: String,
    /// What the initiative is for, in a few lines.
    pub goal: String,
    pub status: InitiativeStatus,
    /// The notes it gathers (DEC-0051), written once at creation. An initiative stored
    /// before has none, and its snapshot does not write the field, so it reads back the
    /// same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<EntityId>,
}

/// The title and goal rules, those of a note: a title is one line, a goal is a few lines
/// with the cap of a note's body (DEC-0046).
fn check(title: &str, goal: &str) -> Result<(), NoteError> {
    note::check_line("title", title)?;
    if goal.trim().is_empty() {
        return Err(NoteError::BlankLine { field: "goal" });
    }
    note::check_body(goal)
}

/// What an initiative gathers: the seven kinds of note, each once.
fn check_links(links: &[EntityId]) -> Result<(), InitiativeError> {
    for (index, link) in links.iter().enumerate() {
        match link.kind() {
            EntityKind::Note
            | EntityKind::Debt
            | EntityKind::Defect
            | EntityKind::Risk
            | EntityKind::Trap
            | EntityKind::Question
            | EntityKind::Alert => {}
            EntityKind::Mission
            | EntityKind::Milestone
            | EntityKind::Fix
            | EntityKind::Decision
            | EntityKind::Drive
            | EntityKind::Session
            | EntityKind::Initiative
            | EntityKind::Delivery
            | EntityKind::StrategicInitiative
            | EntityKind::Ticket
            | EntityKind::Product
            | EntityKind::Research
            | EntityKind::Bench
            | EntityKind::Architecture => {
                return Err(InitiativeError::LinkNotANote { link: *link });
            }
        }
        if links.iter().take(index).any(|earlier| earlier == link) {
            return Err(InitiativeError::LinkTwice { link: *link });
        }
    }
    Ok(())
}

impl Initiative {
    /// The rules on the title and the goal, for a caller that checks them before it
    /// allocates an identifier.
    pub fn check(title: &str, goal: &str) -> Result<(), InitiativeError> {
        Ok(check(title, goal)?)
    }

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
            links: Vec::new(),
        })
    }

    /// The same initiative gathering `links`, in the order given.
    pub fn with_links(self, links: Vec<EntityId>) -> Result<Self, InitiativeError> {
        check_links(&links)?;
        Ok(Self { links, ..self })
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

    fn apply(&self, event: &InitiativeEvent) -> Result<Self, Refusal> {
        if event.initiative() != self.id {
            return Err(Refusal::OtherInitiative {
                expected: self.id,
                got: event.initiative(),
            });
        }
        let allowed = match (self.status, event) {
            (InitiativeStatus::Draft, InitiativeEvent::Activated { .. })
            | (InitiativeStatus::Active, InitiativeEvent::Done { .. })
            | (
                InitiativeStatus::Draft | InitiativeStatus::Active,
                InitiativeEvent::Abandoned { .. },
            ) => true,
            (InitiativeStatus::Active, InitiativeEvent::Activated { .. })
            | (InitiativeStatus::Draft, InitiativeEvent::Done { .. })
            | (
                InitiativeStatus::Done | InitiativeStatus::Abandoned,
                InitiativeEvent::Activated { .. }
                | InitiativeEvent::Done { .. }
                | InitiativeEvent::Abandoned { .. },
            ) => false,
        };
        if !allowed {
            return Err(Refusal::InitiativeOutOfOrder {
                initiative: self.id,
                status: self.status,
                got: event.status(),
            });
        }
        Ok(Self {
            status: event.status(),
            ..self.clone()
        })
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        check(&self.title, &self.goal).map_err(|error| SnapshotIssue::Note {
            note: EntityId::Initiative(self.id),
            error,
        })?;
        check_links(&self.links).map_err(|error| SnapshotIssue::InitiativeLinks {
            initiative: self.id,
            error,
        })
    }
}

#[cfg(test)]
mod tests;
