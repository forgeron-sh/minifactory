//! The question of DEC-0017 on the note base of DEC-0046 (DEC-0049): an agent session or
//! the human asks it, it waits in the human's inbox, and the human answers it once. It
//! blocks the role that asked, or it does not.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::flow::MissionSnapshot;
use crate::id::{DecisionId, DeliveryId, EntityId, MissionId, QuestionId, SessionId, TicketId};
use crate::note::{self, NoteAuthor, NoteError, NoteLink, NoteScope, SessionPlace};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;
use crate::rule::{Action, Proposal, ProposalError, RuleName};
use crate::ticket::TicketStatus;

const SECONDS_PER_DAY: u64 = 86_400;

/// Options are numbered from 1 so the human can name one: one digit each.
pub const MAX_OPTIONS: usize = 9;

/// Who answered (DEC-0066): Health splits the questions on it, because an agent that
/// answered from the record means the knowledge existed but was not given to the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answerer {
    /// The routed agent, from the record.
    Agent,
    /// An answer stored before the route has this one: the human was the only answerer.
    #[default]
    Human,
    /// The question went `assumed`: nobody answered.
    Nobody,
}

impl Answerer {
    pub const fn as_str(self) -> &'static str {
        match self {
            Answerer::Agent => "agent",
            Answerer::Human => "human",
            Answerer::Nobody => "nobody",
        }
    }
}

impl fmt::Display for Answerer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An answer: free text, which may copy an option. The routed agent's carries the
/// reference it read; the assumption that took the place of an answer carries none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub text: String,
    pub at: Timestamp,
    #[serde(default)]
    pub by: Answerer,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
}

/// Why the routed agent passed the question on (DEC-0066): it says why it cannot answer
/// from the record, and only then does the question reach the human.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declined {
    pub role: Role,
    pub reason: String,
    pub at: Timestamp,
}

/// Where a closed question's answer goes (DEC-0066). The destinations that name an entity
/// of the Product or the Architecture join when those entities exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "to", rename_all = "snake_case")]
pub enum Destination {
    /// True for this mission only.
    Local,
    /// A decision proposed with the answer.
    Decision { decision: DecisionId },
    /// The answer is work to do.
    Ticket { ticket: TicketId },
}

/// Whom an open question waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// The agent that can answer from the record, first.
    Agent(Role),
    /// The human, who reads it in the Inbox.
    Human,
}

/// The route table (DEC-0066): a mission's question goes to the author. The product role
/// takes a pitch's from MIS-0138; until then every other scope goes to the human.
const fn routed_role(scope: &NoteScope) -> Option<Role> {
    match scope {
        NoteScope::Mission(_) => Some(Role::Author),
        NoteScope::Delivery(_) | NoteScope::Project => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub id: QuestionId,
    /// Its scope when it is a mission's. A question stored before DEC-0049 always has one;
    /// none with no delivery either is the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission: Option<MissionId>,
    /// Its scope when it is an delivery's (DEC-0048): never beside a mission. Questions
    /// stored before this field read back with none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<DeliveryId>,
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
    /// What a non-blocking question assumes if nobody answers (DEC-0066).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assumption: Option<String>,
    /// Set when the routed agent passed the question on: it is then the human's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declined: Option<Box<Declined>>,
    /// Where the answer goes, once the question is closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<Destination>,
    /// The assumption that stood until the human contradicted it: `answer` is then theirs.
    /// Its time is when the work went on without an answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded: Option<Box<Answer>>,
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
        "only an agent's question at its own mission can block: a human, the project scope or an delivery has no role to stop"
    )]
    CannotBlock,
    #[error(
        "the triage agent asks only at the project scope, not blocking, not at {scope} (DEC-0114)"
    )]
    TriageScope { scope: String },
    #[error("a question holds both {mission} and {delivery}: it has one scope")]
    TwoScopes {
        mission: MissionId,
        delivery: DeliveryId,
    },
    #[error("only a question that does not block states an assumption: a blocking one waits")]
    BlockingAssumption,
    #[error("an assumption cannot be blank")]
    BlankAssumption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuestionState {
    Open,
    Answered,
    /// Nobody answered past the project's delay, and the work went on with the assumption.
    Assumed,
}

impl QuestionState {
    pub const ALL: [QuestionState; 3] = [
        QuestionState::Open,
        QuestionState::Answered,
        QuestionState::Assumed,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            QuestionState::Open => "open",
            QuestionState::Answered => "answered",
            QuestionState::Assumed => "assumed",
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
        if let (Some(mission), Some(delivery)) = (self.mission, self.delivery) {
            return Err(QuestionError::TwoScopes { mission, delivery });
        }
        if self.blocking && (self.role.is_human() || self.mission.is_none()) {
            return Err(QuestionError::CannotBlock);
        }
        if let Some(assumption) = &self.assumption {
            check_assumption(assumption, self.blocking)?;
        }
        Ok(())
    }

    /// The same question, stating what it assumes if nobody answers.
    pub fn assuming(self, assumption: impl Into<String>) -> Result<Self, QuestionError> {
        let assumption = assumption.into();
        check_assumption(&assumption, self.blocking)?;
        Ok(Self {
            assumption: Some(assumption),
            ..self
        })
    }

    /// Whom it waits on: the routed agent until it answers or declines, then the human.
    /// None once it is closed.
    pub fn route(&self) -> Option<Route> {
        if self.state() != QuestionState::Open {
            return None;
        }
        match (routed_role(&self.scope()), &self.declined) {
            // The human's own question and the author's own go straight to the human.
            (Some(role), None) if !self.role.is_human() && self.role != role => {
                Some(Route::Agent(role))
            }
            (Some(_) | None, _) => Some(Route::Human),
        }
    }

    /// Whether the delay has passed on a question that does not block and states what it
    /// assumes. Counted from when it was asked, which is stored, so a restart changes nothing.
    pub fn assumption_due(&self, delay_days: u32, now: Timestamp) -> bool {
        let delay = u64::from(delay_days).saturating_mul(SECONDS_PER_DAY);
        self.state() == QuestionState::Open
            && !self.blocking
            && self.assumption.is_some()
            && now.as_unix_seconds() >= self.asked_at.as_unix_seconds().saturating_add(delay)
    }

    /// Whether `mission` relied on this question's assumption: it asked it or names it, and
    /// ran from the time it was asked (`last_activity` is the end of its latest session).
    pub fn relied_on_by(
        &self,
        mission: &MissionSnapshot,
        last_activity: Option<Timestamp>,
    ) -> bool {
        let names = self.mission == Some(mission.mission.id)
            || mission.mission.links.contains(&EntityId::Question(self.id));
        names && last_activity.is_some_and(|at| at >= self.asked_at)
    }

    /// The question as a ticket reads it (DEC-0066): in triage while open, done once
    /// answered or assumed.
    pub const fn ticket_status(&self) -> TicketStatus {
        match self.state() {
            QuestionState::Open => TicketStatus::Triage,
            QuestionState::Answered | QuestionState::Assumed => TicketStatus::Done,
        }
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
            delivery: None,
            session: Some(session),
            role,
            text,
            options,
            asked_at,
            answer: None,
            blocking: true,
            links: Vec::new(),
            rule: None,
            assumption: None,
            declined: None,
            destination: None,
            superseded: None,
        })
    }

    /// Any question, as `author` asks it at `scope`, after every check of asking.
    /// `place` is the mission of the author's session and its delivery, which only an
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
        // The triage agent has no session mission to match, so the scope rule would name the
        // wrong cause: the question's own rule says where it may ask.
        if author.role == Role::Triage {
            match scope {
                NoteScope::Project => {}
                NoteScope::Mission(mission) => {
                    return Err(QuestionError::TriageScope {
                        scope: mission.to_string(),
                    });
                }
                NoteScope::Delivery(delivery) => {
                    return Err(QuestionError::TriageScope {
                        scope: delivery.to_string(),
                    });
                }
            }
        } else {
            note::check_scope(&author, place, &scope)?;
        }
        note::check_links(&links)?;
        let (mission, delivery) = match scope {
            NoteScope::Mission(mission) => (Some(mission), None),
            NoteScope::Delivery(delivery) => (None, Some(delivery)),
            NoteScope::Project => (None, None),
        };
        if blocking && (author.role.is_human() || mission.is_none()) {
            return Err(QuestionError::CannotBlock);
        }
        Ok(Self {
            id,
            mission,
            delivery,
            session: author.session,
            role: author.role,
            text,
            options,
            asked_at,
            answer: None,
            blocking,
            links,
            rule: None,
            assumption: None,
            declined: None,
            destination: None,
            superseded: None,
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
            delivery: None,
            session: author.session,
            role: author.role,
            text,
            options: Vec::new(),
            asked_at,
            answer: None,
            blocking: false,
            links,
            rule: Some(proposal.rule.clone()),
            assumption: None,
            declined: None,
            destination: None,
            superseded: None,
        })
    }

    /// Where it was asked: its mission, its delivery, or the project.
    pub fn scope(&self) -> NoteScope {
        match (self.mission, self.delivery) {
            (Some(mission), _) => NoteScope::Mission(mission),
            (None, Some(delivery)) => NoteScope::Delivery(delivery),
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
        match &self.answer {
            Some(Answer {
                by: Answerer::Nobody,
                ..
            }) => QuestionState::Assumed,
            Some(_) => QuestionState::Answered,
            None => QuestionState::Open,
        }
    }

    /// The first line of its text, for a row or an inbox line.
    pub fn first_line(&self) -> &str {
        self.text.lines().next().unwrap_or_default()
    }
}

fn check_assumption(assumption: &str, blocking: bool) -> Result<(), QuestionError> {
    if blocking {
        return Err(QuestionError::BlockingAssumption);
    }
    if assumption.trim().is_empty() {
        return Err(QuestionError::BlankAssumption);
    }
    Ok(())
}

/// An event on a question's ref. Its asking is its creation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionEvent {
    /// The human's answer, closing the question where `destination` says (DEC-0066).
    Answered {
        at: Timestamp,
        text: String,
        destination: Destination,
    },
    /// The routed agent's answer, with the reference it read.
    AnsweredFromRecord {
        at: Timestamp,
        text: String,
        reference: String,
        destination: Destination,
    },
    /// The routed agent cannot answer from the record, and says why.
    Declined { at: Timestamp, reason: String },
    /// Past the delay, nobody answered: the assumption stands. The orchestrator writes it
    /// for the human.
    Assumed { at: Timestamp },
    /// The human's answer to a question that went `assumed`, which replaces the assumption.
    Contradicted { at: Timestamp, text: String },
}

impl Question {
    /// The human's answer replaces an assumption; the assumption stays in `superseded`.
    fn contradict(&self, at: Timestamp, text: &str) -> Result<Self, Refusal> {
        let question = self.id;
        let assumed = match &self.answer {
            Some(answer) if self.state() == QuestionState::Assumed => answer.clone(),
            Some(_) | None => return Err(Refusal::QuestionNotAssumed { question }),
        };
        if text.trim().is_empty() {
            return Err(Refusal::BlankAnswer { question });
        }
        if at < self.asked_at || at < assumed.at {
            return Err(Refusal::AnswerBeforeQuestion {
                question,
                at,
                asked: self.asked_at,
            });
        }
        Ok(Self {
            answer: Some(Answer {
                text: text.to_owned(),
                at,
                by: Answerer::Human,
                reference: None,
            }),
            superseded: Some(Box::new(assumed)),
            ..self.clone()
        })
    }
}

impl Snapshot for Question {
    type Event = QuestionEvent;

    fn apply(&self, event: &QuestionEvent) -> Result<Self, Refusal> {
        let question = self.id;
        // The only event a question that has an answer takes.
        if let QuestionEvent::Contradicted { at, text } = event {
            return self.contradict(*at, text);
        }
        if let Some(answer) = &self.answer {
            return Err(Refusal::QuestionAnswered {
                question,
                at: answer.at,
            });
        }
        let check_time = |at: Timestamp| {
            if at < self.asked_at {
                Err(Refusal::AnswerBeforeQuestion {
                    question,
                    at,
                    asked: self.asked_at,
                })
            } else {
                Ok(())
            }
        };
        let blank = |text: &str| {
            if text.trim().is_empty() {
                Err(Refusal::BlankAnswer { question })
            } else {
                Ok(())
            }
        };
        let mut next = self.clone();
        match event {
            QuestionEvent::Answered {
                at,
                text,
                destination,
            } => {
                blank(text)?;
                check_time(*at)?;
                next.answer = Some(Answer {
                    text: text.clone(),
                    at: *at,
                    by: Answerer::Human,
                    reference: None,
                });
                next.destination = Some(*destination);
            }
            QuestionEvent::AnsweredFromRecord {
                at,
                text,
                reference,
                destination,
            } => {
                if !matches!(self.route(), Some(Route::Agent(_))) {
                    return Err(Refusal::QuestionNotRouted { question });
                }
                blank(text)?;
                if reference.trim().is_empty() {
                    return Err(Refusal::BlankReference { question });
                }
                check_time(*at)?;
                next.answer = Some(Answer {
                    text: text.clone(),
                    at: *at,
                    by: Answerer::Agent,
                    reference: Some(reference.clone()),
                });
                next.destination = Some(*destination);
            }
            QuestionEvent::Declined { at, reason } => {
                let Some(Route::Agent(role)) = self.route() else {
                    return Err(Refusal::QuestionNotRouted { question });
                };
                if reason.trim().is_empty() {
                    return Err(Refusal::BlankReason { question });
                }
                check_time(*at)?;
                next.declined = Some(Box::new(Declined {
                    role,
                    reason: reason.clone(),
                    at: *at,
                }));
            }
            // Taken before the match: the arm keeps the match exhaustive.
            QuestionEvent::Contradicted { .. } => {
                return Err(Refusal::QuestionNotAssumed { question });
            }
            QuestionEvent::Assumed { at } => {
                let Some(assumption) = &self.assumption else {
                    return Err(Refusal::NothingAssumed { question });
                };
                check_time(*at)?;
                next.answer = Some(Answer {
                    text: assumption.clone(),
                    at: *at,
                    by: Answerer::Nobody,
                    reference: None,
                });
                // An assumption holds for the mission that relied on it, not beyond.
                next.destination = Some(Destination::Local);
            }
        }
        Ok(next)
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let question = self.id;
        self.check_stored()
            .map_err(|error| SnapshotIssue::Question { question, error })?;
        if let Some(superseded) = &self.superseded {
            let contradicted = self
                .answer
                .as_ref()
                .is_some_and(|answer| answer.by == Answerer::Human && answer.at >= superseded.at);
            if superseded.by != Answerer::Nobody || !contradicted {
                return Err(SnapshotIssue::QuestionSuperseded { question });
            }
        }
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
