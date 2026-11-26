//! The queue of `minifactory orchestrate` with no mission given (DEC-0021, DEC-0025): which
//! missions are carried and in what order, and what becomes of one that stops. Pure: the
//! caller reads the store and acts on the answers.

use minifactory_model::{
    MissionId, MissionSnapshot, MissionState, Question, QuestionId, Timestamp,
};

/// A mission as the queue sees it.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub snapshot: MissionSnapshot,
    /// When its `Validated` event was written; none if the log has no such event.
    pub validated: Option<Timestamp>,
}

/// The missions to carry, in order: oldest validation first, the lower number on equal
/// times. A mission that waits on a question, or that is not carried at all, is left out.
pub fn build(candidates: &[Candidate], questions: &[Question]) -> Vec<MissionId> {
    let _ = (candidates, questions);
    Vec::new()
}

/// What to do with a mission the loop stopped on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Disposition {
    /// An interrupt: the run ends, and nothing is recorded.
    Interrupted,
    /// An agent's question is open: the inbox shows it.
    Waiting {
        question: QuestionId,
        first_line: String,
    },
    /// The mission is in `problem`: the inbox shows it.
    Problem,
    /// A human changed the mission during the run: it is as they left it.
    Left(MissionState),
    /// Any other stop: the mission is held.
    Hold,
}

/// What becomes of `snapshot` after the loop stopped on it, `interrupted` saying whether
/// the stop is an interrupt.
pub fn dispose(
    interrupted: bool,
    snapshot: &MissionSnapshot,
    questions: &[Question],
) -> Disposition {
    let _ = (interrupted, snapshot, questions);
    Disposition::Hold
}

#[cfg(test)]
mod tests;
