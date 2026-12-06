//! The bench of DEC-0075: a problem goes in, research, options and tries come out, a workshop
//! loops with the human, and it ends in a recommendation. This file holds the entity, its
//! stages and its states. The human's choice is the `Chose` event: it names the proposed
//! decision the CLI wrote, and only the human can record it.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::id::{BenchId, DecisionId, EntityId, ResearchId};
use crate::note::{self, NoteError};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;

/// What a bench decides about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BenchKind {
    Tech,
    Product,
    Process,
}

impl BenchKind {
    pub const ALL: [BenchKind; 3] = [BenchKind::Tech, BenchKind::Product, BenchKind::Process];

    pub const fn as_str(self) -> &'static str {
        match self {
            BenchKind::Tech => "tech",
            BenchKind::Product => "product",
            BenchKind::Process => "process",
        }
    }
}

impl fmt::Display for BenchKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The seven stages the `bench` agent runs, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Frame,
    Research,
    Options,
    Try,
    Workshop,
    Recommend,
    Decide,
}

impl Stage {
    pub const ALL: [Stage; 7] = [
        Stage::Frame,
        Stage::Research,
        Stage::Options,
        Stage::Try,
        Stage::Workshop,
        Stage::Recommend,
        Stage::Decide,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Stage::Frame => "frame",
            Stage::Research => "research",
            Stage::Options => "options",
            Stage::Try => "try",
            Stage::Workshop => "workshop",
            Stage::Recommend => "recommend",
            Stage::Decide => "decide",
        }
    }
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BenchState {
    Asked,
    Researching,
    Trying,
    Workshop,
    Recommended,
    Decided,
    Dropped,
}

impl BenchState {
    pub const ALL: [BenchState; 7] = [
        BenchState::Asked,
        BenchState::Researching,
        BenchState::Trying,
        BenchState::Workshop,
        BenchState::Recommended,
        BenchState::Decided,
        BenchState::Dropped,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            BenchState::Asked => "asked",
            BenchState::Researching => "researching",
            BenchState::Trying => "trying",
            BenchState::Workshop => "workshop",
            BenchState::Recommended => "recommended",
            BenchState::Decided => "decided",
            BenchState::Dropped => "dropped",
        }
    }

    /// The stage the agent runs next in this state, or none when the bench waits on the
    /// human or is over.
    pub const fn next_stage(self) -> Option<Stage> {
        match self {
            BenchState::Asked => Some(Stage::Frame),
            BenchState::Researching => Some(Stage::Research),
            BenchState::Trying => Some(Stage::Try),
            BenchState::Workshop
            | BenchState::Recommended
            | BenchState::Decided
            | BenchState::Dropped => None,
        }
    }

    /// Whether the bench is in the Inbox: it waits on the human in `workshop` and in
    /// `recommended` (DEC-0075).
    pub const fn waits_on_human(self) -> bool {
        match self {
            BenchState::Workshop | BenchState::Recommended => true,
            BenchState::Asked
            | BenchState::Researching
            | BenchState::Trying
            | BenchState::Decided
            | BenchState::Dropped => false,
        }
    }

    pub const fn is_over(self) -> bool {
        match self {
            BenchState::Decided | BenchState::Dropped => true,
            BenchState::Asked
            | BenchState::Researching
            | BenchState::Trying
            | BenchState::Workshop
            | BenchState::Recommended => false,
        }
    }
}

impl fmt::Display for BenchState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How much a criterion weighs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weight {
    Must,
    High,
    Low,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Criterion {
    pub name: String,
    pub weight: Weight,
}

/// A limit taken from a decision or the Architecture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Constraint {
    pub text: String,
    /// The decision or entry it comes from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<EntityId>,
}

/// One number a try produced, measured by the script the frame names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Measure {
    pub name: String,
    pub value: String,
}

/// What one option's session produced on the common task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Try {
    pub measures: Vec<Measure>,
    pub summary: String,
    pub at: Timestamp,
}

/// A candidate. One that breaks a constraint is dropped with its reason and stays listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BenchOption {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tried: Option<Try>,
}

impl BenchOption {
    pub const fn survives(&self) -> bool {
        self.dropped.is_none()
    }
}

/// Where the human answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    View,
    Feedback,
    Workshop,
}

/// A round of the workshop: who spoke, where, what was said and what it changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Round {
    pub by: Role,
    pub place: Place,
    pub said: String,
    /// A criterion, an option or a must, in a line. Blank when nothing changed.
    pub changed: String,
    pub at: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recommendation {
    pub option: String,
    pub confidence: Confidence,
    pub evidence: String,
    pub at: Timestamp,
}

/// What the human chose, and the proposed decision that records it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chosen {
    pub option: String,
    pub decision: DecisionId,
    pub at: Timestamp,
}

/// Why a bench, or a part of one, is refused.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BenchError {
    #[error(transparent)]
    Note(#[from] NoteError),
    #[error("the bench is {state}: it cannot take {got}")]
    OutOfOrder {
        state: BenchState,
        got: &'static str,
    },
    #[error("a bench names at least one criterion")]
    NoCriterion,
    #[error("the criterion {name:?} is named twice")]
    CriterionTwice { name: String },
    #[error("the candidate {name:?} is named twice")]
    CandidateTwice { name: String },
    #[error("every candidate is dropped: a bench goes on with at least one option")]
    NoOption,
    #[error("{name:?} is not an option of the bench")]
    UnknownOption { name: String },
    #[error("{name:?} is dropped: it cannot be tried or recommended")]
    DroppedOption { name: String },
    #[error("{name:?} is already tried")]
    AlreadyTried { name: String },
    #[error("{name:?} is not tried yet: the workshop needs every option tried")]
    Untried { name: String },
    #[error("a try records at least one measure")]
    NoMeasure,
    #[error("only the human speaks in the workshop and chooses, and this was {by}")]
    NotHuman { by: Role },
    #[error("a bench goes back to try after a round of the workshop, and none was recorded")]
    NoRound,
}

/// The bench.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bench {
    pub id: BenchId,
    pub title: String,
    pub kind: BenchKind,
    /// The human, the product role or the triage agent.
    pub asked_by: Role,
    /// What it is for: a pitch, a mission, a feature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serves: Option<EntityId>,
    pub problem: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<Constraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub criteria: Vec<Criterion>,
    /// The command every try is measured by, kept with the bench so a reader can judge
    /// the measures by what produced them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    pub asked: Timestamp,
    pub state: BenchState,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<BenchOption>,
    /// The research entries the stages wrote (DEC-0071).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub research: Vec<ResearchId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rounds: Vec<Round>,
    /// How many rounds there were when the workshop last opened: the human has answered
    /// this opening once there are more.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub presented_rounds: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Boxed: the recommendation is rare and the bench travels inside the protocol's
    /// creation record, whose size every other kind pays.
    pub recommendation: Option<Box<Recommendation>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<Chosen>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped: Option<String>,
}

fn is_zero(number: &usize) -> bool {
    *number == 0
}

fn check_framing(
    problem: &str,
    constraints: &[Constraint],
    criteria: &[Criterion],
    script: Option<&str>,
) -> Result<(), BenchError> {
    note::check_body(problem)?;
    if problem.trim().is_empty() {
        return Err(NoteError::BlankLine { field: "problem" }.into());
    }
    for constraint in constraints {
        note::check_line("constraint", &constraint.text)?;
    }
    let mut seen: Vec<&str> = Vec::new();
    for criterion in criteria {
        note::check_line("criterion", &criterion.name)?;
        if seen.contains(&criterion.name.as_str()) {
            return Err(BenchError::CriterionTwice {
                name: criterion.name.clone(),
            });
        }
        seen.push(&criterion.name);
    }
    if let Some(script) = script {
        note::check_line("script", script)?;
    }
    Ok(())
}

impl Bench {
    /// The rules on the text, for a caller that checks them before it allocates an
    /// identifier.
    pub fn check(title: &str, problem: &str) -> Result<(), BenchError> {
        note::check_line("title", title)?;
        note::check_body(problem)?;
        if problem.trim().is_empty() {
            return Err(NoteError::BlankLine { field: "problem" }.into());
        }
        Ok(())
    }

    /// The rules on the candidates a research stage returns, for a caller that checks them
    /// before it writes anything.
    pub fn check_candidates(candidates: &[Candidate]) -> Result<(), BenchError> {
        let mut seen: Vec<&str> = Vec::new();
        for candidate in candidates {
            note::check_line("candidate", &candidate.name)?;
            if let Some(reason) = &candidate.dropped {
                note::check_line("reason", reason)?;
            }
            if seen.contains(&candidate.name.as_str()) {
                return Err(BenchError::CandidateTwice {
                    name: candidate.name.clone(),
                });
            }
            seen.push(&candidate.name);
        }
        if !candidates
            .iter()
            .any(|candidate| candidate.dropped.is_none())
        {
            return Err(BenchError::NoOption);
        }
        Ok(())
    }

    /// A bench as it is asked: the problem, who asks and what for. The frame stage
    /// writes the constraints and the criteria.
    pub fn new(
        id: BenchId,
        title: impl Into<String>,
        kind: BenchKind,
        asked_by: Role,
        serves: Option<EntityId>,
        problem: impl Into<String>,
        asked: Timestamp,
    ) -> Result<Self, BenchError> {
        let (title, problem) = (title.into(), problem.into());
        Self::check(&title, &problem)?;
        Ok(Self {
            id,
            title,
            kind,
            asked_by,
            serves,
            problem,
            constraints: Vec::new(),
            criteria: Vec::new(),
            script: None,
            asked,
            state: BenchState::Asked,
            options: Vec::new(),
            research: Vec::new(),
            rounds: Vec::new(),
            presented_rounds: 0,
            recommendation: None,
            chosen: None,
            dropped: None,
        })
    }

    pub fn survivors(&self) -> impl Iterator<Item = &BenchOption> {
        self.options.iter().filter(|option| option.survives())
    }

    fn refuse(&self, error: BenchError) -> Refusal {
        Refusal::BenchRefused {
            bench: self.id,
            error,
        }
    }

    fn expect(&self, states: &[BenchState], got: &'static str) -> Result<(), Refusal> {
        if states.contains(&self.state) {
            Ok(())
        } else {
            Err(self.refuse(BenchError::OutOfOrder {
                state: self.state,
                got,
            }))
        }
    }

    fn survivor_index(&self, name: &str) -> Result<usize, BenchError> {
        let Some(at) = self.options.iter().position(|option| option.name == name) else {
            return Err(BenchError::UnknownOption {
                name: name.to_owned(),
            });
        };
        match self.options.get(at) {
            Some(option) if option.survives() => Ok(at),
            Some(_) => Err(BenchError::DroppedOption {
                name: name.to_owned(),
            }),
            None => Err(BenchError::UnknownOption {
                name: name.to_owned(),
            }),
        }
    }
}

/// An event on a bench.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BenchEvent {
    /// Stage 1: the constraints, the criteria and the script are written; research begins.
    Framed {
        bench: BenchId,
        constraints: Vec<Constraint>,
        criteria: Vec<Criterion>,
        script: Option<String>,
        at: Timestamp,
    },
    /// Stages 2 and 3: candidates gathered, the ones that break a constraint dropped with
    /// their reason, and the research entries written along the way.
    Researched {
        bench: BenchId,
        candidates: Vec<Candidate>,
        research: Vec<ResearchId>,
        at: Timestamp,
    },
    /// Stage 4: one option did the common task and was measured.
    Tried {
        bench: BenchId,
        option: String,
        measures: Vec<Measure>,
        summary: String,
        at: Timestamp,
    },
    /// Every option is tried: the workshop opens and the human is asked.
    Presented { bench: BenchId, at: Timestamp },
    /// Stage 5: the human spoke.
    Feedback { bench: BenchId, round: Round },
    /// The workshop sends the bench back to try again; the tries start over, the rounds
    /// stay.
    Retried { bench: BenchId, at: Timestamp },
    /// Stage 6.
    Recommended {
        bench: BenchId,
        option: String,
        confidence: Confidence,
        evidence: String,
        at: Timestamp,
    },
    /// The human chose: the proposed decision is written, the bench is decided.
    Chose {
        bench: BenchId,
        option: String,
        decision: DecisionId,
        by: Role,
        at: Timestamp,
    },
    /// The bench is given up, with a reason.
    Dropped {
        bench: BenchId,
        reason: String,
        at: Timestamp,
    },
}

impl BenchEvent {
    pub const fn bench(&self) -> BenchId {
        match self {
            BenchEvent::Framed { bench, .. }
            | BenchEvent::Researched { bench, .. }
            | BenchEvent::Tried { bench, .. }
            | BenchEvent::Presented { bench, .. }
            | BenchEvent::Feedback { bench, .. }
            | BenchEvent::Retried { bench, .. }
            | BenchEvent::Recommended { bench, .. }
            | BenchEvent::Chose { bench, .. }
            | BenchEvent::Dropped { bench, .. } => *bench,
        }
    }

    const fn name(&self) -> &'static str {
        match self {
            BenchEvent::Framed { .. } => "framed",
            BenchEvent::Researched { .. } => "researched",
            BenchEvent::Tried { .. } => "tried",
            BenchEvent::Presented { .. } => "presented",
            BenchEvent::Feedback { .. } => "feedback",
            BenchEvent::Retried { .. } => "retried",
            BenchEvent::Recommended { .. } => "recommended",
            BenchEvent::Chose { .. } => "chose",
            BenchEvent::Dropped { .. } => "dropped",
        }
    }
}

impl Snapshot for Bench {
    type Event = BenchEvent;

    fn apply(&self, event: &BenchEvent) -> Result<Self, Refusal> {
        if event.bench() != self.id {
            return Err(Refusal::OtherEntity {
                expected: EntityId::Bench(self.id),
                got: EntityId::Bench(event.bench()),
            });
        }
        let name = event.name();
        let mut next = self.clone();
        match event {
            BenchEvent::Framed {
                constraints,
                criteria,
                script,
                ..
            } => {
                self.expect(&[BenchState::Asked], name)?;
                if criteria.is_empty() {
                    return Err(self.refuse(BenchError::NoCriterion));
                }
                check_framing(&self.problem, constraints, criteria, script.as_deref())
                    .map_err(|error| self.refuse(error))?;
                next.constraints.clone_from(constraints);
                next.criteria.clone_from(criteria);
                next.script.clone_from(script);
                next.state = BenchState::Researching;
            }
            BenchEvent::Researched {
                candidates,
                research,
                ..
            } => {
                self.expect(&[BenchState::Researching], name)?;
                if !self.options.is_empty() {
                    return Err(self.refuse(BenchError::OutOfOrder {
                        state: self.state,
                        got: name,
                    }));
                }
                let mut options: Vec<BenchOption> = Vec::new();
                for candidate in candidates {
                    note::check_line("candidate", &candidate.name)
                        .map_err(|error| self.refuse(error.into()))?;
                    if let Some(reason) = &candidate.dropped {
                        note::check_line("reason", reason)
                            .map_err(|error| self.refuse(error.into()))?;
                    }
                    if options.iter().any(|seen| seen.name == candidate.name) {
                        return Err(self.refuse(BenchError::CandidateTwice {
                            name: candidate.name.clone(),
                        }));
                    }
                    options.push(BenchOption {
                        name: candidate.name.clone(),
                        dropped: candidate.dropped.clone(),
                        tried: None,
                    });
                }
                if !options.iter().any(BenchOption::survives) {
                    return Err(self.refuse(BenchError::NoOption));
                }
                next.options = options;
                next.research.extend(research.iter().copied());
            }
            BenchEvent::Tried {
                option,
                measures,
                summary,
                at,
                ..
            } => {
                self.expect(&[BenchState::Researching, BenchState::Trying], name)?;
                if measures.is_empty() {
                    return Err(self.refuse(BenchError::NoMeasure));
                }
                note::check_body(summary).map_err(|error| self.refuse(error.into()))?;
                for measure in measures {
                    note::check_line("measure", &measure.name)
                        .map_err(|error| self.refuse(error.into()))?;
                }
                let index = self
                    .survivor_index(option)
                    .map_err(|error| self.refuse(error))?;
                let Some(slot) = next.options.get_mut(index) else {
                    return Err(self.refuse(BenchError::UnknownOption {
                        name: option.clone(),
                    }));
                };
                if slot.tried.is_some() {
                    return Err(self.refuse(BenchError::AlreadyTried {
                        name: option.clone(),
                    }));
                }
                slot.tried = Some(Try {
                    measures: measures.clone(),
                    summary: summary.clone(),
                    at: *at,
                });
                next.state = BenchState::Trying;
            }
            BenchEvent::Presented { .. } => {
                self.expect(&[BenchState::Trying], name)?;
                if let Some(untried) = self.survivors().find(|option| option.tried.is_none()) {
                    return Err(self.refuse(BenchError::Untried {
                        name: untried.name.clone(),
                    }));
                }
                next.presented_rounds = self.rounds.len();
                next.state = BenchState::Workshop;
            }
            BenchEvent::Feedback { round, .. } => {
                self.expect(&[BenchState::Workshop], name)?;
                if !round.by.is_human() {
                    return Err(self.refuse(BenchError::NotHuman { by: round.by }));
                }
                note::check_body(&round.said).map_err(|error| self.refuse(error.into()))?;
                if round.said.trim().is_empty() {
                    return Err(self.refuse(NoteError::BlankLine { field: "said" }.into()));
                }
                note::check_body(&round.changed).map_err(|error| self.refuse(error.into()))?;
                next.rounds.push(round.clone());
            }
            BenchEvent::Retried { .. } => {
                self.expect(&[BenchState::Workshop], name)?;
                if self.rounds.is_empty() {
                    return Err(self.refuse(BenchError::NoRound));
                }
                for option in &mut next.options {
                    option.tried = None;
                }
                next.state = BenchState::Trying;
            }
            BenchEvent::Recommended {
                option,
                confidence,
                evidence,
                at,
                ..
            } => {
                self.expect(&[BenchState::Workshop], name)?;
                self.survivor_index(option)
                    .map_err(|error| self.refuse(error))?;
                note::check_body(evidence).map_err(|error| self.refuse(error.into()))?;
                if evidence.trim().is_empty() {
                    return Err(self.refuse(NoteError::BlankLine { field: "evidence" }.into()));
                }
                next.recommendation = Some(Box::new(Recommendation {
                    option: option.clone(),
                    confidence: *confidence,
                    evidence: evidence.clone(),
                    at: *at,
                }));
                next.state = BenchState::Recommended;
            }
            BenchEvent::Chose {
                option,
                decision,
                by,
                at,
                ..
            } => {
                self.expect(&[BenchState::Recommended], name)?;
                if !by.is_human() {
                    return Err(self.refuse(BenchError::NotHuman { by: *by }));
                }
                self.survivor_index(option)
                    .map_err(|error| self.refuse(error))?;
                next.chosen = Some(Chosen {
                    option: option.clone(),
                    decision: *decision,
                    at: *at,
                });
                next.state = BenchState::Decided;
            }
            BenchEvent::Dropped { reason, .. } => {
                if self.state.is_over() {
                    return Err(self.refuse(BenchError::OutOfOrder {
                        state: self.state,
                        got: name,
                    }));
                }
                note::check_line("reason", reason).map_err(|error| self.refuse(error.into()))?;
                next.dropped = Some(reason.clone());
                next.state = BenchState::Dropped;
            }
        }
        Ok(next)
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let issue = |error: BenchError| SnapshotIssue::Bench {
            bench: self.id,
            error,
        };
        Bench::check(&self.title, &self.problem).map_err(issue)?;
        let past_frame = !matches!(self.state, BenchState::Asked | BenchState::Dropped);
        if past_frame && self.criteria.is_empty() {
            return Err(issue(BenchError::NoCriterion));
        }
        if matches!(self.state, BenchState::Recommended | BenchState::Decided)
            && self.recommendation.is_none()
        {
            return Err(issue(BenchError::OutOfOrder {
                state: self.state,
                got: "no recommendation",
            }));
        }
        if self.state == BenchState::Decided && self.chosen.is_none() {
            return Err(issue(BenchError::OutOfOrder {
                state: self.state,
                got: "no choice",
            }));
        }
        if self.state == BenchState::Dropped && self.dropped.is_none() {
            return Err(issue(BenchError::OutOfOrder {
                state: self.state,
                got: "no reason",
            }));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
