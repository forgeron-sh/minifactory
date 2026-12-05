//! What has come due, as a pure function (MIS-0251). The server's tick reads the project's
//! snapshots and Settings, asks what is due, and writes each answer as the policy
//! (DEC-0074): a delay that passes is the project's rule acting, not a person.

use crate::{
    EntityId, Gate, Passage, Question, QuestionEvent, QuestionId, Role, Settings, Timestamp, decide,
};

/// A write that has come due.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Due {
    /// The delay of a question that does not block has passed (DEC-0066).
    AssumeQuestion { question: QuestionId, at: Timestamp },
    /// The policy of a gate lets its record through: the actor is the policy, and `at` is
    /// when it became due, which is `now` for `auto` and the deadline for `veto`.
    PassGate {
        gate: Gate,
        target: EntityId,
        at: Timestamp,
    },
}

impl Due {
    /// Who the write is attributed to: the policy, which no gate counts as the human.
    pub const fn actor(&self) -> Role {
        match self {
            Due::AssumeQuestion { .. } | Due::PassGate { .. } => Role::Policy,
        }
    }
}

/// The assumption a due question gets.
pub const fn assumed(at: Timestamp) -> QuestionEvent {
    QuestionEvent::Assumed { at }
}

/// A record waiting at a gate, as the server read it: the time is when it began to wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Open {
    pub gate: Gate,
    pub target: EntityId,
    pub opened: Timestamp,
}

/// What the policies of the gates let through at `now`. Every gate asks `decide`, the one
/// function that says whether its actor must act, so a fixed gate waits whatever is
/// written. A record the human refused is no longer waiting, so it is not listed.
pub fn gates_due(open: &[Open], settings: &Settings, now: Timestamp) -> Vec<Due> {
    open.iter()
        .filter_map(|waiting| {
            let at = match decide(
                waiting.gate,
                settings.policy(waiting.gate),
                waiting.opened,
                false,
                now,
            ) {
                Passage::Passes => now,
                Passage::Due(due) => due,
                Passage::Waits | Passage::PassesAt(_) => return None,
            };
            Some(Due::PassGate {
                gate: waiting.gate,
                target: waiting.target,
                at,
            })
        })
        .collect()
}

/// What has come due at `now`. Once the writes are applied the same call returns nothing,
/// so a sweep that runs twice, or after a restart, writes each of them once.
pub fn due(questions: &[Question], settings: &Settings, now: Timestamp) -> Vec<Due> {
    questions
        .iter()
        // A declined question was passed to the human on purpose: no assumption stands in.
        .filter(|question| {
            question.declined.is_none()
                && question.assumption_due(settings.flow.question_delay_days, now)
        })
        .map(|question| Due::AssumeQuestion {
            question: question.id,
            at: now,
        })
        .collect()
}

#[cfg(test)]
mod tests;
