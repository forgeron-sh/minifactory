//! The question of DEC-0017 on the note base of DEC-0046 (DEC-0049): an agent session or
//! the human asks it, it waits in the human's inbox, and the human answers it once. It
//! blocks the role that asked, or it does not.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::id::{InitiativeId, MissionId, QuestionId, SessionId};
use crate::note::{self, NoteAuthor, NoteError, NoteLink, NoteScope, SessionPlace};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;
use crate::rule::{Action, Proposal, ProposalError, RuleName};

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
    /// Its scope when it is a mission's. A question stored before DEC-0049 always has one;
    /// none with no initiative either is the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission: Option<MissionId>,
    /// Its scope when it is an initiative's (DEC-0048): never beside a mission. Questions
    /// stored before this field read back with none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initiative: Option<InitiativeId>,
    /// The session that asked; none for the human.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionId>,
    /// An agent role, or the human.
    pub role: Role,
    pub text: String,
    pub options: Vec<String>,
    pub asked_at: Timestamp,
    pub answer: Option<Answer>,
    /// Whether the role that asked waits for the answer (DEC-0017). Questions stored
    /// before DEC-0049 all block.
    #[serde(default = "blocks")]
    pub blocking: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<NoteLink>,
    /// The rule of DEC-0050 that asked it. A question written before rules has none, and
    /// its snapshot does not write the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<RuleName>,
}

/// The serde default of `blocking`: a question stored before DEC-0049 blocks.
const fn blocks() -> bool {
    true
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
    #[error(transparent)]
    Note(#[from] NoteError),
    #[error(
        "only an agent's question at its own mission can block: a human, the project scope or an initiative has no role to stop"
    )]
    CannotBlock,
    #[error("the steward asks only at the project scope, not blocking, not at {scope} (DEC-0051)")]
    StewardScope { scope: String },
    #[error("a question holds both {mission} and {initiative}: it has one scope")]
    TwoScopes {
        mission: MissionId,
        initiative: InitiativeId,
    },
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
        Self::check_content(text, options)
    }

    /// The rules on the text and the options, whoever asks.
    pub fn check_content(text: &str, options: &[String]) -> Result<(), QuestionError> {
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

    /// What a stored question keeps: the rules of asking minus the scope rule, which
    /// needs the author's session.
    fn check_stored(&self) -> Result<(), QuestionError> {
        Self::check_content(&self.text, &self.options)?;
        self.author().check()?;
        note::check_links(&self.links)?;
        if let (Some(mission), Some(initiative)) = (self.mission, self.initiative) {
            return Err(QuestionError::TwoScopes {
                mission,
                initiative,
            });
        }
        if self.blocking && (self.role.is_human() || self.mission.is_none()) {
            return Err(QuestionError::CannotBlock);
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
            mission: Some(mission),
            initiative: None,
            session: Some(session),
            role,
            text,
            options,
            asked_at,
            answer: None,
            blocking: true,
            links: Vec::new(),
            rule: None,
        })
    }

    /// Any question, as `author` asks it at `scope`, after every check of asking.
    /// `place` is the mission of the author's session and its initiative, which only an
    /// agent has. Only an agent at a mission can block: DEC-0017 stops "the role on its mission".
    #[expect(
        clippy::too_many_arguments,
        reason = "a question is built from the base of DEC-0046 and its own fields, as the note types are"
    )]
    pub fn write(
        id: QuestionId,
        author: NoteAuthor,
        place: Option<SessionPlace>,
        scope: NoteScope,
        blocking: bool,
        links: Vec<NoteLink>,
        text: impl Into<String>,
        options: Vec<String>,
        asked_at: Timestamp,
    ) -> Result<Self, QuestionError> {
        let text = text.into();
        Self::check_content(&text, &options)?;
        author.check()?;
        // The steward has no session mission to match, so the scope rule would name the
        // wrong cause: the question's own rule says where it may ask.
        if author.role == Role::Steward {
            match scope {
                NoteScope::Project => {}
                NoteScope::Mission(mission) => {
                    return Err(QuestionError::StewardScope {
                        scope: mission.to_string(),
                    });
                }
                NoteScope::Initiative(initiative) => {
                    return Err(QuestionError::StewardScope {
                        scope: initiative.to_string(),
                    });
                }
            }
        } else {
            note::check_scope(&author, place, &scope)?;
        }
        note::check_links(&links)?;
        let (mission, initiative) = match scope {
            NoteScope::Mission(mission) => (Some(mission), None),
            NoteScope::Initiative(initiative) => (None, Some(initiative)),
            NoteScope::Project => (None, None),
        };
        if blocking && (author.role.is_human() || mission.is_none()) {
            return Err(QuestionError::CannotBlock);
        }
        Ok(Self {
            id,
            mission,
            initiative,
            session: author.session,
            role: author.role,
            text,
            options,
            asked_at,
            answer: None,
            blocking,
            links,
            rule: None,
        })
    }

    /// The inbox entry a rule of DEC-0050 proposes: an open question that does not block,
    /// at the project scope whatever the author's role, with no option. Its text is the
    /// rule's title, a blank line and the body. It checks the content and the author, not
    /// the scope rule.
    pub fn ask_by_rule(
        id: QuestionId,
        proposal: &Proposal,
        author: NoteAuthor,
        asked_at: Timestamp,
    ) -> Result<Self, ProposalError> {
        // Any other action is refused, so a new one needs no answer here.
        if !matches!(proposal.action, Action::Inbox { .. }) {
            return Err(proposal.wrong_action("inbox"));
        }
        let text = format!("{}\n\n{}", proposal.title, proposal.body);
        let links = proposal.links();
        Self::check_content(&text, &[])?;
        author.check().map_err(QuestionError::from)?;
        note::check_links(&links).map_err(QuestionError::from)?;
        Ok(Self {
            id,
            mission: None,
            initiative: None,
            session: author.session,
            role: author.role,
            text,
            options: Vec::new(),
            asked_at,
            answer: None,
            blocking: false,
            links,
            rule: Some(proposal.rule.clone()),
        })
    }

    /// Where it was asked: its mission, its initiative, or the project.
    pub fn scope(&self) -> NoteScope {
        match (self.mission, self.initiative) {
            (Some(mission), _) => NoteScope::Mission(mission),
            (None, Some(initiative)) => NoteScope::Initiative(initiative),
            (None, None) => NoteScope::Project,
        }
    }

    pub const fn author(&self) -> NoteAuthor {
        NoteAuthor {
            role: self.role,
            session: self.session,
        }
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
        self.check_stored()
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
