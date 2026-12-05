//! The stages of a review as sessions (DEC-0086 stages 3 to 5): which finders and verifiers
//! launch for a mission, what each is allowed to see, and what a failed stage does to the
//! review. Pure: the server or a runner launches what the plans say.

use std::num::NonZeroU32;

use thiserror::Error;

use super::{Coverage, FindingNumber, ReviewVerdict, Tracked};
use crate::entity::Difficulty;

/// The most defect runs a mission gets: more reads cost more than they find.
const MOST_DEFECT_RUNS: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StagesError {
    #[error("defect_runs must be from 1 to {MOST_DEFECT_RUNS}, not {0}")]
    DefectRuns(u32),
}

/// A kind of session of the review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Contract,
    Defect,
    Verifier,
}

impl Stage {
    pub const fn as_str(self) -> &'static str {
        match self {
            Stage::Contract => "contract",
            Stage::Defect => "defect",
            Stage::Verifier => "verifier",
        }
    }
}

/// How many defect runs each difficulty gets, from `[review]` of `agent.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefectRuns {
    low: NonZeroU32,
    medium: NonZeroU32,
    high: NonZeroU32,
}

impl DefectRuns {
    pub fn new(low: u32, medium: u32, high: u32) -> Result<Self, StagesError> {
        let one = |runs: u32| {
            NonZeroU32::new(runs)
                .filter(|runs| runs.get() <= MOST_DEFECT_RUNS)
                .ok_or(StagesError::DefectRuns(runs))
        };
        Ok(Self {
            low: one(low)?,
            medium: one(medium)?,
            high: one(high)?,
        })
    }

    pub const fn for_difficulty(self, difficulty: Difficulty) -> u32 {
        match difficulty {
            Difficulty::Low => self.low.get(),
            Difficulty::Medium => self.medium.get(),
            Difficulty::High => self.high.get(),
        }
    }
}

impl Default for DefectRuns {
    fn default() -> Self {
        Self {
            low: NonZeroU32::MIN,
            medium: NonZeroU32::MIN.saturating_add(1),
            high: NonZeroU32::MIN.saturating_add(2),
        }
    }
}

/// The order a defect run reads the changed files in, so runs do not share a blind spot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileOrder {
    AsDiffed,
    Reversed,
    LargestFirst,
}

/// One session to launch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Launch {
    pub stage: Stage,
    /// The run among those of its stage, from 1.
    pub run: u32,
    /// The mission's report is in its context; only the contract finder reads it.
    pub sees_report: bool,
    pub order: FileOrder,
    /// The finding it checks, for a verifier.
    pub finding: Option<FindingNumber>,
    /// A verifier starts from nothing but the finding and the diff.
    pub fresh: bool,
    pub read_only: bool,
}

/// The finders of a mission: one contract run, and the defect runs its difficulty asks.
pub fn finder_plan(difficulty: Difficulty, runs: DefectRuns) -> Vec<Launch> {
    const ORDERS: [FileOrder; 3] = [
        FileOrder::AsDiffed,
        FileOrder::Reversed,
        FileOrder::LargestFirst,
    ];
    let contract = Launch {
        stage: Stage::Contract,
        run: 1,
        sees_report: true,
        order: FileOrder::AsDiffed,
        finding: None,
        fresh: false,
        read_only: true,
    };
    let defects = ORDERS
        .into_iter()
        .zip(1..=runs.for_difficulty(difficulty))
        .map(|(order, run)| Launch {
            stage: Stage::Defect,
            run,
            sees_report: false,
            order,
            finding: None,
            fresh: false,
            read_only: true,
        });
    std::iter::once(contract).chain(defects).collect()
}

/// One verifier per merged finding.
pub fn verifier_plan(findings: &[Tracked]) -> Vec<Launch> {
    findings
        .iter()
        .zip(1..)
        .map(|(tracked, run)| Launch {
            stage: Stage::Verifier,
            run,
            sees_report: false,
            order: FileOrder::AsDiffed,
            finding: Some(tracked.id),
            fresh: true,
            read_only: true,
        })
        .collect()
}

/// How a stage ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageResult {
    Done,
    Failed,
    OutOfBudget,
}

/// What the stages' ends say of the review: a failed or out-of-budget stage is a failure,
/// and so is a launched stage that never reported, so `launched` is what the plans held.
pub fn coverage(launched: usize, stages: &[StageResult], refuted: u32) -> Coverage {
    let count = |wanted: fn(&StageResult) -> bool| {
        u32::try_from(stages.iter().filter(|stage| wanted(stage)).count()).unwrap_or(u32::MAX)
    };
    let missing = u32::try_from(launched.saturating_sub(stages.len())).unwrap_or(u32::MAX);
    Coverage {
        stages_run: count(|_| true),
        stages_failed: count(|stage| match stage {
            StageResult::Done => false,
            StageResult::Failed | StageResult::OutOfBudget => true,
        })
        .saturating_add(missing),
        refuted,
    }
}

/// What follows a review's verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    Final(ReviewVerdict),
    /// Run the whole review again.
    Rerun,
    /// An incomplete review rerun already: the Inbox.
    Human,
}

/// `attempt` counts from 1. An incomplete review is rerun once, then goes to the human; it
/// is never final and never `valid`.
pub const fn next(verdict: ReviewVerdict, attempt: u32) -> Next {
    match verdict {
        ReviewVerdict::Incomplete if attempt <= 1 => Next::Rerun,
        ReviewVerdict::Incomplete => Next::Human,
        ReviewVerdict::Valid | ReviewVerdict::NotValid | ReviewVerdict::NotValidNeedsHuman => {
            Next::Final(verdict)
        }
    }
}

#[cfg(test)]
mod tests {
    include!("stages_tests.rs");
}
