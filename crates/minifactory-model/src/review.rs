//! Findings and verdicts of the review as data (DEC-0086 stages 5 and 6): what a finder
//! proposes, what a verifier answers, how findings merge by failure and keep their number
//! across rounds, what becomes of each, and the verdict. The four tests themselves are text
//! of the skills; a record only carries the verifier's answer to each.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::id::MissionId;
use crate::note::{Actor, Effort, Evidence, Priority, Severity};
use crate::ticket::{Properties, Source};

mod document;
mod gate;
mod pack;
mod rereview;
mod stages;

pub use document::{ReviewDocument, Verified};
pub use gate::{DiffId, Gate, checks_passed, start};
pub use pack::{
    Caller, Claim, ClaimSource, ContextPack, Declined, MissionParts, PackError, PackInputs,
    RuleDocument,
};
pub use rereview::{
    Block, BlockStatus, Changed, FixDiff, ProofRun, Reround, block_status, rereview_outcome,
};
pub use stages::{
    DefectRuns, FileOrder, Launch, Next, Stage, StageResult, StagesError, coverage, finder_plan,
    next, verifier_plan,
};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReviewError {
    #[error("lines run from 1 and the first must not pass the last")]
    Lines,
    #[error("the review has no finding number left")]
    NumbersExhausted,
}

/// Which finder proposed the finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lens {
    Contract,
    Defect,
}

/// What kind of failure a finding names; it decides the ticket type when it does not block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Defect,
    Risk,
    Debt,
    /// A report, test or file the mission promised and the diff lacks: a chore, never a ticket.
    MissingArtefact,
}

/// A range of lines of one file, both ends included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawLines")]
pub struct Lines {
    first: u32,
    last: u32,
}

/// The wire form of `Lines`, checked on the way in: finders' records are model output.
#[derive(Deserialize)]
struct RawLines {
    first: u32,
    last: u32,
}

impl TryFrom<RawLines> for Lines {
    type Error = ReviewError;

    fn try_from(raw: RawLines) -> Result<Self, ReviewError> {
        Lines::new(raw.first, raw.last)
    }
}

impl Lines {
    pub fn new(first: u32, last: u32) -> Result<Self, ReviewError> {
        if first == 0 || last < first {
            Err(ReviewError::Lines)
        } else {
            Ok(Self { first, last })
        }
    }

    pub const fn first(self) -> u32 {
        self.first
    }

    pub const fn last(self) -> u32 {
        self.last
    }

    fn overlaps(self, other: Self) -> bool {
        self.first <= other.last && other.first <= self.last
    }

    fn union(self, other: Self) -> Self {
        Self {
            first: self.first.min(other.first),
            last: self.last.max(other.last),
        }
    }
}

/// What a finder reports, before any merge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawFinding {
    pub lens: Lens,
    pub category: Category,
    pub path: String,
    pub lines: Lines,
    pub title: String,
    pub body: String,
    pub severity: Severity,
    pub actor: Actor,
    pub effort: Effort,
}

/// A finding's number inside one mission's review, kept across rounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FindingNumber(pub u32);

impl fmt::Display for FindingNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "F-{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tracked {
    pub id: FindingNumber,
    pub finding: RawFinding,
}

/// Merges `found` by failure: the same file and overlapping lines are one failure, however
/// the finders worded it. A failure already in `earlier` keeps its number; the rest take the
/// next ones. The result is in number order.
pub fn merge(earlier: &[Tracked], found: Vec<RawFinding>) -> Result<Vec<Tracked>, ReviewError> {
    let mut next = earlier
        .iter()
        .map(|tracked| tracked.id.0)
        .max()
        .unwrap_or(0);
    let mut merged: Vec<Tracked> = Vec::new();
    for finding in found {
        if let Some(same) = merged
            .iter_mut()
            .find(|tracked| same_failure(&tracked.finding, &finding))
        {
            same.finding.lines = same.finding.lines.union(finding.lines);
            continue;
        }
        let id = match earlier.iter().find(|tracked| {
            same_failure(&tracked.finding, &finding)
                && merged.iter().all(|done| done.id != tracked.id)
        }) {
            Some(tracked) => tracked.id,
            None => {
                next = next.checked_add(1).ok_or(ReviewError::NumbersExhausted)?;
                FindingNumber(next)
            }
        };
        merged.push(Tracked { id, finding });
    }
    // A range widened by a merge can now reach another finding: collapse until stable.
    while let Some((keep, drop)) = overlapping_pair(&merged) {
        let gone = merged.remove(drop);
        if let Some(kept) = merged.get_mut(keep) {
            kept.finding.lines = kept.finding.lines.union(gone.finding.lines);
        }
    }
    merged.sort_by_key(|tracked| tracked.id);
    Ok(merged)
}

fn overlapping_pair(list: &[Tracked]) -> Option<(usize, usize)> {
    list.iter().enumerate().find_map(|(i, a)| {
        list.iter()
            .enumerate()
            .skip(i + 1)
            .find(|(_, b)| same_failure(&a.finding, &b.finding))
            .map(|(j, _)| (i, j))
    })
}

fn same_failure(a: &RawFinding, b: &RawFinding) -> bool {
    a.path == b.path && a.lines.overlaps(b.lines)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Confirmed,
    Refuted,
    Unsure,
}

/// The verifier's answer to each of the four tests of `review-mission`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FourTests {
    pub category: bool,
    pub evidence: bool,
    pub realistic_actor: bool,
    pub in_scope: bool,
}

impl FourTests {
    pub const fn pass(self) -> bool {
        self.category && self.evidence && self.realistic_actor && self.in_scope
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verification {
    pub answer: Answer,
    pub reason: String,
    pub tests: FourTests,
    /// The verifier wrote a test that fails at the reviewed commit.
    pub reproduced: bool,
    /// A fix needs files outside `touches` or a decision.
    pub needs_human: bool,
}

/// A ticket the review writes in `triage`; the server gives it its author and number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketDraft {
    pub title: String,
    pub body: String,
    pub priority: Priority,
    pub source: Source,
    pub properties: Properties,
}

/// What becomes of one verified finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Block,
    Chore,
    Ticket(TicketDraft),
    /// Kept in the review's log only.
    Logged,
}

impl Outcome {
    pub fn of(mission: MissionId, finding: &RawFinding, check: &Verification) -> Self {
        match check.answer {
            Answer::Refuted => Outcome::Logged,
            Answer::Unsure => Outcome::Ticket(draft(mission, finding, check)),
            Answer::Confirmed => match finding.category {
                Category::MissingArtefact => Outcome::Chore,
                Category::Defect | Category::Risk | Category::Debt if check.tests.pass() => {
                    Outcome::Block
                }
                Category::Defect | Category::Risk | Category::Debt => {
                    Outcome::Ticket(draft(mission, finding, check))
                }
            },
        }
    }
}

fn draft(mission: MissionId, finding: &RawFinding, check: &Verification) -> TicketDraft {
    let properties = match finding.category {
        Category::Defect => Properties::Bug {
            severity: finding.severity,
            effort: finding.effort,
            evidence: if check.reproduced {
                Evidence::Reproduced
            } else {
                Evidence::ReadOnly
            },
            actor: finding.actor,
        },
        Category::Risk => Properties::Risk {
            severity: finding.severity,
            actor: finding.actor,
        },
        Category::Debt => Properties::Debt {
            effort: finding.effort,
        },
        // Confirmed, a missing artefact is a chore; only an unsure one reaches a ticket.
        Category::MissingArtefact => Properties::Task {
            effort: finding.effort,
        },
    };
    let priority = match finding.severity {
        Severity::Critical => Priority::Urgent,
        Severity::High => Priority::High,
        Severity::Medium => Priority::Medium,
        Severity::Low => Priority::Low,
    };
    TicketDraft {
        title: finding.title.clone(),
        body: format!(
            "{}\n\n{}:{}-{}\n\nVerifier: {}",
            finding.body,
            finding.path,
            finding.lines.first(),
            finding.lines.last(),
            check.reason
        ),
        priority,
        source: Source::Review { mission },
        properties,
    }
}

/// Which stages ran, which failed, and how many findings were refuted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coverage {
    pub stages_run: u32,
    pub stages_failed: u32,
    pub refuted: u32,
}

impl Coverage {
    pub const fn complete() -> Self {
        Self {
            stages_run: 0,
            stages_failed: 0,
            refuted: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewVerdict {
    Valid,
    NotValid,
    NotValidNeedsHuman,
    /// A finder or verifier failed or ran out of budget; never `valid`.
    Incomplete,
}

impl ReviewVerdict {
    pub const fn as_str(self) -> &'static str {
        match self {
            ReviewVerdict::Valid => "valid",
            ReviewVerdict::NotValid => "not valid",
            ReviewVerdict::NotValidNeedsHuman => "not valid, needs a human",
            ReviewVerdict::Incomplete => "incomplete",
        }
    }
}

impl fmt::Display for ReviewVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The verdict DEC-0086 stage 6 gives. `needs_human` comes from `needs_human` over the
/// verified findings, which looks at blocking ones only.
pub fn verdict(outcomes: &[Outcome], coverage: &Coverage, needs_human: bool) -> ReviewVerdict {
    if coverage.stages_failed > 0 {
        ReviewVerdict::Incomplete
    } else if outcomes
        .iter()
        .any(|outcome| matches!(outcome, Outcome::Block))
    {
        if needs_human {
            ReviewVerdict::NotValidNeedsHuman
        } else {
            ReviewVerdict::NotValid
        }
    } else {
        ReviewVerdict::Valid
    }
}

/// Whether a blocking finding's fix needs a human. What does not block never asks one.
pub fn needs_human(verified: &[(Outcome, Verification)]) -> bool {
    verified
        .iter()
        .any(|(outcome, check)| matches!(outcome, Outcome::Block) && check.needs_human)
}

#[cfg(test)]
mod document_tests;
#[cfg(test)]
mod pack_tests;
#[cfg(test)]
mod rereview_tests;
#[cfg(test)]
mod tests;
