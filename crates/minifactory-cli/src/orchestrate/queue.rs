//! The queue of `minifactory orchestrate` (DEC-0021, DEC-0025, DEC-0040): which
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
    /// Whether its branch is merged into the base. Read for `done` missions only: any
    /// other state is false, since a running mission's fresh branch has no commit of its
    /// own and must stay queued.
    pub merged: bool,
}

/// The missions to carry, in order: oldest validation first, the lower number on equal
/// times. A mission that waits on a question, or that is not carried at all, is left out.
pub fn build(candidates: &[Candidate], questions: &[Question]) -> Vec<MissionId> {
    let mut queued: Vec<&Candidate> = candidates
        .iter()
        .filter(|candidate| carried(candidate.snapshot.state))
        // Its merge is done: carrying it again would only say "already merged".
        .filter(|candidate| !(candidate.merged && candidate.snapshot.state == MissionState::Done))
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

/// The next mission to carry: the first of [`build`] that the run has not carried yet. The
/// queue is read again after each mission, so one validated during the run is found.
pub fn next(
    candidates: &[Candidate],
    questions: &[Question],
    carried: &[MissionId],
) -> Option<MissionId> {
    build(candidates, questions)
        .into_iter()
        .find(|id| !carried.contains(id))
}

/// Whether the queue carries a mission in `state`.
const fn carried(state: MissionState) -> bool {
    match state {
        // `done` is carried for its merge, which may still be to do.
        MissionState::Ready | MissionState::Running | MissionState::Review | MissionState::Done => {
            true
        }
        MissionState::Draft
        | MissionState::Checks
        | MissionState::Human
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
    /// An agent's question is open: `status` shows it.
    Waiting {
        question: QuestionId,
        first_line: String,
    },
    /// The mission is in `problem`: `status` shows it.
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
        MissionState::Draft
        | MissionState::Checks
        | MissionState::Human
        | MissionState::Abandoned
        | MissionState::Held => Disposition::Left(snapshot.state),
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

/// What a mission became in a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fate {
    Merged,
    Held {
        reason: String,
        next: String,
    },
    Waiting {
        question: QuestionId,
        first_line: String,
    },
    Problem,
    /// A human changed it during the run, and it is as they left it.
    Left(MissionState),
    /// It stopped for a reason that holds, and the hold could not be recorded.
    NotHeld {
        reason: String,
        why: String,
    },
    /// The mission the interrupt reached.
    Interrupted,
    /// After an interrupt, its turn never came.
    NotReached,
}

impl Fate {
    pub const fn merged(&self) -> bool {
        matches!(self, Self::Merged)
    }

    /// The fate in a word, as `--json` names it.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Merged => "merged",
            Self::Held { .. } => "held",
            Self::Waiting { .. } => "waiting",
            Self::Problem => "problem",
            Self::Left(_) => "left",
            Self::NotHeld { .. } => "not_held",
            Self::Interrupted => "interrupted",
            Self::NotReached => "not_reached",
        }
    }

    /// The summary line of `mission`.
    pub fn line(&self, mission: MissionId) -> String {
        let what = match self {
            Self::Merged => "merged".to_owned(),
            Self::Held { reason, .. } => format!("held {reason}"),
            Self::Waiting {
                question,
                first_line,
            } => format!("waiting {question} {first_line}"),
            Self::Problem => "problem".to_owned(),
            Self::Left(state) => format!("left {state}"),
            Self::NotHeld { reason, why } => format!("not-held {why}: {reason}"),
            Self::Interrupted => "interrupted".to_owned(),
            Self::NotReached => "not-reached".to_owned(),
        };
        format!("mission {mission} {what}")
    }
}

#[cfg(test)]
mod tests;
