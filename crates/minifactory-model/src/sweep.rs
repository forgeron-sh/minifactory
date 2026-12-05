//! What has come due, as a pure function (MIS-0251). The server's tick reads the project's
//! snapshots and Settings, asks what is due, and writes each answer as the policy
//! (DEC-0074): a delay that passes is the project's rule acting, not a person.

use crate::{Question, QuestionEvent, QuestionId, Role, Settings, Timestamp};

/// A write that has come due.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Due {
    /// The delay of a question that does not block has passed (DEC-0066).
    AssumeQuestion { question: QuestionId, at: Timestamp },
}

impl Due {
    /// Who the write is attributed to: the policy, which no gate counts as the human.
    pub const fn actor(&self) -> Role {
        match self {
            Due::AssumeQuestion { .. } => Role::Policy,
        }
    }

    pub const fn question_event(&self) -> QuestionEvent {
        match self {
            Due::AssumeQuestion { at, .. } => QuestionEvent::Assumed { at: *at },
        }
    }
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
