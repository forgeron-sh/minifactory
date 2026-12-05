//! The strategic initiative of DEC-0063: why something is worth doing, a measure, a
//! target, what the measure reads now and has read, and the period it is aimed at. Its
//! moves are the human's (DEC-0010); an agent only records a reading of the measure.
//! Its id is `INI`; what DEC-0048 called an initiative is the delivery (`DLV`).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::delivery::check_title_and_text;
use crate::id::{DecisionId, EntityId, InitiativeId};
use crate::note::{self, NoteError};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InitiativeStatus {
    Draft,
    Planned,
    Active,
    Review,
    Achieved,
    Dropped,
}

impl InitiativeStatus {
    pub const ALL: [InitiativeStatus; 6] = [
        InitiativeStatus::Draft,
        InitiativeStatus::Planned,
        InitiativeStatus::Active,
        InitiativeStatus::Review,
        InitiativeStatus::Achieved,
        InitiativeStatus::Dropped,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            InitiativeStatus::Draft => "draft",
            InitiativeStatus::Planned => "planned",
            InitiativeStatus::Active => "active",
            InitiativeStatus::Review => "review",
            InitiativeStatus::Achieved => "achieved",
            InitiativeStatus::Dropped => "dropped",
        }
    }
}

impl fmt::Display for InitiativeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One reading of the measure. Whole numbers: the unit is named by the measure, so that
/// a snapshot compares and hashes exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reading {
    pub value: i64,
    pub at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Initiative {
    pub id: InitiativeId,
    pub title: String,
    pub why: String,
    /// What is measured and in which unit, in one line.
    pub measure: String,
    pub target: i64,
    /// The period aimed at, in seconds since the Unix epoch.
    pub from: Timestamp,
    pub to: Timestamp,
    /// Every reading, oldest first; the last one is `current`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<Reading>,
    pub status: InitiativeStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<DecisionId>,
}

impl Initiative {
    /// The rules on the text fields and the period.
    pub fn check(
        title: &str,
        why: &str,
        measure: &str,
        from: Timestamp,
        to: Timestamp,
    ) -> Result<(), NoteError> {
        check_title_and_text(title, "why", why)?;
        note::check_line("measure", measure)?;
        if to <= from {
            return Err(NoteError::EmptyPeriod);
        }
        Ok(())
    }

    /// A new strategic initiative is `draft`, with no reading.
    pub fn new(
        id: InitiativeId,
        title: impl Into<String>,
        why: impl Into<String>,
        measure: impl Into<String>,
        target: i64,
        period: (Timestamp, Timestamp),
    ) -> Result<Self, NoteError> {
        let (title, why, measure) = (title.into(), why.into(), measure.into());
        Self::check(&title, &why, &measure, period.0, period.1)?;
        Ok(Self {
            id,
            title,
            why,
            measure,
            target,
            from: period.0,
            to: period.1,
            history: Vec::new(),
            status: InitiativeStatus::Draft,
            plan: None,
        })
    }

    /// What the measure read last.
    pub fn current(&self) -> Option<i64> {
        self.history.last().map(|reading| reading.value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InitiativeEvent {
    Planned {
        initiative: InitiativeId,
        decision: DecisionId,
    },
    Activated {
        initiative: InitiativeId,
    },
    ReviewRequested {
        initiative: InitiativeId,
    },
    Achieved {
        initiative: InitiativeId,
    },
    Dropped {
        initiative: InitiativeId,
    },
    /// A new target, the human's to set: an agent records readings and never moves the
    /// goal they are read against.
    Retargeted {
        initiative: InitiativeId,
        target: i64,
    },
    /// A reading of the measure: the one event an agent may write.
    Measured {
        initiative: InitiativeId,
        value: i64,
        at: Timestamp,
    },
}

impl InitiativeEvent {
    pub const fn initiative(&self) -> InitiativeId {
        match self {
            InitiativeEvent::Planned { initiative, .. }
            | InitiativeEvent::Activated { initiative }
            | InitiativeEvent::ReviewRequested { initiative }
            | InitiativeEvent::Achieved { initiative }
            | InitiativeEvent::Dropped { initiative }
            | InitiativeEvent::Retargeted { initiative, .. }
            | InitiativeEvent::Measured { initiative, .. } => *initiative,
        }
    }

    /// The status the event moves to, or `None` for a reading.
    pub const fn status(&self) -> Option<InitiativeStatus> {
        match self {
            InitiativeEvent::Planned { .. } => Some(InitiativeStatus::Planned),
            InitiativeEvent::Activated { .. } => Some(InitiativeStatus::Active),
            InitiativeEvent::ReviewRequested { .. } => Some(InitiativeStatus::Review),
            InitiativeEvent::Achieved { .. } => Some(InitiativeStatus::Achieved),
            InitiativeEvent::Dropped { .. } => Some(InitiativeStatus::Dropped),
            InitiativeEvent::Retargeted { .. } | InitiativeEvent::Measured { .. } => None,
        }
    }
}

const fn allowed(from: InitiativeStatus, to: InitiativeStatus) -> bool {
    matches!(
        (from, to),
        (InitiativeStatus::Draft, InitiativeStatus::Planned)
            | (InitiativeStatus::Planned, InitiativeStatus::Active)
            | (InitiativeStatus::Active, InitiativeStatus::Review)
            | (InitiativeStatus::Review, InitiativeStatus::Achieved)
            | (
                InitiativeStatus::Draft
                    | InitiativeStatus::Planned
                    | InitiativeStatus::Active
                    | InitiativeStatus::Review,
                InitiativeStatus::Dropped
            )
    )
}

impl Snapshot for Initiative {
    type Event = InitiativeEvent;

    fn apply(&self, event: &InitiativeEvent) -> Result<Self, Refusal> {
        let entity = EntityId::Initiative(self.id);
        if event.initiative() != self.id {
            return Err(Refusal::OtherEntity {
                expected: entity,
                got: EntityId::Initiative(event.initiative()),
            });
        }
        if let InitiativeEvent::Measured { value, at, .. } = event {
            if self.status != InitiativeStatus::Active {
                return Err(Refusal::NotMeasurable {
                    entity,
                    status: self.status.as_str(),
                });
            }
            let mut next = self.clone();
            next.history.push(Reading {
                value: *value,
                at: *at,
            });
            return Ok(next);
        }
        if let InitiativeEvent::Retargeted { target, .. } = event {
            return match self.status {
                InitiativeStatus::Achieved | InitiativeStatus::Dropped => {
                    Err(Refusal::MoveOutOfOrder {
                        entity,
                        status: self.status.as_str(),
                        got: "retargeted",
                    })
                }
                InitiativeStatus::Draft
                | InitiativeStatus::Planned
                | InitiativeStatus::Active
                | InitiativeStatus::Review => Ok(Self {
                    target: *target,
                    ..self.clone()
                }),
            };
        }
        let Some(to) = event.status() else {
            return Ok(self.clone());
        };
        if !allowed(self.status, to) {
            return Err(Refusal::MoveOutOfOrder {
                entity,
                status: self.status.as_str(),
                got: to.as_str(),
            });
        }
        let plan = match event {
            InitiativeEvent::Planned { decision, .. } => Some(*decision),
            InitiativeEvent::Activated { .. }
            | InitiativeEvent::ReviewRequested { .. }
            | InitiativeEvent::Achieved { .. }
            | InitiativeEvent::Dropped { .. }
            | InitiativeEvent::Retargeted { .. }
            | InitiativeEvent::Measured { .. } => self.plan,
        };
        Ok(Self {
            status: to,
            plan,
            ..self.clone()
        })
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        Self::check(&self.title, &self.why, &self.measure, self.from, self.to).map_err(|error| {
            SnapshotIssue::Note {
                note: EntityId::Initiative(self.id),
                error,
            }
        })
    }
}

#[cfg(test)]
mod tests;
