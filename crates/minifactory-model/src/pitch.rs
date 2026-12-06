//! The pitch of DEC-0072: the step where a problem is understood and a solution tried on
//! paper, before any mission. It holds the problem, the appetite, the solution, what to
//! avoid and the product delta it proposes, with the research and the requests it answers.
//! A pitch never holds missions: betting on it, by accepting a decision, creates a delivery
//! or adds it to an active one.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::id::{DecisionId, DeliveryId, EntityId, InitiativeId, PitchId, ResearchId, TicketId};
use crate::note::{self, NoteError};
use crate::progress::{Refusal, Snapshot, SnapshotIssue};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PitchStatus {
    Idea,
    Exploring,
    Shaped,
    Bet,
    Dropped,
}

impl PitchStatus {
    pub const ALL: [PitchStatus; 5] = [
        PitchStatus::Idea,
        PitchStatus::Exploring,
        PitchStatus::Shaped,
        PitchStatus::Bet,
        PitchStatus::Dropped,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            PitchStatus::Idea => "idea",
            PitchStatus::Exploring => "exploring",
            PitchStatus::Shaped => "shaped",
            PitchStatus::Bet => "bet",
            PitchStatus::Dropped => "dropped",
        }
    }
}

impl fmt::Display for PitchStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What shaping fills in: the appetite and the solution are required, the rest may be empty
/// when the pitch has nothing to say on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shape {
    /// How much the problem is worth, such as "two weeks".
    pub appetite: String,
    pub solution: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rabbit_holes: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub no_gos: String,
    /// The change to the Product the pitch proposes, in a few lines.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub delta: String,
}

impl Shape {
    fn check(&self) -> Result<(), NoteError> {
        note::check_line("appetite", &self.appetite)?;
        note::check_line("solution", &self.solution)?;
        for text in [&self.rabbit_holes, &self.no_gos, &self.delta] {
            note::check_body(text)?;
        }
        note::check_body(&self.solution)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pitch {
    pub id: PitchId,
    pub title: String,
    pub problem: String,
    pub status: PitchStatus,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub appetite: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub solution: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rabbit_holes: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub no_gos: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub delta: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub research: Vec<ResearchId>,
    /// The requests the pitch answers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tickets: Vec<TicketId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initiative: Option<InitiativeId>,
    /// The decision whose acceptance was the bet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bet: Option<DecisionId>,
    /// The delivery the bet created or extended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<DeliveryId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped: Option<String>,
}

impl Pitch {
    /// A new pitch is an `idea`: it is explored, then shaped, before anyone bets on it.
    pub fn new(
        id: PitchId,
        title: impl Into<String>,
        problem: impl Into<String>,
        research: Vec<ResearchId>,
        tickets: Vec<TicketId>,
        initiative: Option<InitiativeId>,
    ) -> Result<Self, NoteError> {
        let (title, problem) = (title.into(), problem.into());
        Self::check(&title, &problem)?;
        Ok(Self {
            id,
            title,
            problem,
            status: PitchStatus::Idea,
            appetite: String::new(),
            solution: String::new(),
            rabbit_holes: String::new(),
            no_gos: String::new(),
            delta: String::new(),
            research,
            tickets,
            initiative,
            bet: None,
            delivery: None,
            dropped: None,
        })
    }

    /// The rules on the title and the problem, for a caller that checks them before it
    /// allocates an identifier.
    pub fn check(title: &str, problem: &str) -> Result<(), NoteError> {
        crate::delivery::check_title_and_text(title, "problem", problem)
    }
}

/// An event on a pitch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PitchEvent {
    /// `idea → exploring`.
    Explored { pitch: PitchId },
    /// `exploring → shaped`, with what shaping settled.
    Shaped { pitch: PitchId, shape: Shape },
    /// `shaped → bet`: written when the bet decision is accepted, with the delivery it
    /// created or extended.
    Bet {
        pitch: PitchId,
        decision: DecisionId,
        delivery: DeliveryId,
    },
    /// `idea`, `exploring` or `shaped` → `dropped`, with a reason.
    Dropped { pitch: PitchId, reason: String },
}

impl PitchEvent {
    pub const fn pitch(&self) -> PitchId {
        match self {
            PitchEvent::Explored { pitch }
            | PitchEvent::Shaped { pitch, .. }
            | PitchEvent::Bet { pitch, .. }
            | PitchEvent::Dropped { pitch, .. } => *pitch,
        }
    }

    const fn status(&self) -> PitchStatus {
        match self {
            PitchEvent::Explored { .. } => PitchStatus::Exploring,
            PitchEvent::Shaped { .. } => PitchStatus::Shaped,
            PitchEvent::Bet { .. } => PitchStatus::Bet,
            PitchEvent::Dropped { .. } => PitchStatus::Dropped,
        }
    }
}

const fn allowed(from: PitchStatus, to: PitchStatus) -> bool {
    matches!(
        (from, to),
        (PitchStatus::Idea, PitchStatus::Exploring)
            | (PitchStatus::Exploring, PitchStatus::Shaped)
            | (PitchStatus::Shaped, PitchStatus::Bet)
            | (
                PitchStatus::Idea | PitchStatus::Exploring | PitchStatus::Shaped,
                PitchStatus::Dropped
            )
    )
}

impl Snapshot for Pitch {
    type Event = PitchEvent;

    fn apply(&self, event: &PitchEvent) -> Result<Self, Refusal> {
        let entity = EntityId::Pitch(self.id);
        if event.pitch() != self.id {
            return Err(Refusal::OtherEntity {
                expected: entity,
                got: EntityId::Pitch(event.pitch()),
            });
        }
        if !allowed(self.status, event.status()) {
            return Err(Refusal::MoveOutOfOrder {
                entity,
                status: self.status.as_str(),
                got: event.status().as_str(),
            });
        }
        let refused = |error| Refusal::NoteReason {
            note: entity,
            error,
        };
        let mut next = Self {
            status: event.status(),
            ..self.clone()
        };
        match event {
            PitchEvent::Explored { .. } => {}
            PitchEvent::Shaped { shape, .. } => {
                shape.check().map_err(refused)?;
                next.appetite = shape.appetite.clone();
                next.solution = shape.solution.clone();
                next.rabbit_holes = shape.rabbit_holes.clone();
                next.no_gos = shape.no_gos.clone();
                next.delta = shape.delta.clone();
            }
            PitchEvent::Bet {
                decision, delivery, ..
            } => {
                next.bet = Some(*decision);
                next.delivery = Some(*delivery);
            }
            PitchEvent::Dropped { reason, .. } => {
                note::check_line("reason", reason).map_err(refused)?;
                next.dropped = Some(reason.clone());
            }
        }
        Ok(next)
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        Self::check(&self.title, &self.problem).map_err(|error| SnapshotIssue::Note {
            note: EntityId::Pitch(self.id),
            error,
        })
    }
}

#[cfg(test)]
mod tests;
