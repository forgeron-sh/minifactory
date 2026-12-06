//! The job the flow calls for (DEC-0102, DEC-0110): one session to run, with what it
//! needs. The server creates it after each write on a mission and a runner claims it;
//! everything here is pure, so the same rule decides in the server and in its tests.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

mod pool;

pub use pool::{Account, Billing, Isolation, Pick, Pool, missing};

use super::{Step, next_step};
use crate::entity::ModelName;
use crate::event::time::{civil_from_days, days_from_civil};
use crate::settings::{AgentRole, Effort, Settings};
use crate::{MissionId, MissionSnapshot, Role, Ticket, TicketId, TicketStatus};

/// How long a claim holds a job without a heartbeat (DEC-0102).
pub const LEASE_SECONDS: u64 = 300;

/// How often a runner renews its lease (DEC-0102).
pub const HEARTBEAT_SECONDS: u64 = 60;

/// How many jobs of one mission and role may fail in a row before the mission is held: a
/// session that fails at once would otherwise be queued again for ever.
pub const MAX_JOB_FAILURES: u64 = 3;

/// The agent tool every job asks for until Settings names one per role (MIS-0244).
pub const DEFAULT_AGENT_TOOL: &str = "claude";

/// What a job is for: a session of the mission's flow, or the triage agent's session, which
/// belongs to the project (DEC-0114).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    #[default]
    Flow,
    Triage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum JobKindError {
    #[error("a flow job belongs to a mission")]
    FlowNeedsMission,
    #[error("a triage job belongs to the project and has no mission")]
    TriageHasMission,
}

impl JobKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            JobKind::Flow => "flow",
            JobKind::Triage => "triage",
        }
    }

    pub fn parse(word: &str) -> Option<Self> {
        [JobKind::Flow, JobKind::Triage]
            .into_iter()
            .find(|kind| kind.as_str() == word)
    }

    /// A job has a mission exactly when it is a flow job.
    pub const fn check(self, mission: Option<MissionId>) -> Result<(), JobKindError> {
        match (self, mission.is_some()) {
            (JobKind::Flow, true) | (JobKind::Triage, false) => Ok(()),
            (JobKind::Flow, false) => Err(JobKindError::FlowNeedsMission),
            (JobKind::Triage, true) => Err(JobKindError::TriageHasMission),
        }
    }
}

/// What a session needs from the runner that takes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Needs {
    pub role: Role,
    /// None: any model will do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
    pub agent_tool: String,
    /// Whether the session builds and tests code, so the runner needs a toolchain.
    pub builds: bool,
    /// The higher goes first; ties go to the oldest job.
    pub priority: u8,
    /// Models tried in order when no pool offers `model` (DEC-0111).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fallback: Vec<ModelName>,
    /// None: any isolation will do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub isolation: Option<Isolation>,
    /// None: any way of paying will do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing: Option<Billing>,
    /// Every tag must be offered by the pool.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// What a runner can do, as it says it when it claims.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Offer {
    pub agent_tools: Vec<String>,
    pub models: Vec<ModelName>,
    #[serde(default)]
    pub builds: bool,
    /// The pools of the runner's machine. An offer with none is matched on the three
    /// fields above, as before MIS-0244.
    #[serde(default)]
    pub pools: Vec<Pool>,
}

impl Offer {
    /// Whether a runner with this offer, read as an offer with no pools, can run a
    /// session with `needs`.
    pub fn meets(&self, needs: &Needs) -> bool {
        self.agent_tools.contains(&needs.agent_tool)
            && needs
                .model
                .as_ref()
                .is_none_or(|model| self.models.contains(model))
            && (self.builds || !needs.builds)
    }
}

/// The agent role of a session role, for the roles a job can have.
const fn agent_role(role: Role) -> Option<AgentRole> {
    match role {
        Role::Author => Some(AgentRole::Author),
        Role::Coder => Some(AgentRole::Coder),
        Role::Reviewer => Some(AgentRole::Reviewer),
        Role::Fixer => Some(AgentRole::Fixer),
        Role::Triage => Some(AgentRole::Triage),
        Role::Human(_) | Role::Policy => None,
    }
}

/// The work nearest to the merge goes first, so a mission already in flight is not
/// starved by one that has not begun.
const fn priority(role: Role) -> u8 {
    match role {
        Role::Fixer => 4,
        Role::Reviewer => 3,
        Role::Coder => 2,
        Role::Author | Role::Triage => 1,
        Role::Human(_) | Role::Policy => 0,
    }
}

/// The needs of a session in `role`, with the model and effort `settings` names for it.
fn needs_of(role: Role, settings: &Settings, mission_model: Option<ModelName>) -> Needs {
    let named = agent_role(role).map(|agent| settings.agent(agent));
    Needs {
        role,
        model: named
            .as_ref()
            .and_then(|setting| setting.model.clone())
            .or(mission_model),
        effort: named.as_ref().and_then(|setting| setting.effort),
        agent_tool: DEFAULT_AGENT_TOOL.to_owned(),
        builds: matches!(role, Role::Coder | Role::Fixer),
        priority: priority(role),
        fallback: named
            .as_ref()
            .map_or_else(Vec::new, |setting| setting.fallback.clone()),
        isolation: named.as_ref().and_then(|setting| setting.isolation),
        billing: named.as_ref().and_then(|setting| setting.billing),
        tags: named.map_or_else(Vec::new, |setting| setting.tags),
    }
}

/// The job the flow calls for on `snapshot`, with the model and effort `settings` names
/// for its role now: a later change of Settings does not move a job already made. A
/// mission's own model is the fallback when Settings names none for the role.
pub fn job_for(snapshot: &MissionSnapshot, settings: &Settings) -> Option<Needs> {
    let Step::Launch(role) = next_step(snapshot, None) else {
        return None;
    };
    Some(needs_of(role, settings, snapshot.mission.model.clone()))
}

/// The needs of the triage agent's job, which belongs to no mission and builds nothing.
pub fn triage_job(settings: &Settings) -> Needs {
    needs_of(Role::Triage, settings, None)
}

/// The tickets that wait for a triage job: in `triage`, with no standing recommendation,
/// and not offered to a job before, oldest first.
fn waiting<'a>(tickets: &'a [Ticket], offered: &BTreeSet<TicketId>) -> Vec<&'a Ticket> {
    let mut waiting: Vec<&Ticket> = tickets
        .iter()
        .filter(|ticket| {
            ticket.status == TicketStatus::Triage
                && ticket.recommendation.is_none()
                && !offered.contains(&ticket.id)
        })
        .collect();
    waiting.sort_by_key(|ticket| (ticket.base.written_at, ticket.id));
    waiting
}

/// The tickets a triage job treats: the oldest of those that wait, at most `size`.
pub fn triage_batch(
    tickets: &[Ticket],
    offered: &BTreeSet<TicketId>,
    size: usize,
) -> Vec<TicketId> {
    waiting(tickets, offered)
        .into_iter()
        .take(size)
        .map(|ticket| ticket.id)
        .collect()
}

/// Whether a triage job is called for at second `at`: a ticket waits and the oldest has
/// waited `settle` seconds. The wait is fixed from that ticket, not renewed by each new
/// one, so a steady trickle cannot postpone the job for ever.
pub fn triage_due(tickets: &[Ticket], offered: &BTreeSet<TicketId>, settle: u64, at: u64) -> bool {
    waiting(tickets, offered).first().is_some_and(|oldest| {
        oldest
            .base
            .written_at
            .as_unix_seconds()
            .saturating_add(settle)
            <= at
    })
}

/// The first second of the UTC month `at` falls in: the budget's period.
pub fn month_start(at: u64) -> u64 {
    let days = i64::try_from(at / 86_400).unwrap_or(0);
    let (year, month, _) = civil_from_days(days);
    u64::try_from(days_from_civil(year, month, 1)).unwrap_or(0) * 86_400
}

/// The budget in millionths of a US dollar, from the cents Settings holds.
pub const fn budget_micros(cents: u64) -> u64 {
    cents.saturating_mul(10_000)
}

#[cfg(test)]
mod tests;
