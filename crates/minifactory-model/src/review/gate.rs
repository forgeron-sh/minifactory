//! The gate of a review (DEC-0086 stage 1): it starts only when the checks passed at the
//! head and the diff changed since the last review.

use serde::{Deserialize, Serialize};

use crate::change::{ChangeRuns, RunState};

/// What identifies a diff by its content, not by the commits that carry it: the CLI takes it
/// from `git patch-id`, so a rebase or a force-push with the same changes has the same one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DiffId(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Start,
    /// The checks at the head are not all green: nothing is reviewed on a red or pending run.
    ChecksNotPassed,
    /// The diff is the one the last review read.
    DiffUnchanged,
}

/// Whether every run at the head passed, restricted to the gating jobs when some are named.
pub fn checks_passed(runs: &ChangeRuns, gate: &[String]) -> bool {
    let mut seen = false;
    for run in runs.runs.iter().filter(|run| run.head == runs.head) {
        let mut run = run.clone();
        if !gate.is_empty() {
            run.jobs.retain(|job| gate.contains(&job.name));
        }
        if run.jobs.is_empty() {
            continue;
        }
        if run.state() != RunState::Passed {
            return false;
        }
        seen = true;
    }
    seen
}

/// The gate: `last` is the diff of the last review, none before the first.
pub fn start(runs: &ChangeRuns, gating: &[String], diff: &DiffId, last: Option<&DiffId>) -> Gate {
    if !checks_passed(runs, gating) {
        Gate::ChecksNotPassed
    } else if last == Some(diff) {
        Gate::DiffUnchanged
    } else {
        Gate::Start
    }
}
