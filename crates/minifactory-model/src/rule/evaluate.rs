//! Evaluating a rule set over the facts, and building the entity a proposal asks for.

use std::num::NonZeroU32;

use crate::alert::Alert;
use crate::entity::{Milestone, Mission};
use crate::id::{AlertId, EntityId, MilestoneId, MissionId, QuestionId};
use crate::note::NoteAuthor;
use crate::progress::Timestamp;
use crate::question::Question;

use super::{Action, Facts, ProposalError, RuleName, RuleSet};

/// What one rule proposes for one set of notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    pub rule: RuleName,
    pub action: Action,
    pub title: String,
    /// In `EntityId` order.
    pub notes: Vec<EntityId>,
    /// The file the notes are grouped on, when the rule groups.
    pub file: Option<String>,
    /// The sorted, distinct paths of the notes' code links.
    pub touches: Vec<String>,
    pub body: String,
}

/// The proposals the rules make over `facts`, rules in file order.
pub fn evaluate(_rules: &RuleSet, _facts: &Facts) -> Vec<Proposal> {
    Vec::new()
}

impl Proposal {
    pub fn mission(
        &self,
        id: MissionId,
        _milestones: Vec<MilestoneId>,
    ) -> Result<Mission, ProposalError> {
        let _ = id;
        Err(ProposalError::Todo)
    }

    pub fn milestone(
        &self,
        _id: MilestoneId,
        _mission: MissionId,
    ) -> Result<Milestone, ProposalError> {
        let _ = NonZeroU32::MIN;
        Err(ProposalError::Todo)
    }
}

impl Alert {
    pub fn raise_by_rule(
        _id: AlertId,
        _proposal: &Proposal,
        _author: NoteAuthor,
        _written_at: Timestamp,
    ) -> Result<Self, ProposalError> {
        Err(ProposalError::Todo)
    }
}

impl Question {
    pub fn ask_by_rule(
        _id: QuestionId,
        _proposal: &Proposal,
        _author: NoteAuthor,
        _asked_at: Timestamp,
    ) -> Result<Self, ProposalError> {
        Err(ProposalError::Todo)
    }
}
