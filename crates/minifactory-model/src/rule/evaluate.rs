//! Evaluating a rule set over the facts, and building the entity a proposal asks for.

use std::collections::{BTreeSet, HashSet};
use std::num::NonZeroU32;

use crate::entity::{Milestone, Mission};
use crate::flow::MissionState;
use crate::glob;
use crate::id::{EntityId, MilestoneId, MissionId};
use crate::note::NoteLink;

use super::{
    Action, Facts, Grouping, NoteFacts, ProposalError, Rule, RuleName, RuleSet, ScopeKind,
};

/// The file that holds the rules, as a proposal's body names it.
const RULES_FILE: &str = ".minifactory/rules.toml";

/// The title of the one milestone of a proposed mission.
const MILESTONE_TITLE: &str = "Fix the linked notes, tests first";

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

/// The proposals the rules make over `facts`: rules in file order, notes in `EntityId`
/// order. A rule acts once per set of notes: notes that an open proposal of the same rule
/// links are not counted again.
pub fn evaluate(rules: &RuleSet, facts: &Facts) -> Vec<Proposal> {
    let mut notes: Vec<&NoteFacts> = facts.notes.iter().collect();
    notes.sort_by_key(|note| note.id);
    rules
        .rules
        .iter()
        .flat_map(|rule| propose(rule, &notes, facts))
        .collect()
}

fn propose(rule: &Rule, notes: &[&NoteFacts], facts: &Facts) -> Vec<Proposal> {
    let counted: Vec<&NoteFacts> = notes
        .iter()
        .copied()
        .filter(|note| selected(rule, note, facts) && !taken(rule, note.id, facts))
        .collect();
    let threshold = usize::try_from(rule.at_least.get()).unwrap_or(usize::MAX);
    match rule.group {
        None => {
            if counted.len() >= threshold {
                vec![proposal(rule, &counted, None)]
            } else {
                Vec::new()
            }
        }
        Some(Grouping::File) => {
            let paths: BTreeSet<&str> = counted
                .iter()
                .flat_map(|note| note.code_paths.iter().map(String::as_str))
                .collect();
            let mut used: HashSet<EntityId> = HashSet::new();
            let mut proposals = Vec::new();
            for path in paths {
                let group: Vec<&NoteFacts> = counted
                    .iter()
                    .copied()
                    .filter(|note| {
                        !used.contains(&note.id) && note.code_paths.iter().any(|p| p == path)
                    })
                    .collect();
                // A group below the threshold uses none: its notes may still fill a later file.
                if group.len() >= threshold {
                    used.extend(group.iter().map(|note| note.id));
                    proposals.push(proposal(rule, &group, Some(path)));
                }
            }
            proposals
        }
    }
}

/// Whether every filter of the rule keeps the note.
fn selected(rule: &Rule, note: &NoteFacts, facts: &Facts) -> bool {
    fn holds<T: PartialEq>(wanted: &[T], value: Option<T>) -> bool {
        wanted.is_empty() || value.is_some_and(|value| wanted.contains(&value))
    }
    // An alert or a question a rule wrote is its output, not something to count: a rule
    // that selected it would answer its own answer (DEC-0053).
    note.rule.is_none()
        && rule.types.contains(&note.note_type)
        && rule.status.iter().any(|status| {
            status == note.status
                || (status == "open" && note.note_type.ticket_type().is_some() && note.open)
        })
        && (rule.scope.is_empty() || rule.scope.contains(&ScopeKind::of(note.scope)))
        && holds(&rule.priority, note.priority)
        && holds(&rule.severity, note.severity)
        && holds(&rule.effort, note.effort)
        && holds(&rule.evidence, note.evidence)
        && holds(&rule.actor, note.actor)
        && holds(&rule.level, note.level)
        && rule
            .blocking
            .is_none_or(|blocking| note.blocking == Some(blocking))
        && (rule.files.is_empty()
            || note.code_paths.iter().any(|path| {
                rule.files
                    .iter()
                    .any(|pattern| glob::matches(pattern, path))
            }))
        && rule.missions_since.is_none_or(|wanted| {
            let after = facts
                .missions
                .iter()
                .filter(|mission| mission.done_at.is_some_and(|done| done > note.written_at))
                .count();
            usize::try_from(wanted.get()).is_ok_and(|wanted| after >= wanted)
        })
}

/// Whether an open proposal of this rule already links the note: a mission in any state
/// but `done` and `abandoned`, or an alert or a question that is open.
fn taken(rule: &Rule, note: EntityId, facts: &Facts) -> bool {
    let by_mission = facts.missions.iter().any(|mission| {
        let open = match mission.state {
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Problem
            | MissionState::Held => true,
            MissionState::Done | MissionState::Abandoned => false,
        };
        open && mission.rule.as_ref() == Some(&rule.name) && mission.links.contains(&note)
    });
    by_mission
        || facts.notes.iter().any(|other| {
            other.open && other.rule.as_ref() == Some(&rule.name) && other.links.contains(&note)
        })
}

fn proposal(rule: &Rule, notes: &[&NoteFacts], file: Option<&str>) -> Proposal {
    let mut body = format!("Proposed by rule {} of {RULES_FILE}.", rule.name);
    if let Some(file) = file {
        body.push_str(&format!("\nFile: {file}"));
    }
    // An alert's and a question's links already list the notes, and their body is capped.
    if matches!(rule.action, Action::Propose { .. }) {
        for note in notes {
            body.push_str(&format!("\n- {} {}", note.id, note.title));
        }
    }
    let touches: BTreeSet<&String> = notes.iter().flat_map(|note| &note.code_paths).collect();
    Proposal {
        rule: rule.name.clone(),
        action: rule.action.clone(),
        title: rule.action.title().to_owned(),
        notes: notes.iter().map(|note| note.id).collect(),
        file: file.map(str::to_owned),
        touches: touches.into_iter().cloned().collect(),
        body,
    }
}

impl Proposal {
    /// The refusal of building the entity of an action this proposal is not.
    pub(crate) fn wrong_action(&self, expected: &'static str) -> ProposalError {
        ProposalError::WrongAction {
            rule: self.rule.clone(),
            expected,
            found: self.action.as_str(),
        }
    }

    /// One entity link per note, for the alert or the question that carries them.
    pub(crate) fn links(&self) -> Vec<NoteLink> {
        self.notes.iter().copied().map(NoteLink::Entity).collect()
    }

    /// The draft mission of a `propose` rule. The caller allocates the identifiers.
    pub fn mission(
        &self,
        id: MissionId,
        milestones: Vec<MilestoneId>,
    ) -> Result<Mission, ProposalError> {
        // Any other action is refused, so a new one needs no answer here.
        let Action::Propose {
            title,
            difficulty,
            model,
        } = &self.action
        else {
            return Err(self.wrong_action("propose"));
        };
        let mut mission = Mission::new(id, title.clone()).with_body(self.body.clone());
        mission.touches = self.touches.clone();
        mission.difficulty = Some(*difficulty);
        mission.model = Some(model.clone());
        mission.rule = Some(self.rule.clone());
        mission.links = self.notes.clone();
        mission.milestones = milestones;
        Ok(mission)
    }

    /// The one milestone of the mission `mission` builds.
    pub fn milestone(
        &self,
        id: MilestoneId,
        mission: MissionId,
    ) -> Result<Milestone, ProposalError> {
        if !matches!(self.action, Action::Propose { .. }) {
            return Err(self.wrong_action("propose"));
        }
        Ok(
            Milestone::new(id, mission, NonZeroU32::MIN, MILESTONE_TITLE)
                .with_body(self.body.clone()),
        )
    }
}
