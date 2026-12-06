//! The factory's Settings (DEC-0074): one record shared by everyone on the project,
//! changed by the human only, whose changes are events. The defaults are what the flow
//! does without a record.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::entity::ModelName;
use crate::gate::{Gate, Policy};
use crate::progress::{MAX_FIX_ROUNDS, Timestamp};
use crate::research::{Periods, ResearchKind};
use crate::role::Role;
use crate::schedule::{Billing, Isolation};

/// The roles whose model and effort Settings holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum AgentRole {
    Author,
    Coder,
    Reviewer,
    Fixer,
    Product,
    Bench,
    Triage,
    Inspection,
}

impl AgentRole {
    pub const ALL: [AgentRole; 8] = [
        AgentRole::Author,
        AgentRole::Coder,
        AgentRole::Reviewer,
        AgentRole::Fixer,
        AgentRole::Product,
        AgentRole::Bench,
        AgentRole::Triage,
        AgentRole::Inspection,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            AgentRole::Author => "author",
            AgentRole::Coder => "coder",
            AgentRole::Reviewer => "reviewer",
            AgentRole::Fixer => "fixer",
            AgentRole::Product => "product",
            AgentRole::Bench => "bench",
            AgentRole::Triage => "triage",
            AgentRole::Inspection => "inspection",
        }
    }
}

impl fmt::Display for AgentRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown agent role {0:?}")]
pub struct AgentRoleError(String);

impl FromStr for AgentRole {
    type Err = AgentRoleError;

    fn from_str(input: &str) -> Result<Self, AgentRoleError> {
        AgentRole::ALL
            .into_iter()
            .find(|role| role.as_str() == input)
            .ok_or_else(|| AgentRoleError(input.to_owned()))
    }
}

impl TryFrom<String> for AgentRole {
    type Error = AgentRoleError;

    fn try_from(text: String) -> Result<Self, AgentRoleError> {
        text.parse()
    }
}

impl From<AgentRole> for String {
    fn from(role: AgentRole) -> Self {
        role.as_str().to_owned()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effort {
    Low,
    Medium,
    High,
    Max,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MergeMethod {
    /// Merge commits, which the repository uses.
    #[default]
    Merge,
    Squash,
    Rebase,
}

/// Whether the server hands jobs to runners as they are made (DEC-0110).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dispatch {
    /// A runner that is free takes the next job it can run, with no command.
    #[default]
    Auto,
    /// Jobs wait `held` until `minifactory run` releases them.
    Manual,
}

impl Dispatch {
    pub const ALL: [Dispatch; 2] = [Dispatch::Auto, Dispatch::Manual];

    pub const fn as_str(self) -> &'static str {
        match self {
            Dispatch::Auto => "auto",
            Dispatch::Manual => "manual",
        }
    }
}

/// What one role runs with. Absent means the machine's own choice (`agent.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AgentSetting {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
    /// Pins the role to subscription or metered accounts; absent means either (DEC-0111).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing: Option<Billing>,
    /// Models tried in order when no pool offers the role's model.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fallback: Vec<ModelName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub isolation: Option<Isolation>,
    /// Words every pool running the role must offer; the factory does not read them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// The flow's numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flow {
    /// Fix rounds before the human (DEC-0021), from 0 to `MAX_FIX_ROUNDS`.
    pub fix_rounds: u8,
    pub merge_method: MergeMethod,
    /// The workflow whose runs gate a merge (DEC-0064); none until the project names one.
    pub gating_workflow: Option<String>,
    pub pull_request_label: String,
    pub sessions_at_once: u16,
    #[serde(default)]
    pub dispatch: Dispatch,
    /// Whether the triage job goes to a runner as it is made, or waits `held` for
    /// `minifactory run --triage` (DEC-0114). Its own key: the flow's `dispatch` is not it.
    #[serde(default)]
    pub triage: Dispatch,
    /// Seconds the oldest waiting ticket waits before the triage job is made, so that
    /// tickets that arrive together make one job.
    #[serde(default = "default_triage_settle")]
    pub triage_settle: u32,
    /// The most tickets one triage job treats, oldest first.
    #[serde(default = "default_triage_batch")]
    pub triage_batch: u32,
    /// The inspection runs every this many missions (DEC-0091).
    pub inspection_every: u32,
    /// The monthly budget in cents; none is unlimited.
    pub monthly_budget: Option<u64>,
    /// The share of the budget, in percent, at which Cost warns.
    pub budget_warning: u8,
    /// Days a transcript is kept (DEC-0090).
    pub transcript_days: u32,
    /// Days a question that does not block waits before it is assumed (DEC-0066).
    pub question_delay_days: u32,
    /// Seconds a pool stays registered after its runner's lease expiry without a claim or
    /// heartbeat (MIS-0278).
    pub pool_margin_seconds: u32,
}

const fn default_triage_settle() -> u32 {
    60
}

const fn default_triage_batch() -> u32 {
    5
}

/// The longest settle time: a day, in seconds.
const MAX_TRIAGE_SETTLE: u32 = 86_400;

impl Default for Flow {
    fn default() -> Self {
        Self {
            fix_rounds: MAX_FIX_ROUNDS,
            merge_method: MergeMethod::default(),
            gating_workflow: None,
            pull_request_label: "minifactory".to_owned(),
            sessions_at_once: 1,
            dispatch: Dispatch::default(),
            triage: Dispatch::default(),
            triage_settle: default_triage_settle(),
            triage_batch: default_triage_batch(),
            inspection_every: 50,
            monthly_budget: None,
            budget_warning: 80,
            transcript_days: 90,
            question_delay_days: 2,
            pool_margin_seconds: 600,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub agents: BTreeMap<AgentRole, AgentSetting>,
    #[serde(default)]
    pub flow: Flow,
    #[serde(default)]
    pub gates: BTreeMap<Gate, Policy>,
    /// Days a finding of each research kind is trusted (DEC-0071). Staleness is never
    /// stored, so a change here takes effect on the next read.
    #[serde(default)]
    pub research: Periods,
}

/// One thing Settings holds, set to a value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "setting", content = "value", rename_all = "snake_case")]
pub enum Setting {
    Model(AgentRole, ModelName),
    Effort(AgentRole, Effort),
    /// None lifts the pin.
    Billing(AgentRole, Option<Billing>),
    Fallback(AgentRole, Vec<ModelName>),
    /// None lifts the need.
    Isolation(AgentRole, Option<Isolation>),
    Tags(AgentRole, Vec<String>),
    FixRounds(u8),
    MergeMethod(MergeMethod),
    GatingWorkflow(Option<String>),
    PullRequestLabel(String),
    SessionsAtOnce(u16),
    Dispatch(Dispatch),
    /// Whether the triage job is handed out as it is made (DEC-0114).
    Triage(Dispatch),
    /// Seconds to wait for tickets that arrive together, from 0 to a day.
    TriageSettle(u32),
    /// The most tickets one triage job treats, at least 1.
    TriageBatch(u32),
    InspectionEvery(u32),
    MonthlyBudget(Option<u64>),
    BudgetWarning(u8),
    TranscriptDays(u32),
    QuestionDelayDays(u32),
    PoolMargin(u32),
    Gate(Gate, Policy),
    /// The days a finding of this kind is trusted, at least 1.
    ResearchPeriod(ResearchKind, u32),
}

/// An event on the Settings record: who changed what, and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingsEvent {
    Changed {
        by: Role,
        at: Timestamp,
        setting: Setting,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SettingsRefusal {
    #[error("{by} cannot change a setting: Settings are the human's (DEC-0074)")]
    NotHuman { by: Role },
    #[error("gate {gate} is fixed: it stays `human` whatever is written (DEC-0074)")]
    FixedGate { gate: Gate },
    #[error("{field} is out of range: {reason}")]
    OutOfRange {
        field: &'static str,
        reason: &'static str,
    },
    #[error(
        "unknown research period key {key:?}: the keys are {}",
        research_period_keys()
    )]
    UnknownResearchPeriod { key: String },
}

const RESEARCH_PERIOD_PREFIX: &str = "research.period.";

fn research_period_keys() -> String {
    ResearchKind::ALL
        .into_iter()
        .map(|kind| format!("{RESEARCH_PERIOD_PREFIX}{kind}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The research kind a `research.period.<kind>` key names.
pub fn research_period_kind(key: &str) -> Result<ResearchKind, SettingsRefusal> {
    key.strip_prefix(RESEARCH_PERIOD_PREFIX)
        .and_then(|kind| ResearchKind::ALL.into_iter().find(|k| k.as_str() == kind))
        .ok_or_else(|| SettingsRefusal::UnknownResearchPeriod {
            key: key.to_owned(),
        })
}

impl Settings {
    /// The policy of a gate as the flow applies it: a fixed gate is `human` whatever the
    /// record holds, so a hand-edited record cannot loosen it.
    pub fn policy(&self, gate: Gate) -> Policy {
        if gate.is_fixed() {
            return Policy::Human;
        }
        self.gates
            .get(&gate)
            .copied()
            .unwrap_or_else(|| gate.default_policy())
    }

    pub fn agent(&self, role: AgentRole) -> AgentSetting {
        self.agents.get(&role).cloned().unwrap_or_default()
    }

    /// The settings after one more event, or why it is refused.
    pub fn apply(&self, event: &SettingsEvent) -> Result<Settings, SettingsRefusal> {
        let SettingsEvent::Changed { by, setting, .. } = event;
        if !by.is_human() {
            return Err(SettingsRefusal::NotHuman { by: *by });
        }
        let mut next = self.clone();
        match setting {
            Setting::Model(role, model) => {
                next.agents.entry(*role).or_default().model = Some(model.clone());
            }
            Setting::Effort(role, effort) => {
                next.agents.entry(*role).or_default().effort = Some(*effort);
            }
            Setting::Billing(role, billing) => {
                next.agents.entry(*role).or_default().billing = *billing;
            }
            Setting::Fallback(role, models) => {
                next.agents
                    .entry(*role)
                    .or_default()
                    .fallback
                    .clone_from(models);
            }
            Setting::Isolation(role, isolation) => {
                next.agents.entry(*role).or_default().isolation = *isolation;
            }
            Setting::Tags(role, tags) => {
                for tag in tags {
                    nonblank("tag", tag)?;
                }
                next.agents.entry(*role).or_default().tags.clone_from(tags);
            }
            Setting::FixRounds(rounds) => {
                if *rounds > MAX_FIX_ROUNDS {
                    return Err(SettingsRefusal::OutOfRange {
                        field: "fix rounds",
                        reason: "at most the model's last round",
                    });
                }
                next.flow.fix_rounds = *rounds;
            }
            Setting::MergeMethod(method) => next.flow.merge_method = *method,
            Setting::GatingWorkflow(workflow) => {
                if let Some(workflow) = workflow {
                    nonblank("gating workflow", workflow)?;
                }
                next.flow.gating_workflow.clone_from(workflow);
            }
            Setting::PullRequestLabel(label) => {
                nonblank("pull request label", label)?;
                next.flow.pull_request_label.clone_from(label);
            }
            Setting::SessionsAtOnce(count) => {
                positive("sessions at once", u64::from(*count))?;
                next.flow.sessions_at_once = *count;
            }
            Setting::Dispatch(dispatch) => next.flow.dispatch = *dispatch,
            Setting::Triage(dispatch) => next.flow.triage = *dispatch,
            Setting::TriageSettle(seconds) => {
                if *seconds > MAX_TRIAGE_SETTLE {
                    return Err(SettingsRefusal::OutOfRange {
                        field: "triage settle",
                        reason: "at most a day, in seconds",
                    });
                }
                next.flow.triage_settle = *seconds;
            }
            Setting::TriageBatch(tickets) => {
                positive("triage batch", u64::from(*tickets))?;
                next.flow.triage_batch = *tickets;
            }
            Setting::InspectionEvery(missions) => {
                positive("inspection interval", u64::from(*missions))?;
                next.flow.inspection_every = *missions;
            }
            Setting::MonthlyBudget(cents) => next.flow.monthly_budget = *cents,
            Setting::BudgetWarning(percent) => {
                if !(1..=100).contains(percent) {
                    return Err(SettingsRefusal::OutOfRange {
                        field: "budget warning",
                        reason: "a percent from 1 to 100",
                    });
                }
                next.flow.budget_warning = *percent;
            }
            Setting::TranscriptDays(days) => {
                positive("transcript retention", u64::from(*days))?;
                next.flow.transcript_days = *days;
            }
            Setting::QuestionDelayDays(days) => {
                positive("question delay", u64::from(*days))?;
                next.flow.question_delay_days = *days;
            }
            Setting::PoolMargin(seconds) => next.flow.pool_margin_seconds = *seconds,
            Setting::ResearchPeriod(kind, days) => {
                positive("research period", u64::from(*days))?;
                match kind {
                    ResearchKind::Benchmark => next.research.benchmark = *days,
                    ResearchKind::Survey => next.research.survey = *days,
                    ResearchKind::Study => next.research.study = *days,
                    ResearchKind::Watch => next.research.watch = *days,
                }
            }
            Setting::Gate(gate, policy) => {
                if gate.is_fixed() && *policy != Policy::Human {
                    return Err(SettingsRefusal::FixedGate { gate: *gate });
                }
                next.gates.insert(*gate, *policy);
            }
        }
        Ok(next)
    }
}

fn nonblank(field: &'static str, text: &str) -> Result<(), SettingsRefusal> {
    if text.trim().is_empty() || text.chars().any(char::is_control) {
        return Err(SettingsRefusal::OutOfRange {
            field,
            reason: "a non-empty line of text",
        });
    }
    Ok(())
}

fn positive(field: &'static str, value: u64) -> Result<(), SettingsRefusal> {
    if value == 0 {
        return Err(SettingsRefusal::OutOfRange {
            field,
            reason: "at least 1",
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests;
