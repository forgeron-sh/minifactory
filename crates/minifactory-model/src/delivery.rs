//! The delivery of DEC-0063: the entity that groups missions toward a result. It is the
//! DEC-0048 initiative renamed, with its origin, the strategic initiative it serves and
//! a longer life cycle. Every move after the draft is the human's (DEC-0010): a plan
//! decision authorizes `draft → planned`, and accepting it is what moves the delivery.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::id::{DecisionId, DeliveryId, EntityId, InitiativeId, PitchId};
use crate::note::{self, NoteError};
use crate::progress::{Refusal, Snapshot, SnapshotIssue};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryStatus {
    Draft,
    Planned,
    Active,
    Review,
    Done,
    Abandoned,
}

impl DeliveryStatus {
    pub const ALL: [DeliveryStatus; 6] = [
        DeliveryStatus::Draft,
        DeliveryStatus::Planned,
        DeliveryStatus::Active,
        DeliveryStatus::Review,
        DeliveryStatus::Done,
        DeliveryStatus::Abandoned,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            DeliveryStatus::Draft => "draft",
            DeliveryStatus::Planned => "planned",
            DeliveryStatus::Active => "active",
            DeliveryStatus::Review => "review",
            DeliveryStatus::Done => "done",
            DeliveryStatus::Abandoned => "abandoned",
        }
    }
}

impl fmt::Display for DeliveryStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Who proposed the delivery. The triage agent proposes drafts and nothing else (DEC-0063).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Human,
    Triage,
    /// Created by the bet on this pitch (DEC-0072).
    Pitch(PitchId),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delivery {
    pub id: DeliveryId,
    pub title: String,
    /// The result aimed at, in a few lines.
    pub goal: String,
    pub status: DeliveryStatus,
    pub origin: Origin,
    /// The strategic initiative it serves, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initiative: Option<InitiativeId>,
    /// The plan decision that authorized `draft → planned`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<DecisionId>,
    /// The pitches a bet added to it after it started. The one it originates in is `origin`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pitches: Vec<PitchId>,
}

/// The title and goal rules, those of a note.
pub(crate) fn check_title_and_text(
    title: &str,
    field: &'static str,
    text: &str,
) -> Result<(), NoteError> {
    note::check_line("title", title)?;
    if text.trim().is_empty() {
        return Err(NoteError::BlankLine { field });
    }
    note::check_body(text)
}

impl Delivery {
    /// The rules on the title and the goal, for a caller that checks them before it
    /// allocates an identifier.
    pub fn check(title: &str, goal: &str) -> Result<(), NoteError> {
        check_title_and_text(title, "goal", goal)
    }

    /// A new delivery is `draft`: only the human moves it on.
    pub fn new(
        id: DeliveryId,
        title: impl Into<String>,
        goal: impl Into<String>,
        origin: Origin,
        initiative: Option<InitiativeId>,
    ) -> Result<Self, NoteError> {
        let (title, goal) = (title.into(), goal.into());
        Self::check(&title, &goal)?;
        Ok(Self {
            id,
            title,
            goal,
            status: DeliveryStatus::Draft,
            origin,
            initiative,
            plan: None,
            pitches: Vec::new(),
        })
    }
}

/// An event on a delivery. Only a human sends one; the store checks who.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryEvent {
    /// Written when the human accepts the plan decision `decision`.
    Planned {
        delivery: DeliveryId,
        decision: DecisionId,
    },
    Activated {
        delivery: DeliveryId,
    },
    ReviewRequested {
        delivery: DeliveryId,
    },
    Done {
        delivery: DeliveryId,
    },
    Abandoned {
        delivery: DeliveryId,
    },
    /// A bet added `pitch` to the delivery while it is active; the status stays.
    PitchAdded {
        delivery: DeliveryId,
        pitch: PitchId,
    },
}

impl DeliveryEvent {
    pub const fn delivery(&self) -> DeliveryId {
        match self {
            DeliveryEvent::Planned { delivery, .. }
            | DeliveryEvent::Activated { delivery }
            | DeliveryEvent::ReviewRequested { delivery }
            | DeliveryEvent::Done { delivery }
            | DeliveryEvent::Abandoned { delivery }
            | DeliveryEvent::PitchAdded { delivery, .. } => *delivery,
        }
    }

    /// The status the event gives the delivery, if it moves it.
    pub const fn status(&self) -> Option<DeliveryStatus> {
        match self {
            DeliveryEvent::Planned { .. } => Some(DeliveryStatus::Planned),
            DeliveryEvent::Activated { .. } => Some(DeliveryStatus::Active),
            DeliveryEvent::ReviewRequested { .. } => Some(DeliveryStatus::Review),
            DeliveryEvent::Done { .. } => Some(DeliveryStatus::Done),
            DeliveryEvent::Abandoned { .. } => Some(DeliveryStatus::Abandoned),
            DeliveryEvent::PitchAdded { .. } => None,
        }
    }
}

/// Whether the life cycle `draft → planned → active → review → done` allows `from → to`,
/// and the abandonment of anything not yet finished.
const fn allowed(from: DeliveryStatus, to: DeliveryStatus) -> bool {
    matches!(
        (from, to),
        (DeliveryStatus::Draft, DeliveryStatus::Planned)
            | (DeliveryStatus::Planned, DeliveryStatus::Active)
            | (DeliveryStatus::Active, DeliveryStatus::Review)
            | (DeliveryStatus::Review, DeliveryStatus::Done)
            | (
                DeliveryStatus::Draft
                    | DeliveryStatus::Planned
                    | DeliveryStatus::Active
                    | DeliveryStatus::Review,
                DeliveryStatus::Abandoned
            )
    )
}

impl Snapshot for Delivery {
    type Event = DeliveryEvent;

    fn apply(&self, event: &DeliveryEvent) -> Result<Self, Refusal> {
        if event.delivery() != self.id {
            return Err(Refusal::OtherEntity {
                expected: EntityId::Delivery(self.id),
                got: EntityId::Delivery(event.delivery()),
            });
        }
        if let DeliveryEvent::PitchAdded { pitch, .. } = event {
            if self.status != DeliveryStatus::Active || self.pitches.contains(pitch) {
                return Err(Refusal::MoveOutOfOrder {
                    entity: EntityId::Delivery(self.id),
                    status: self.status.as_str(),
                    got: "a pitch added",
                });
            }
            let mut pitches = self.pitches.clone();
            pitches.push(*pitch);
            return Ok(Self {
                pitches,
                ..self.clone()
            });
        }
        let Some(to) = event.status() else {
            return Ok(self.clone());
        };
        if !allowed(self.status, to) {
            return Err(Refusal::MoveOutOfOrder {
                entity: EntityId::Delivery(self.id),
                status: self.status.as_str(),
                got: to.as_str(),
            });
        }
        let plan = match event {
            DeliveryEvent::Planned { decision, .. } => Some(*decision),
            DeliveryEvent::Activated { .. }
            | DeliveryEvent::ReviewRequested { .. }
            | DeliveryEvent::Done { .. }
            | DeliveryEvent::Abandoned { .. }
            | DeliveryEvent::PitchAdded { .. } => self.plan,
        };
        Ok(Self {
            status: to,
            plan,
            ..self.clone()
        })
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        Self::check(&self.title, &self.goal).map_err(|error| SnapshotIssue::Note {
            note: EntityId::Delivery(self.id),
            error,
        })
    }
}

#[cfg(test)]
mod tests;
