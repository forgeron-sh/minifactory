//! The job the flow calls for (DEC-0102, DEC-0110): one session to run, with what it
//! needs. The server creates it after each write on a mission and a runner claims it;
//! everything here is pure, so the same rule decides in the server and in its tests.

use serde::{Deserialize, Serialize};

mod pool;

pub use pool::{Account, Billing, Isolation, Pick, Pool, missing};

use super::{Step, next_step};
use crate::entity::ModelName;
use crate::event::time::{civil_from_days, days_from_civil};
use crate::settings::{AgentRole, Effort, Settings};
use crate::{MissionSnapshot, Role};

/// How long a claim holds a job without a heartbeat (DEC-0102).
pub const LEASE_SECONDS: u64 = 300;

/// How often a runner renews its lease (DEC-0102).
pub const HEARTBEAT_SECONDS: u64 = 60;

/// How many jobs of one mission and role may fail in a row before the mission is held: a
/// session that fails at once would otherwise be queued again for ever.
pub const MAX_JOB_FAILURES: u64 = 3;

/// The agent tool every job asks for until Settings names one per role (MIS-0244).
pub const DEFAULT_AGENT_TOOL: &str = "claude";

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

/// The job the flow calls for on `snapshot`, with the model and effort `settings` names
/// for its role now: a later change of Settings does not move a job already made. A
/// mission's own model is the fallback when Settings names none for the role.
pub fn job_for(snapshot: &MissionSnapshot, settings: &Settings) -> Option<Needs> {
    let Step::Launch(role) = next_step(snapshot, None) else {
        return None;
    };
    let named = agent_role(role).map(|agent| settings.agent(agent));
    Some(Needs {
        role,
        model: named
            .as_ref()
            .and_then(|setting| setting.model.clone())
            .or_else(|| snapshot.mission.model.clone()),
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
