//! The gates of the flow and the policy that says whether their actor must act (DEC-0074).
//!
//! A policy never changes who the actor of a gate is (DEC-0010), only whether that actor
//! has to act. `decide` is the one function every gate calls.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::progress::Timestamp;
use crate::role::{HumanForm, Role};

/// The gates Settings lists, in the order DEC-0074 gives them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Gate {
    StartDelivery,
    AcceptDecision,
    AcceptRisk,
    ValidateMission,
    MergeOnValidReview,
    TriageTicket,
    HumanBeforeMerge,
    FreezeRelease,
    CutRelease,
    StartTrial,
}

impl Gate {
    pub const ALL: [Gate; 10] = [
        Gate::StartDelivery,
        Gate::AcceptDecision,
        Gate::AcceptRisk,
        Gate::ValidateMission,
        Gate::MergeOnValidReview,
        Gate::TriageTicket,
        Gate::HumanBeforeMerge,
        Gate::FreezeRelease,
        Gate::CutRelease,
        Gate::StartTrial,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Gate::StartDelivery => "start-delivery",
            Gate::AcceptDecision => "accept-decision",
            Gate::AcceptRisk => "accept-risk",
            Gate::ValidateMission => "validate-mission",
            Gate::MergeOnValidReview => "merge-on-valid-review",
            Gate::TriageTicket => "triage-ticket",
            Gate::HumanBeforeMerge => "human-before-merge",
            Gate::FreezeRelease => "freeze-release",
            Gate::CutRelease => "cut-release",
            Gate::StartTrial => "start-trial",
        }
    }

    /// Accepting a decision (and so a bet or a plan), cutting a release and accepting a
    /// risk stay `human` whatever is written (DEC-0074).
    pub const fn is_fixed(self) -> bool {
        match self {
            Gate::AcceptDecision | Gate::CutRelease | Gate::AcceptRisk => true,
            Gate::StartDelivery
            | Gate::ValidateMission
            | Gate::MergeOnValidReview
            | Gate::TriageTicket
            | Gate::HumanBeforeMerge
            | Gate::FreezeRelease
            | Gate::StartTrial => false,
        }
    }

    /// The policy a gate has until Settings names one: the flow as it was before policies,
    /// where a valid review merged without a human and every other gate waited for one.
    pub const fn default_policy(self) -> Policy {
        match self {
            Gate::MergeOnValidReview => Policy::Auto,
            Gate::StartDelivery
            | Gate::AcceptDecision
            | Gate::AcceptRisk
            | Gate::ValidateMission
            | Gate::TriageTicket
            | Gate::HumanBeforeMerge
            | Gate::FreezeRelease
            | Gate::CutRelease
            | Gate::StartTrial => Policy::Human,
        }
    }

    /// Who acts at the gate, whatever its policy (DEC-0010).
    pub const fn actor(self) -> Role {
        Role::Human(HumanForm::Terminal)
    }
}

impl fmt::Display for Gate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown gate {0:?}")]
pub struct GateError(String);

impl FromStr for Gate {
    type Err = GateError;

    fn from_str(input: &str) -> Result<Self, GateError> {
        Gate::ALL
            .into_iter()
            .find(|gate| gate.as_str() == input)
            .ok_or_else(|| GateError(input.to_owned()))
    }
}

impl TryFrom<String> for Gate {
    type Error = GateError;

    fn try_from(text: String) -> Result<Self, GateError> {
        text.parse()
    }
}

impl From<Gate> for String {
    fn from(gate: Gate) -> Self {
        gate.as_str().to_owned()
    }
}

/// What a gate asks of its actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Policy {
    /// The human acts.
    Human,
    /// It passes unless the human refuses within the delay, in seconds.
    Veto { delay: u64 },
    /// It passes.
    Auto,
}

impl Policy {
    /// The policy Enter on a gate gives next: `human`, `veto 1d`, `auto`, and round again.
    pub const fn next(self) -> Policy {
        match self {
            Policy::Human => Policy::Veto { delay: 86_400 },
            Policy::Veto { .. } => Policy::Auto,
            Policy::Auto => Policy::Human,
        }
    }
}

impl fmt::Display for Policy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Policy::Human => f.write_str("human"),
            Policy::Auto => f.write_str("auto"),
            Policy::Veto { delay } => {
                let (count, unit) = match *delay {
                    d if d != 0 && d % 86_400 == 0 => (d / 86_400, 'd'),
                    d if d != 0 && d % 3_600 == 0 => (d / 3_600, 'h'),
                    d if d != 0 && d % 60 == 0 => (d / 60, 'm'),
                    d => (d, 's'),
                };
                write!(f, "veto {count}{unit}")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid policy {0:?}: expected `human`, `auto` or `veto <number><s|m|h|d>`")]
pub struct PolicyError(String);

impl FromStr for Policy {
    type Err = PolicyError;

    fn from_str(input: &str) -> Result<Self, PolicyError> {
        let fail = || PolicyError(input.to_owned());
        match input {
            "human" => return Ok(Policy::Human),
            "auto" => return Ok(Policy::Auto),
            _ => {}
        }
        let delay = input.strip_prefix("veto ").ok_or_else(fail)?;
        let unit = delay.chars().last().ok_or_else(fail)?;
        let seconds: u64 = match unit {
            's' => 1,
            'm' => 60,
            'h' => 3_600,
            'd' => 86_400,
            _ => return Err(fail()),
        };
        let digits = &delay[..delay.len() - 1];
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(fail());
        }
        let count: u64 = digits.parse().map_err(|_| fail())?;
        let delay = count
            .checked_mul(seconds)
            .filter(|d| *d > 0)
            .ok_or_else(fail)?;
        Ok(Policy::Veto { delay })
    }
}

impl TryFrom<String> for Policy {
    type Error = PolicyError;

    fn try_from(text: String) -> Result<Self, PolicyError> {
        text.parse()
    }
}

impl From<Policy> for String {
    fn from(policy: Policy) -> Self {
        policy.to_string()
    }
}

/// What a gate does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Passage {
    /// The human has to act.
    Waits,
    /// It passes now.
    Passes,
    /// It passes at the deadline unless the human refuses first.
    PassesAt(Timestamp),
    /// The deadline went by without a refusal: it passes, and the passage is recorded
    /// with the time it became due, not the time it was read.
    Due(Timestamp),
}

/// Whether `gate`, opened at `opened`, passes at `now` under `policy`. A fixed gate waits
/// for the human whatever the policy, and so does a gate the human refused.
pub fn decide(
    gate: Gate,
    policy: Policy,
    opened: Timestamp,
    refused: bool,
    now: Timestamp,
) -> Passage {
    if gate.is_fixed() || refused {
        return Passage::Waits;
    }
    match policy {
        Policy::Human => Passage::Waits,
        Policy::Auto => Passage::Passes,
        Policy::Veto { delay } => {
            let due = Timestamp::from_unix_seconds(opened.as_unix_seconds().saturating_add(delay));
            if now >= due {
                Passage::Due(due)
            } else {
                Passage::PassesAt(due)
            }
        }
    }
}

/// Where a valid review sends a mission: straight to its merge, or through `human`, held
/// by the gate whose policy it waits on (DEC-0064, DEC-0074). The server settles it when
/// the checks pass, so a policy changed during the review applies to the next one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "route", content = "gate", rename_all = "snake_case")]
pub enum ReviewRoute {
    Merge,
    Human(Gate),
}

/// The route of a valid review. A mission that asks for a human waits on the policy of
/// the human gate before the merge; any other waits on the policy of the merge on a valid
/// review. `auto` on the gate that applies lets it through.
pub fn review_route(
    human_gate: bool,
    before_merge: Policy,
    on_valid_review: Policy,
) -> ReviewRoute {
    if human_gate && before_merge != Policy::Auto {
        ReviewRoute::Human(Gate::HumanBeforeMerge)
    } else if on_valid_review != Policy::Auto {
        ReviewRoute::Human(Gate::MergeOnValidReview)
    } else {
        ReviewRoute::Merge
    }
}

#[cfg(test)]
mod tests;
