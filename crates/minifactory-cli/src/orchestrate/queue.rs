//! The queue of `minifactory orchestrate` with no mission given (DEC-0021, DEC-0025): which
//! missions are carried and in what order, and what becomes of one that stops. Pure: the
//! caller reads the store and acts on the answers.

use minifactory_model::{
    MissionId, MissionSnapshot, MissionState, Question, QuestionId, Role, Timestamp,
};

use crate::run::{Turn, turn, waiting_on};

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
    let mut queued: Vec<&Candidate> = candidates
        .iter()
        .filter(|candidate| carried(candidate.snapshot.state))
        .filter(|candidate| waiting(&candidate.snapshot, questions).is_none())
        .collect();
    // No validation time sorts after every time: a log without one is odd, and the
    // mission is better late than first.
    queued.sort_by_key(|candidate| {
        (
            candidate.validated.is_none(),
            candidate.validated,
            candidate.snapshot.mission.id,
        )
    });
    queued
        .into_iter()
        .map(|candidate| candidate.snapshot.mission.id)
        .collect()
}

/// Whether the queue carries a mission in `state`.
const fn carried(state: MissionState) -> bool {
    match state {
        // `done` is carried for its merge, which may still be to do.
        MissionState::Ready | MissionState::Running | MissionState::Review | MissionState::Done => {
            true
        }
        MissionState::Draft
        | MissionState::Problem
        | MissionState::Abandoned
        | MissionState::Held => false,
    }
}

/// The open question of the role whose turn it is on `snapshot`, if there is one.
fn waiting<'a>(snapshot: &MissionSnapshot, questions: &'a [Question]) -> Option<&'a Question> {
    let role = match turn(snapshot) {
        Turn::Agent(role) => role,
        // Milestones under way are the coder's.
        Turn::Milestones => Role::Coder,
        Turn::Human | Turn::Held | Turn::Closed => return None,
    };
    waiting_on(questions, snapshot.mission.id, role)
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
    if interrupted {
        return Disposition::Interrupted;
    }
    match snapshot.state {
        MissionState::Problem => Disposition::Problem,
        MissionState::Draft | MissionState::Abandoned | MissionState::Held => {
            Disposition::Left(snapshot.state)
        }
        MissionState::Ready | MissionState::Running | MissionState::Review | MissionState::Done => {
            match waiting(snapshot, questions) {
                Some(question) => Disposition::Waiting {
                    question: question.id,
                    first_line: question.first_line().to_owned(),
                },
                None => Disposition::Hold,
            }
        }
    }
}

#[cfg(test)]
mod tests;
