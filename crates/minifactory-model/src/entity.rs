//! Missions, milestones, fix items and decisions. Each has its own global identifier;
//! the links between them are fields, not names (DEC-0009).

use std::fmt;
use std::num::NonZeroU32;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::architecture::ArchitectureDraft;
use crate::decision::Template;
use crate::id::{
    DecisionId, DeliveryId, DriveId, EntityId, FixId, InitiativeId, MilestoneId, MissionId,
    PitchId, TicketId,
};
use crate::product::ProductDraft;
use crate::progress::{Refusal, Snapshot, SnapshotIssue, one_line};
use crate::rule::RuleName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionStatus {
    Proposed,
    /// Refused at acceptance because the entries it changes moved on: to be rewritten.
    Draft,
    Accepted,
    Rejected,
    Superseded,
}

impl DecisionStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            DecisionStatus::Proposed => "proposed",
            DecisionStatus::Draft => "draft",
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
            DecisionStatus::Draft,
            DecisionStatus::Accepted,
            DecisionStatus::Rejected,
            DecisionStatus::Superseded,
        ]
        .into_iter()
        .find(|status| status.as_str() == input)
        .ok_or_else(|| DecisionStatusError(input.to_owned()))
    }
}

/// The record whose `draft → planned` a plan decision authorizes: accepting the decision
/// is what moves it (DEC-0068).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Authorizes {
    Delivery(DeliveryId),
    Initiative(InitiativeId),
    /// The bet on a pitch: accepting the decision creates a delivery for it, or adds it to
    /// the active delivery `into` (DEC-0072).
    Bet {
        pitch: PitchId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        into: Option<DeliveryId>,
    },
}

impl Authorizes {
    pub const fn entity(self) -> EntityId {
        match self {
            Authorizes::Delivery(id) => EntityId::Delivery(id),
            Authorizes::Initiative(id) => EntityId::Initiative(id),
            Authorizes::Bet { pitch, .. } => EntityId::Pitch(pitch),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    pub id: DecisionId,
    pub title: String,
    pub status: DecisionStatus,
    /// The reasoning, in markdown, written once when the decision is proposed.
    pub body: String,
    /// Set on a plan decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorizes: Option<Authorizes>,
    /// What is decided, what it gains and risks, how big it is (DEC-0068).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<Template>,
    /// The drafts of the Product it applies when accepted, each on the version of the
    /// entry it was written on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delta: Vec<ProductDraft>,
    /// The drafts of the Architecture it applies when accepted (DEC-0070).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub architecture_delta: Vec<ArchitectureDraft>,
    /// Why the decision went back to draft, when it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub returned: Option<String>,
}

impl Decision {
    /// A new decision is `proposed`: only a human accepts it.
    pub fn new(id: DecisionId, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            status: DecisionStatus::Proposed,
            body: String::new(),
            authorizes: None,
            template: None,
            delta: Vec::new(),
            architecture_delta: Vec::new(),
            returned: None,
        }
    }

    /// The decision as the plan of `record`.
    #[must_use]
    pub fn authorizing(self, record: Authorizes) -> Self {
        Self {
            authorizes: Some(record),
            ..self
        }
    }

    /// The decision with its template.
    #[must_use]
    pub fn with_template(self, template: Template) -> Self {
        Self {
            template: Some(template),
            ..self
        }
    }

    /// The decision with the delta it applies when accepted.
    #[must_use]
    pub fn with_delta(self, delta: Vec<ProductDraft>) -> Self {
        Self { delta, ..self }
    }

    /// The decision with the delta it applies to the Architecture when accepted.
    #[must_use]
    pub fn with_architecture_delta(self, architecture_delta: Vec<ArchitectureDraft>) -> Self {
        Self {
            architecture_delta,
            ..self
        }
    }

    /// Whether the decision carries a delta on the Product or on the Architecture.
    pub const fn has_delta(&self) -> bool {
        !self.delta.is_empty() || !self.architecture_delta.is_empty()
    }

    /// The decision with its reasoning.
    #[must_use]
    pub fn with_body(self, body: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            ..self
        }
    }

    /// The event that supersedes this decision by `by`, or why it is refused.
    /// A decision supersedes another only once it is accepted itself, so work never
    /// moves from a settled decision to one still open.
    pub fn superseded_by(&self, by: &Decision) -> Result<DecisionEvent, Refusal> {
        if by.id == self.id {
            return Err(Refusal::SupersededByItself { decision: self.id });
        }
        if !by.is_settled() {
            return Err(Refusal::SupersederNotAccepted {
                by: by.id,
                status: by.status,
            });
        }
        let event = DecisionEvent::Superseded {
            decision: self.id,
            by: by.id,
        };
        self.apply(&event)?;
        Ok(event)
    }

    /// Work may build on a decision only once it is accepted.
    pub const fn is_settled(&self) -> bool {
        match self.status {
            DecisionStatus::Accepted => true,
            DecisionStatus::Proposed
            | DecisionStatus::Draft
            | DecisionStatus::Rejected
            | DecisionStatus::Superseded => false,
        }
    }
}

/// An event on a decision's own ref. Only a human sends one; the CLI checks who.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionEvent {
    Accepted {
        decision: DecisionId,
    },
    Rejected {
        decision: DecisionId,
    },
    /// Records the accepted decision that replaces this one.
    Superseded {
        decision: DecisionId,
        by: DecisionId,
    },
    /// Acceptance was refused because an entry of the delta changed since it was written:
    /// the decision goes back to draft, to be rewritten on the current entry (DEC-0068).
    Returned {
        decision: DecisionId,
        reason: String,
    },
    /// A draft decision, rewritten: its delta is replaced and it is proposed again.
    Redrafted {
        decision: DecisionId,
        delta: Vec<ProductDraft>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        architecture_delta: Vec<ArchitectureDraft>,
    },
}

impl DecisionEvent {
    pub const fn decision(&self) -> DecisionId {
        match self {
            DecisionEvent::Accepted { decision }
            | DecisionEvent::Rejected { decision }
            | DecisionEvent::Superseded { decision, .. }
            | DecisionEvent::Returned { decision, .. }
            | DecisionEvent::Redrafted { decision, .. } => *decision,
        }
    }

    /// The status the event gives the decision.
    pub const fn status(&self) -> DecisionStatus {
        match self {
            DecisionEvent::Accepted { .. } => DecisionStatus::Accepted,
            DecisionEvent::Rejected { .. } => DecisionStatus::Rejected,
            DecisionEvent::Superseded { .. } => DecisionStatus::Superseded,
            DecisionEvent::Returned { .. } => DecisionStatus::Draft,
            DecisionEvent::Redrafted { .. } => DecisionStatus::Proposed,
        }
    }
}

/// A decision is its own snapshot: its status is the only thing its events change.
impl Snapshot for Decision {
    type Event = DecisionEvent;

    fn apply(&self, event: &DecisionEvent) -> Result<Self, Refusal> {
        if event.decision() != self.id {
            return Err(Refusal::OtherDecision {
                expected: self.id,
                got: event.decision(),
            });
        }
        // Checked by the fold too, so a replay refuses an event written by hand.
        if let DecisionEvent::Superseded { by, .. } = event
            && *by == self.id
        {
            return Err(Refusal::SupersededByItself { decision: self.id });
        }
        let allowed = match (self.status, event) {
            (
                DecisionStatus::Proposed,
                DecisionEvent::Accepted { .. }
                | DecisionEvent::Rejected { .. }
                | DecisionEvent::Returned { .. },
            )
            | (
                DecisionStatus::Draft,
                DecisionEvent::Rejected { .. } | DecisionEvent::Redrafted { .. },
            )
            | (DecisionStatus::Accepted, DecisionEvent::Superseded { .. }) => true,
            (
                DecisionStatus::Proposed,
                DecisionEvent::Superseded { .. } | DecisionEvent::Redrafted { .. },
            )
            | (
                DecisionStatus::Draft,
                DecisionEvent::Accepted { .. }
                | DecisionEvent::Superseded { .. }
                | DecisionEvent::Returned { .. },
            )
            | (
                DecisionStatus::Accepted,
                DecisionEvent::Accepted { .. }
                | DecisionEvent::Rejected { .. }
                | DecisionEvent::Returned { .. }
                | DecisionEvent::Redrafted { .. },
            )
            | (
                DecisionStatus::Rejected | DecisionStatus::Superseded,
                DecisionEvent::Accepted { .. }
                | DecisionEvent::Rejected { .. }
                | DecisionEvent::Superseded { .. }
                | DecisionEvent::Returned { .. }
                | DecisionEvent::Redrafted { .. },
            ) => false,
        };
        if !allowed {
            return Err(Refusal::DecisionOutOfOrder {
                decision: self.id,
                status: self.status,
                got: event.status(),
            });
        }
        let mut next = Self {
            status: event.status(),
            ..self.clone()
        };
        match event {
            DecisionEvent::Returned { reason, .. } => next.returned = Some(reason.clone()),
            DecisionEvent::Redrafted {
                delta,
                architecture_delta,
                ..
            } => {
                next.delta = delta.clone();
                next.architecture_delta = architecture_delta.clone();
                next.returned = None;
            }
            DecisionEvent::Accepted { .. }
            | DecisionEvent::Rejected { .. }
            | DecisionEvent::Superseded { .. } => {}
        }
        Ok(next)
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let entity = EntityId::Decision(self.id);
        one_line(entity, "title", &self.title)?;
        let Some(template) = &self.template else {
            return if !self.has_delta() {
                Ok(())
            } else {
                Err(SnapshotIssue::DeltaWithoutTemplate { decision: self.id })
            };
        };
        if let Some(field) = template.missing() {
            return Err(SnapshotIssue::TemplateMissing {
                decision: self.id,
                field,
            });
        }
        one_line(entity, "decided", &template.decided)?;
        one_line(entity, "gain", &template.gain)?;
        one_line(entity, "risk", &template.risk)?;
        one_line(entity, "size_means", &template.size_means)?;
        one_line(entity, "review_if", &template.review_if)?;
        one_line(entity, "from", &template.from)
    }
}

/// A mission's difficulty (DEC-0029), written as its word in a snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Difficulty {
    Low,
    Medium,
    High,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Low, Difficulty::Medium, Difficulty::High];

    pub const fn as_str(self) -> &'static str {
        match self {
            Difficulty::Low => "low",
            Difficulty::Medium => "medium",
            Difficulty::High => "high",
        }
    }
}

impl fmt::Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown difficulty {0:?}")]
pub struct DifficultyError(String);

impl TryFrom<String> for Difficulty {
    type Error = DifficultyError;

    fn try_from(text: String) -> Result<Self, DifficultyError> {
        text.parse()
    }
}

impl From<Difficulty> for String {
    fn from(difficulty: Difficulty) -> Self {
        difficulty.as_str().to_owned()
    }
}

impl FromStr for Difficulty {
    type Err = DifficultyError;

    fn from_str(input: &str) -> Result<Self, DifficultyError> {
        Difficulty::ALL
            .into_iter()
            .find(|difficulty| difficulty.as_str() == input)
            .ok_or_else(|| DifficultyError(input.to_owned()))
    }
}

/// A model name (DEC-0029). It goes into a command line and a prompt, so it is checked
/// once, here, and never holds what would read as an option, a space or a brace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ModelName(String);

impl ModelName {
    pub const MAX_LEN: usize = 64;

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ModelName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid model name {0:?}")]
pub struct ModelNameError(String);

impl TryFrom<String> for ModelName {
    type Error = ModelNameError;

    fn try_from(text: String) -> Result<Self, ModelNameError> {
        let allowed =
            |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ':' | '/');
        let starts_well = text
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric());
        if text.len() > ModelName::MAX_LEN || !starts_well || !text.chars().all(allowed) {
            return Err(ModelNameError(text));
        }
        Ok(ModelName(text))
    }
}

impl From<ModelName> for String {
    fn from(name: ModelName) -> Self {
        name.0
    }
}

impl FromStr for ModelName {
    type Err = ModelNameError;

    fn from_str(input: &str) -> Result<Self, ModelNameError> {
        input.to_owned().try_into()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mission {
    pub id: MissionId,
    pub title: String,
    /// Decisions the mission treats as closed.
    pub decided: Vec<DecisionId>,
    /// Drives the mission declares besides its own automatic one.
    pub drives: Vec<DriveId>,
    /// Its own drive (DEC-0004). A mission created before missions had one has none, and
    /// its snapshot does not write the field, so it reads back the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive: Option<DriveId>,
    /// The path globs it may change (DEC-0015), written once at creation. A mission
    /// created before missions had them has none, and its snapshot does not write the
    /// field, so it reads back the same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub touches: Vec<String>,
    /// The repository paths its `mission.md` lists under context (DEC-0115), written once
    /// at creation. The workspace holds each file as it is on the mission's base. A
    /// mission created before them has none, and its snapshot does not write the field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context: Vec<String>,
    /// Its difficulty and model (DEC-0029), written once at creation. A mission created
    /// before them has none, and its snapshot does not write them, so it reads back the
    /// same. A snapshot written while missions had a lane still reads: serde skips the
    /// key, and the next write leaves it out (DEC-0085).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub difficulty: Option<Difficulty>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelName>,
    /// The delivery it belongs to (DEC-0048), written once at creation. A mission
    /// created before deliveries has none, and its snapshot does not write the field,
    /// so it reads back the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<DeliveryId>,
    /// The rule of DEC-0050 that proposed it, written once at creation. A mission written
    /// by a person has none, and its snapshot does not write the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<RuleName>,
    /// The notes a rule proposed it for. Empty for a mission a person wrote, and not
    /// written then, so a mission stored before rules reads back the same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<EntityId>,
    /// Whether a human approves the change before it merges (DEC-0064): a valid review
    /// then moves the mission to `human` instead of merging it. Written once at creation;
    /// a mission created before it has none, and its snapshot does not write the field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub human_gate: bool,
    /// The tickets it closes (DEC-0065), written once at creation: each follows the
    /// mission's state. A mission stored before them has none and does not write the field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closes: Vec<TicketId>,
    /// Its milestones, in the order they are worked on.
    pub milestones: Vec<MilestoneId>,
    /// The objective and the checklist, in markdown, written once at creation.
    pub body: String,
}

impl Mission {
    pub fn new(id: MissionId, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            decided: Vec::new(),
            drives: Vec::new(),
            drive: None,
            touches: Vec::new(),
            context: Vec::new(),
            difficulty: None,
            model: None,
            delivery: None,
            rule: None,
            links: Vec::new(),
            human_gate: false,
            closes: Vec::new(),
            milestones: Vec::new(),
            body: String::new(),
        }
    }

    /// The mission with its objective and checklist.
    #[must_use]
    pub fn with_body(self, body: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            ..self
        }
    }

    /// The decisions this mission treats as closed that are not accepted, in the order
    /// of its list; empty when it may be validated. `decisions` holds those found.
    pub fn unsettled(&self, decisions: &[Decision]) -> Vec<Unsettled> {
        self.decided
            .iter()
            .filter_map(
                |id| match decisions.iter().find(|decision| decision.id == *id) {
                    None => Some(Unsettled::Missing { decision: *id }),
                    Some(decision) if decision.is_settled() => None,
                    Some(decision) => Some(Unsettled::NotAccepted {
                        decision: decision.id,
                        status: decision.status,
                    }),
                },
            )
            .collect()
    }

    /// What is wrong with the plan formed by this mission's list and its milestones,
    /// in a stable order; empty when the plan is sound. Each milestone must be given
    /// once, positions must be exactly `1..=n`, and the list must name each of the
    /// mission's milestones once, in the order of their positions. The order is checked
    /// only once everything else holds, since a gap or a missing milestone would make
    /// every later entry look misplaced.
    pub fn plan_issues(&self, milestones: &[Milestone]) -> Vec<PlanIssue> {
        let mut issues = Vec::new();
        let mut own: Vec<&Milestone> = Vec::new();
        for milestone in milestones {
            if milestone.mission == self.id {
                own.push(milestone);
            } else {
                issues.push(PlanIssue::OtherMission {
                    milestone: milestone.id,
                    mission: milestone.mission,
                });
            }
        }
        own.sort_by_key(|m| m.position);

        for path in &self.context {
            if !is_repository_path(path) {
                issues.push(PlanIssue::ContextPath { path: path.clone() });
            }
        }

        // Two records of one milestone would make two snapshots of one entity, and the
        // flow would only ever advance the first.
        for (index, milestone) in own.iter().enumerate() {
            let earlier = own.iter().take(index);
            let mut seen = earlier.filter(|m| m.id == milestone.id);
            if seen.next().is_some() && seen.next().is_none() {
                issues.push(PlanIssue::DuplicateMilestone {
                    milestone: milestone.id,
                });
            }
        }

        for pair in own.windows(2) {
            if let [first, second] = pair
                && first.position == second.position
            {
                issues.push(PlanIssue::DuplicatePosition {
                    position: first.position,
                    first: first.id,
                    second: second.id,
                });
            }
        }
        // Bounded by the number of milestones, whatever positions they claim.
        for position in (1..=own.len()).filter_map(|n| NonZeroU32::new(u32::try_from(n).ok()?)) {
            if !own.iter().any(|m| m.position == position) {
                issues.push(PlanIssue::Gap { missing: position });
            }
        }

        for (index, id) in self.milestones.iter().enumerate() {
            if self
                .milestones
                .iter()
                .take(index)
                .any(|earlier| earlier == id)
            {
                issues.push(PlanIssue::ListedTwice { milestone: *id });
            }
        }
        for (index, id) in self.milestones.iter().enumerate() {
            let first_time = !self
                .milestones
                .iter()
                .take(index)
                .any(|earlier| earlier == id);
            if first_time && !own.iter().any(|m| m.id == *id) {
                issues.push(PlanIssue::Missing { milestone: *id });
            }
        }
        for milestone in &own {
            if !self.milestones.contains(&milestone.id) {
                issues.push(PlanIssue::NotListed {
                    milestone: milestone.id,
                });
            }
        }

        if issues.is_empty() {
            for (listed, expected) in self.milestones.iter().zip(&own) {
                if *listed != expected.id {
                    issues.push(PlanIssue::ListOrder {
                        position: expected.position,
                        listed: *listed,
                        expected: expected.id,
                    });
                }
            }
        }
        issues
    }
}

/// A decision a mission treats as closed that does not let it be validated.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Unsettled {
    #[error("{decision} is {status}, not accepted")]
    NotAccepted {
        decision: DecisionId,
        status: DecisionStatus,
    },
    #[error("{decision} does not exist")]
    Missing { decision: DecisionId },
}

/// Whether `path` names a file inside the repository: relative, with `/` between plain
/// segments, so it cannot reach a file the workspace does not own.
fn is_repository_path(path: &str) -> bool {
    !path.is_empty()
        && path.split('/').all(|segment| {
            !segment.is_empty()
                && segment != "."
                && segment != ".."
                && !segment.contains(['\\', ':'])
        })
}

/// One thing wrong with a mission's plan.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PlanIssue {
    #[error("{milestone} belongs to {mission}")]
    OtherMission {
        milestone: MilestoneId,
        mission: MissionId,
    },
    #[error("{milestone} is given twice")]
    DuplicateMilestone { milestone: MilestoneId },
    #[error("{first} and {second} both claim position {position}")]
    DuplicatePosition {
        position: NonZeroU32,
        first: MilestoneId,
        second: MilestoneId,
    },
    #[error("no milestone at position {missing}")]
    Gap { missing: NonZeroU32 },
    #[error("{milestone} is listed twice")]
    ListedTwice { milestone: MilestoneId },
    #[error("{milestone} is listed but not given")]
    Missing { milestone: MilestoneId },
    #[error("{milestone} is not listed by its mission")]
    NotListed { milestone: MilestoneId },
    #[error("the context path {path:?} is not a path inside the repository")]
    ContextPath { path: String },
    #[error("the list has {listed} at position {position}, expected {expected}")]
    ListOrder {
        position: NonZeroU32,
        listed: MilestoneId,
        expected: MilestoneId,
    },
}

/// A step of a mission. Its mission and its place in it are fields, so a dashboard
/// shows "MIS-0001, milestone 2" without parsing a name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Milestone {
    pub id: MilestoneId,
    pub mission: MissionId,
    /// 1 for the first milestone of the mission.
    pub position: NonZeroU32,
    pub title: String,
    /// The objective and the checklist, in markdown, written once at creation.
    pub body: String,
}

impl Milestone {
    pub fn new(
        id: MilestoneId,
        mission: MissionId,
        position: NonZeroU32,
        title: impl Into<String>,
    ) -> Self {
        Self {
            id,
            mission,
            position,
            title: title.into(),
            body: String::new(),
        }
    }

    /// The milestone with its objective and checklist.
    #[must_use]
    pub fn with_body(self, body: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            ..self
        }
    }
}

/// A finding of a reviewer's refusal, handled by the fixer in a numbered round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixItem {
    pub id: FixId,
    pub mission: MissionId,
    /// 1 for the first round of fix; 0 for the item of a merge round.
    pub round: u8,
    /// 1 or 2 for the item of a merge round (DEC-0042), 0 for a finding. Items stored
    /// before merge rounds read back with 0.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub merge_round: u8,
    pub title: String,
    /// The finding, in markdown, written once at creation.
    pub body: String,
}

const fn is_zero(value: &u8) -> bool {
    *value == 0
}

impl FixItem {
    pub fn new(id: FixId, mission: MissionId, round: u8, title: impl Into<String>) -> Self {
        Self {
            id,
            mission,
            round,
            merge_round: 0,
            title: title.into(),
            body: String::new(),
        }
    }

    /// The item of merge round `merge_round`, in no fix round.
    pub fn merge(id: FixId, mission: MissionId, merge_round: u8, title: impl Into<String>) -> Self {
        Self {
            merge_round,
            ..Self::new(id, mission, 0, title)
        }
    }

    /// The fix item with its finding.
    #[must_use]
    pub fn with_body(self, body: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            ..self
        }
    }
}

#[cfg(test)]
mod tests;
