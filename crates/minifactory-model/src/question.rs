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
    pub fn check(role: Role, text: &str, options: &[String]) -> Result<(), QuestionError> {
        if role.is_human() {
            return Err(QuestionError::NotAnAgent { role });
        }
        if text.trim().is_empty() {
            return Err(QuestionError::BlankText);
        }
        if options.len() > MAX_OPTIONS {
            return Err(QuestionError::TooManyOptions {
                count: options.len(),
            });
        }
        for (index, option) in options.iter().enumerate() {
            let position = index + 1;
            if option.trim().is_empty() {
                return Err(QuestionError::BlankOption { position });
            }
            if option.contains(['\n', '\r']) {
                return Err(QuestionError::MultilineOption { position });
            }
            if let Some(first) = options.iter().take(index).position(|other| other == option) {
                return Err(QuestionError::SameOptions {
                    first: first + 1,
                    second: position,
                });
            }
        }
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
        let text = text.into();
        Self::check(role, &text, &options)?;
        Ok(Self {
            id,
            mission,
            session,
            role,
            text,
            options,
            asked_at,
            answer: None,
        })
    }

    pub const fn state(&self) -> QuestionState {
        match self.answer {
            Some(_) => QuestionState::Answered,
            None => QuestionState::Open,
        }
    }

    /// The first line of its text, for a row or an inbox line.
    pub fn first_line(&self) -> &str {
        self.text.lines().next().unwrap_or_default()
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

    fn apply(&self, event: &QuestionEvent) -> Result<Self, Refusal> {
        let question = self.id;
        if let Some(answer) = &self.answer {
            return Err(Refusal::QuestionAnswered {
                question,
                at: answer.at,
            });
        }
        match event {
            QuestionEvent::Answered { at, text } => {
                if text.trim().is_empty() {
                    return Err(Refusal::BlankAnswer { question });
                }
                if *at < self.asked_at {
                    return Err(Refusal::AnswerBeforeQuestion {
                        question,
                        at: *at,
                        asked: self.asked_at,
                    });
                }
                let mut next = self.clone();
                next.answer = Some(Answer {
                    text: text.clone(),
                    at: *at,
                });
                Ok(next)
            }
        }
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let question = self.id;
        Self::check(self.role, &self.text, &self.options)
            .map_err(|error| SnapshotIssue::Question { question, error })?;
        match &self.answer {
            Some(answer) if answer.text.trim().is_empty() => {
                Err(SnapshotIssue::QuestionBlankAnswer { question })
            }
            Some(answer) if answer.at < self.asked_at => {
                Err(SnapshotIssue::QuestionAnsweredBefore { question })
            }
            Some(_) | None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
