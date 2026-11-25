//! The question of DEC-0017: an agent session asks it, it waits in the human's inbox,
//! and the human answers it once.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::id::{MissionId, QuestionId, SessionId};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;

/// Options are numbered from 1 so the human can name one: one digit each.
pub const MAX_OPTIONS: usize = 9;

/// The human's answer: free text, which may copy an option.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub text: String,
    pub at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub id: QuestionId,
    pub mission: MissionId,
    /// The session that asked, whose mission and role the question carries.
    pub session: SessionId,
    /// An agent role: a human decides and does not ask.
    pub role: Role,
    pub text: String,
    pub options: Vec<String>,
    pub asked_at: Timestamp,
    pub answer: Option<Answer>,
}

/// Why a question cannot be asked. Options are numbered from 1.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum QuestionError {
    #[error("a question is asked by an agent role, not {role}: a human decides and does not ask")]
    NotAnAgent { role: Role },
    #[error("the text of a question cannot be blank")]
    BlankText,
    #[error("a question proposes at most {MAX_OPTIONS} options, not {count}")]
    TooManyOptions { count: usize },
    #[error("option {position} is blank")]
    BlankOption { position: usize },
    #[error("option {position} holds a line break: an option is one line")]
    MultilineOption { position: usize },
    #[error("options {first} and {second} are the same")]
    SameOptions { first: usize, second: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuestionState {
    Open,
    Answered,
}

impl QuestionState {
    pub const ALL: [QuestionState; 2] = [QuestionState::Open, QuestionState::Answered];

    pub const fn as_str(self) -> &'static str {
        match self {
            QuestionState::Open => "open",
            QuestionState::Answered => "answered",
        }
    }
}

impl fmt::Display for QuestionState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Question {
    /// The rules on who asks and what, checked before anything is allocated.
    pub fn check(_role: Role, _text: &str, _options: &[String]) -> Result<(), QuestionError> {
        Ok(())
    }

    /// A question as its session asks it: open, with no answer.
    pub fn ask(
        id: QuestionId,
        mission: MissionId,
        session: SessionId,
        role: Role,
        text: impl Into<String>,
        options: Vec<String>,
        asked_at: Timestamp,
    ) -> Result<Self, QuestionError> {
        Ok(Self {
            id,
            mission,
            session,
            role,
            text: text.into(),
            options,
            asked_at,
            answer: None,
        })
    }

    pub const fn state(&self) -> QuestionState {
        QuestionState::Open
    }

    /// The first line of its text, for a row or an inbox line.
    pub fn first_line(&self) -> &str {
        ""
    }
}

/// An event on a question's ref. Its asking is its creation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionEvent {
    Answered { at: Timestamp, text: String },
}

impl Snapshot for Question {
    type Event = QuestionEvent;

    fn apply(&self, _event: &QuestionEvent) -> Result<Self, Refusal> {
        Ok(self.clone())
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        Ok(())
    }
}

#[cfg(test)]
mod tests;
