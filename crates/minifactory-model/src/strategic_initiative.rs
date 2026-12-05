//! The strategic initiative of DEC-0063: why something is worth doing, a measure, a
//! target, what the measure reads now and has read, and the period it is aimed at. Its
//! moves are the human's (DEC-0010); an agent only records a reading of the measure.
//! Its id is provisionally `SIN`, since `INI` still names the old delivery.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::delivery::check_title_and_text;
use crate::id::{DecisionId, EntityId, StrategicInitiativeId};
use crate::note::{self, NoteError};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StrategicStatus {
    Draft,
    Planned,
    Active,
    Review,
    Achieved,
    Dropped,
}

impl StrategicStatus {
    pub const ALL: [StrategicStatus; 6] = [
        StrategicStatus::Draft,
        StrategicStatus::Planned,
        StrategicStatus::Active,
        StrategicStatus::Review,
        StrategicStatus::Achieved,
        StrategicStatus::Dropped,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            StrategicStatus::Draft => "draft",
            StrategicStatus::Planned => "planned",
            StrategicStatus::Active => "active",
            StrategicStatus::Review => "review",
            StrategicStatus::Achieved => "achieved",
            StrategicStatus::Dropped => "dropped",
        }
    }
}

impl fmt::Display for StrategicStatus {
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
pub struct StrategicInitiative {
    pub id: StrategicInitiativeId,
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
    pub status: StrategicStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<DecisionId>,
}

impl StrategicInitiative {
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
        id: StrategicInitiativeId,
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
            status: StrategicStatus::Draft,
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
pub enum StrategicEvent {
    Planned {
        initiative: StrategicInitiativeId,
        decision: DecisionId,
    },
    Activated {
        initiative: StrategicInitiativeId,
    },
    ReviewRequested {
        initiative: StrategicInitiativeId,
    },
    Achieved {
        initiative: StrategicInitiativeId,
    },
    Dropped {
        initiative: StrategicInitiativeId,
    },
    /// A new target, the human's to set: an agent records readings and never moves the
    /// goal they are read against.
    Retargeted {
        initiative: StrategicInitiativeId,
        target: i64,
    },
    /// A reading of the measure: the one event an agent may write.
    Measured {
        initiative: StrategicInitiativeId,
        value: i64,
        at: Timestamp,
    },
}

impl StrategicEvent {
    pub const fn initiative(&self) -> StrategicInitiativeId {
        match self {
            StrategicEvent::Planned { initiative, .. }
            | StrategicEvent::Activated { initiative }
            | StrategicEvent::ReviewRequested { initiative }
            | StrategicEvent::Achieved { initiative }
            | StrategicEvent::Dropped { initiative }
            | StrategicEvent::Retargeted { initiative, .. }
            | StrategicEvent::Measured { initiative, .. } => *initiative,
        }
    }

    /// The status the event moves to, or `None` for a reading.
    pub const fn status(&self) -> Option<StrategicStatus> {
        match self {
            StrategicEvent::Planned { .. } => Some(StrategicStatus::Planned),
            StrategicEvent::Activated { .. } => Some(StrategicStatus::Active),
            StrategicEvent::ReviewRequested { .. } => Some(StrategicStatus::Review),
            StrategicEvent::Achieved { .. } => Some(StrategicStatus::Achieved),
            StrategicEvent::Dropped { .. } => Some(StrategicStatus::Dropped),
            StrategicEvent::Retargeted { .. } | StrategicEvent::Measured { .. } => None,
        }
    }
}

const fn allowed(from: StrategicStatus, to: StrategicStatus) -> bool {
    matches!(
        (from, to),
        (StrategicStatus::Draft, StrategicStatus::Planned)
            | (StrategicStatus::Planned, StrategicStatus::Active)
            | (StrategicStatus::Active, StrategicStatus::Review)
            | (StrategicStatus::Review, StrategicStatus::Achieved)
            | (
                StrategicStatus::Draft
                    | StrategicStatus::Planned
                    | StrategicStatus::Active
                    | StrategicStatus::Review,
                StrategicStatus::Dropped
            )
    )
}

impl Snapshot for StrategicInitiative {
    type Event = StrategicEvent;

    fn apply(&self, event: &StrategicEvent) -> Result<Self, Refusal> {
        let entity = EntityId::StrategicInitiative(self.id);
        if event.initiative() != self.id {
            return Err(Refusal::OtherEntity {
                expected: entity,
                got: EntityId::StrategicInitiative(event.initiative()),
            });
        }
        if let StrategicEvent::Measured { value, at, .. } = event {
            if self.status != StrategicStatus::Active {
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
        if let StrategicEvent::Retargeted { target, .. } = event {
            return match self.status {
                StrategicStatus::Achieved | StrategicStatus::Dropped => {
                    Err(Refusal::MoveOutOfOrder {
                        entity,
                        status: self.status.as_str(),
                        got: "retargeted",
                    })
                }
                StrategicStatus::Draft
                | StrategicStatus::Planned
                | StrategicStatus::Active
                | StrategicStatus::Review => Ok(Self {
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
            StrategicEvent::Planned { decision, .. } => Some(*decision),
            StrategicEvent::Activated { .. }
            | StrategicEvent::ReviewRequested { .. }
            | StrategicEvent::Achieved { .. }
            | StrategicEvent::Dropped { .. }
            | StrategicEvent::Retargeted { .. }
            | StrategicEvent::Measured { .. } => self.plan,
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
                note: EntityId::StrategicInitiative(self.id),
                error,
            }
        })
    }
}

#[cfg(test)]
mod tests;
