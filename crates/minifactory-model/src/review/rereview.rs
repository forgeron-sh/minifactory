//! Re-review (DEC-0086 stage 7): what a fix round changes about a review. Each block of the
//! brief is read from the checks that ran its proof tests, and the finders' findings are
//! judged against the fix diff only, so a review cannot widen its standard from one round
//! to the next.

use super::{FindingNumber, Lines, Outcome, RawFinding, Verification, draft};
use crate::id::MissionId;

/// A block of the previous round's fix brief and the tests that prove it done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub id: FindingNumber,
    pub proofs: Vec<String>,
}

/// One proof test as the checks ran it at the new head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofRun {
    pub test: String,
    pub passed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockStatus {
    Fixed,
    NotFixed,
}

impl BlockStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            BlockStatus::Fixed => "fixed",
            BlockStatus::NotFixed => "not fixed",
        }
    }
}

/// A block is fixed only when every proof test of the brief ran and passed. A proof that did
/// not run shows nothing, and a block with no proof was never provable.
pub fn block_status(block: &Block, runs: &[ProofRun]) -> BlockStatus {
    let proven = !block.proofs.is_empty()
        && block
            .proofs
            .iter()
            .all(|proof| runs.iter().any(|run| run.test == *proof && run.passed));
    if proven {
        BlockStatus::Fixed
    } else {
        BlockStatus::NotFixed
    }
}

/// A range of lines of the fix diff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub path: String,
    pub lines: Lines,
}

/// What the fixer changed in this round, from the diff of the fix commits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixDiff {
    changed: Vec<Changed>,
}

impl FixDiff {
    pub const fn new(changed: Vec<Changed>) -> Self {
        Self { changed }
    }

    /// Whether the lines of a finding overlap a change of the fix.
    pub fn touches(&self, path: &str, lines: Lines) -> bool {
        self.changed
            .iter()
            .any(|changed| changed.path == path && changed.lines.overlaps(lines))
    }
}

/// How a finding of a re-review relates to the earlier rounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reround {
    /// The earlier block whose change the finding asks to undo.
    pub undoes: Option<FindingNumber>,
    /// The change it asks to undo opened a security hole.
    pub security: bool,
}

/// What becomes of a verified finding on a re-review. A finding that asks to undo what an
/// earlier round asked for is dropped unless it is a security one, and a confirmed finding
/// outside the fix diff is a ticket: the first review had its chance to find it.
pub fn rereview_outcome(
    mission: MissionId,
    finding: &RawFinding,
    check: &Verification,
    diff: &FixDiff,
    reround: Reround,
) -> Outcome {
    if reround.undoes.is_some() && !reround.security {
        return Outcome::Logged;
    }
    match Outcome::of(mission, finding, check) {
        Outcome::Block if !diff.touches(&finding.path, finding.lines) => {
            Outcome::Ticket(draft(mission, finding, check))
        }
        outcome @ (Outcome::Block | Outcome::Chore | Outcome::Ticket(_) | Outcome::Logged) => {
            outcome
        }
    }
}
