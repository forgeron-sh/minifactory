//! The ticket of DEC-0065: work to do, in one of six types, on one status line
//! `triage → backlog → planned → in progress → done`, or `won't do` with a reason.
//!
//! `planned`, `in progress` and `done` are never set by hand: they follow the missions
//! that declare the ticket in `closes`. The model only says how (`TicketStatus::following`,
//! `Ticket::follow`); `Stored::refused_for` refuses the event to every role, so only a
//! writer that derives it from a mission's state can append it.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::flow::MissionState;
use crate::id::{DeliveryId, EntityId, MissionId, PitchId, SessionId, TicketId};
use crate::note::{
    Actor, Effort, Evidence, Level, NoteAuthor, NoteBase, NoteError, NoteLink, NoteScope, Priority,
    SessionPlace, Severity, check_line,
};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;
use crate::rule::{Action, Proposal, ProposalError, RuleName};

/// The six types. Question (`QST`) is DEC-0066 and not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketType {
    Bug,
    Incident,
    Risk,
    Debt,
    Task,
    Request,
}

impl TicketType {
    pub const ALL: [TicketType; 6] = [
        TicketType::Bug,
        TicketType::Incident,
        TicketType::Risk,
        TicketType::Debt,
        TicketType::Task,
        TicketType::Request,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            TicketType::Bug => "bug",
            TicketType::Incident => "incident",
            TicketType::Risk => "risk",
            TicketType::Debt => "debt",
            TicketType::Task => "task",
            TicketType::Request => "request",
        }
    }

    /// The prefix DEC-0065 gives the type, and its counter.
    pub const fn prefix(self) -> &'static str {
        match self {
            TicketType::Bug => "DEF",
            TicketType::Incident => "ALR",
            TicketType::Risk => "RSK",
            TicketType::Debt => "DBT",
            TicketType::Task => "TSK",
            TicketType::Request => "REQ",
        }
    }
}

impl fmt::Display for TicketType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The properties of each type, the closed lists of DEC-0046. `priority` is on every
/// ticket and is not here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Properties {
    Bug {
        severity: Severity,
        effort: Effort,
        evidence: Evidence,
        actor: Actor,
    },
    Incident {
        level: Level,
    },
    Risk {
        severity: Severity,
        actor: Actor,
    },
    Debt {
        effort: Effort,
    },
    Task {
        effort: Effort,
    },
    Request,
}

impl Properties {
    pub const fn ticket_type(&self) -> TicketType {
        match self {
            Properties::Bug { .. } => TicketType::Bug,
            Properties::Incident { .. } => TicketType::Incident,
            Properties::Risk { .. } => TicketType::Risk,
            Properties::Debt { .. } => TicketType::Debt,
            Properties::Task { .. } => TicketType::Task,
            Properties::Request => TicketType::Request,
        }
    }
}

/// Where a ticket comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "from", rename_all = "snake_case")]
pub enum Source {
    /// An agent's role and session.
    Agent {
        role: Role,
        session: SessionId,
    },
    /// A review of a mission.
    Review {
        mission: MissionId,
    },
    Human,
    /// A user of the product, through a channel the factory reads.
    User,
    /// A GitHub issue by number; the issue is a view, never the source (DEC-0065).
    GithubIssue {
        number: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    Triage,
    Backlog,
    /// A request a pitch answers (DEC-0072).
    Shaping,
    Planned,
    InProgress,
    Done,
    WontDo,
}

impl TicketStatus {
    pub const ALL: [TicketStatus; 7] = [
        TicketStatus::Triage,
        TicketStatus::Backlog,
        TicketStatus::Shaping,
        TicketStatus::Planned,
        TicketStatus::InProgress,
        TicketStatus::Done,
        TicketStatus::WontDo,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            TicketStatus::Triage => "triage",
            TicketStatus::Backlog => "backlog",
            TicketStatus::Shaping => "shaping",
            TicketStatus::Planned => "planned",
            TicketStatus::InProgress => "in_progress",
            TicketStatus::Done => "done",
            TicketStatus::WontDo => "wont_do",
        }
    }

    /// The status the closing missions' states give a ticket: `done` once one merged,
    /// `in progress` while one runs, `planned` while one is a draft or ready, and back
    /// to the backlog when none is left (all abandoned, or none).
    pub fn following(states: &[MissionState]) -> TicketStatus {
        let (mut done, mut running, mut planned) = (false, false, false);
        for state in states {
            match state {
                MissionState::Done => done = true,
                MissionState::Running
                | MissionState::Checks
                | MissionState::Human
                | MissionState::Review
                | MissionState::Problem
                | MissionState::Held => running = true,
                MissionState::Draft | MissionState::Ready => planned = true,
                // A mission given up closes nothing: the ticket is back to the backlog.
                MissionState::Abandoned => {}
            }
        }
        if done {
            TicketStatus::Done
        } else if running {
            TicketStatus::InProgress
        } else if planned {
            TicketStatus::Planned
        } else {
            TicketStatus::Backlog
        }
    }
}

impl fmt::Display for TicketStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Who may pass the triage gate (DEC-0065, DEC-0074): the human, and the triage agent or the
/// policy once the policy of the gate lets them, which only the server can read.
pub const fn may_pass_triage(role: Role) -> bool {
    role.is_human() || matches!(role, Role::Triage | Role::Policy)
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TicketError {
    #[error(transparent)]
    Note(#[from] NoteError),
    #[error("an agent or human source must be the ticket's author")]
    SourceNotAuthor,
    #[error("a GitHub issue number starts at 1")]
    IssueNumber,
    #[error("the identifier's prefix must be the one of the ticket's type")]
    IdType,
}

/// Who set `won't do`, when, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dismissal {
    pub by: Role,
    pub at: Timestamp,
    pub reason: String,
}

/// What the triage agent advises for a ticket in triage (DEC-0114). It is a line on the
/// ticket, never a move: the gate of DEC-0074 decides whether it passes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "advice", rename_all = "snake_case")]
pub enum Advice {
    /// Move to the backlog with this priority.
    Accept { priority: Priority },
    /// Set aside, with a reason.
    WontDo { reason: String },
    /// Set aside as a duplicate of a ticket of the same type.
    Duplicate { of: TicketId },
}

/// The latest recommendation on a ticket: what, who and when. The time starts the delay of
/// a `veto` policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recommendation {
    pub advice: Advice,
    pub by: Role,
    pub at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ticket {
    pub id: TicketId,
    pub base: NoteBase,
    pub priority: Priority,
    pub source: Source,
    pub properties: Properties,
    pub status: TicketStatus,
    /// Set exactly when the status is `won't do`.
    pub dismissal: Option<Dismissal>,
    /// The mission that last moved the status.
    pub followed: Option<MissionId>,
    /// The rule of DEC-0050 that raised it, for an incident a rule wrote: a rule does not
    /// count its own output.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<RuleName>,
    /// The triage agent's latest advice, while the ticket is in triage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommendation: Option<Recommendation>,
    /// The advice the human refused, so the agent does not make it again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refused: Vec<Advice>,
    /// The ticket a `won't do` ticket duplicates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicate_of: Option<TicketId>,
}

impl Ticket {
    /// A ticket as its author writes it. It starts in the backlog when the human writes it
    /// and in triage when an agent, a user or an issue does (DEC-0065).
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a field the author gives when writing; a parameter struct would only rename them"
    )]
    pub fn write(
        id: TicketId,
        title: impl Into<String>,
        body: impl Into<String>,
        scope: NoteScope,
        author: NoteAuthor,
        place: Option<SessionPlace>,
        links: Vec<NoteLink>,
        priority: Priority,
        source: Source,
        properties: Properties,
        written_at: Timestamp,
    ) -> Result<Self, TicketError> {
        let base = NoteBase::new(title, body, scope, author, place, links, written_at)?;
        let ticket = Self {
            id,
            base,
            priority,
            source,
            properties,
            status: TicketStatus::Triage,
            dismissal: None,
            followed: None,
            rule: None,
            recommendation: None,
            refused: Vec::new(),
            duplicate_of: None,
        };
        ticket.check_content()?;
        Ok(Self {
            status: ticket.first_status(),
            ..ticket
        })
    }

    pub const fn entity(&self) -> EntityId {
        EntityId::Ticket(self.id)
    }

    /// The incident a rule of DEC-0050 raises: at the project scope whatever the author's
    /// role, since the rule, a file of the repository, decides and not the role. It starts
    /// in triage like what any agent writes, or in the backlog when the human runs the rule.
    pub fn raise_by_rule(
        id: TicketId,
        proposal: &Proposal,
        author: NoteAuthor,
        written_at: Timestamp,
    ) -> Result<Self, ProposalError> {
        // Any other action is refused, so a new one needs no answer here.
        let Action::Alert { level, .. } = &proposal.action else {
            return Err(proposal.wrong_action("alert"));
        };
        let source = match (author.role.is_human(), author.session) {
            (true, _) => Source::Human,
            (false, Some(session)) => Source::Agent {
                role: author.role,
                session,
            },
            (false, None) => return Err(TicketError::SourceNotAuthor.into()),
        };
        let mut ticket = Self::write(
            id,
            proposal.title.clone(),
            proposal.body.clone(),
            NoteScope::Project,
            author,
            None,
            proposal.links(),
            Priority::High,
            source,
            Properties::Incident { level: *level },
            written_at,
        )?;
        ticket.rule = Some(proposal.rule.clone());
        ticket.status = ticket.first_status();
        Ok(ticket)
    }

    pub const fn ticket_type(&self) -> TicketType {
        self.properties.ticket_type()
    }

    /// Backlog for what the human wrote, triage for the rest, and for what a rule proposed
    /// whoever ran it: a rule decides nothing (DEC-0050), the human accepts it.
    pub(crate) fn first_status(&self) -> TicketStatus {
        match (self.source, self.base.author.role.is_human()) {
            _ if self.rule.is_some() => TicketStatus::Triage,
            (Source::Human, true) => TicketStatus::Backlog,
            (
                Source::Human
                | Source::Agent { .. }
                | Source::Review { .. }
                | Source::User
                | Source::GithubIssue { .. },
                _,
            ) => TicketStatus::Triage,
        }
    }

    /// A duplicate is of another ticket of the same type: the triage agent merges nothing
    /// across types (DEC-0114).
    fn check_duplicate(&self, of: TicketId) -> Result<(), Refusal> {
        let why = if of == self.id {
            "a ticket cannot duplicate itself"
        } else if of.ticket_type() != self.ticket_type() {
            "a duplicate is of a ticket of the same type"
        } else {
            return Ok(());
        };
        Err(Refusal::TicketAdvice {
            note: self.entity(),
            why,
        })
    }

    fn check_content(&self) -> Result<(), TicketError> {
        if self.id.ticket_type() != self.properties.ticket_type() {
            return Err(TicketError::IdType);
        }
        self.base.check_content()?;
        self.base.check_not_linked_to(self.entity())?;
        if self.ticket_type() == TicketType::Incident {
            self.base.check_entity_link(self.entity())?;
        }
        let author = self.base.author;
        match self.source {
            Source::Human if !author.role.is_human() => Err(TicketError::SourceNotAuthor),
            Source::Agent { role, session }
                if author.role != role || author.session != Some(session) =>
            {
                Err(TicketError::SourceNotAuthor)
            }
            Source::GithubIssue { number: 0 } => Err(TicketError::IssueNumber),
            Source::Human
            | Source::Agent { .. }
            | Source::Review { .. }
            | Source::User
            | Source::GithubIssue { .. } => Ok(()),
        }
    }

    /// The event that brings the ticket to what the closing missions' `states` say, or
    /// `None` when it is already there or its status does not follow missions: triage,
    /// shaping, `won't do` and `done` stay as they are.
    pub fn follow(
        &self,
        mission: MissionId,
        states: &[MissionState],
        at: Timestamp,
    ) -> Option<TicketEvent> {
        let follows = match self.status {
            TicketStatus::Backlog | TicketStatus::Planned | TicketStatus::InProgress => true,
            TicketStatus::Triage
            | TicketStatus::Shaping
            | TicketStatus::Done
            | TicketStatus::WontDo => false,
        };
        let to = TicketStatus::following(states);
        (follows && to != self.status).then_some(TicketEvent::Followed { mission, to, at })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketEvent {
    /// `triage → backlog`, a gate (DEC-0065).
    Accepted { by: Role, at: Timestamp },
    /// `triage` or `backlog` → `won't do`, with a reason.
    WontDo {
        by: Role,
        at: Timestamp,
        reason: String,
    },
    /// The status the missions that close the ticket give it. `mission` is the one that
    /// moved it.
    Followed {
        mission: MissionId,
        to: TicketStatus,
        at: Timestamp,
    },
    /// `backlog → shaping`: a pitch took the request on (DEC-0072).
    Shaping { pitch: PitchId, at: Timestamp },
    /// `shaping → backlog`: the pitch that took the request on was dropped.
    Unshaped { pitch: PitchId, at: Timestamp },
    /// `shaping → planned`: the bet on the pitch created or extended `delivery`.
    Bet {
        pitch: PitchId,
        delivery: DeliveryId,
        at: Timestamp,
    },
    /// The triage agent's advice for a ticket in triage; the latest one stands.
    Recommended {
        by: Role,
        at: Timestamp,
        advice: Advice,
    },
    /// The human refuses the recommendation: it is cleared and remembered, so the agent
    /// does not make it again.
    Refused { by: Role, at: Timestamp },
    /// `triage` or `backlog` → `won't do` as a duplicate of another ticket.
    Duplicated {
        by: Role,
        at: Timestamp,
        of: TicketId,
    },
}

impl TicketEvent {
    const fn at(&self) -> Timestamp {
        match self {
            TicketEvent::Accepted { at, .. }
            | TicketEvent::WontDo { at, .. }
            | TicketEvent::Followed { at, .. }
            | TicketEvent::Shaping { at, .. }
            | TicketEvent::Unshaped { at, .. }
            | TicketEvent::Bet { at, .. }
            | TicketEvent::Recommended { at, .. }
            | TicketEvent::Refused { at, .. }
            | TicketEvent::Duplicated { at, .. } => *at,
        }
    }

    const fn action(&self) -> &'static str {
        match self {
            TicketEvent::Accepted { .. } => "accept a ticket out of triage",
            TicketEvent::WontDo { .. } => "set a ticket to won't do",
            TicketEvent::Followed { .. } => "move a ticket along its missions",
            TicketEvent::Shaping { .. } => "move a ticket into shaping",
            TicketEvent::Unshaped { .. } => "move a ticket out of a dropped pitch",
            TicketEvent::Bet { .. } => "move a ticket along the bet on its pitch",
            TicketEvent::Recommended { .. } => "recommend on a ticket",
            TicketEvent::Refused { .. } => "refuse a recommendation",
            TicketEvent::Duplicated { .. } => "set a ticket aside as a duplicate",
        }
    }
}

impl Snapshot for Ticket {
    type Event = TicketEvent;

    fn apply(&self, event: &TicketEvent) -> Result<Self, Refusal> {
        let note = self.entity();
        let at = event.at();
        if at < self.base.written_at {
            return Err(Refusal::NoteBackwards {
                note,
                at,
                written: self.base.written_at,
            });
        }
        let out_of_order = |got: TicketStatus| Refusal::MoveOutOfOrder {
            entity: note,
            status: self.status.as_str(),
            got: got.as_str(),
        };
        let mut next = self.clone();
        match event {
            TicketEvent::Accepted { by, .. } => {
                // The triage agent and the policy pass it once the gate's policy says so (DEC-0074).
                if !may_pass_triage(*by) {
                    return Err(Refusal::NoteRole {
                        note,
                        role: *by,
                        event: event.action(),
                    });
                }
                if self.status != TicketStatus::Triage {
                    return Err(out_of_order(TicketStatus::Backlog));
                }
                // The policy or the agent passing a recommended accept takes its priority: the
                // human's own accept keeps the one the ticket has.
                if let (
                    false,
                    Some(Recommendation {
                        advice: Advice::Accept { priority },
                        ..
                    }),
                ) = (by.is_human(), &self.recommendation)
                {
                    next.priority = *priority;
                }
                next.recommendation = None;
                next.status = TicketStatus::Backlog;
            }
            TicketEvent::WontDo { by, reason, .. } => {
                if !may_pass_triage(*by) {
                    return Err(Refusal::NoteRole {
                        note,
                        role: *by,
                        event: event.action(),
                    });
                }
                match self.status {
                    TicketStatus::Triage | TicketStatus::Backlog => {}
                    TicketStatus::Shaping
                    | TicketStatus::Planned
                    | TicketStatus::InProgress
                    | TicketStatus::Done
                    | TicketStatus::WontDo => return Err(out_of_order(TicketStatus::WontDo)),
                }
                check_line("reason", reason)
                    .map_err(|error| Refusal::NoteReason { note, error })?;
                next.status = TicketStatus::WontDo;
                next.recommendation = None;
                next.dismissal = Some(Dismissal {
                    by: *by,
                    at,
                    reason: reason.clone(),
                });
            }
            TicketEvent::Duplicated { by, of, .. } => {
                if !may_pass_triage(*by) {
                    return Err(Refusal::NoteRole {
                        note,
                        role: *by,
                        event: event.action(),
                    });
                }
                match self.status {
                    TicketStatus::Triage | TicketStatus::Backlog => {}
                    TicketStatus::Shaping
                    | TicketStatus::Planned
                    | TicketStatus::InProgress
                    | TicketStatus::Done
                    | TicketStatus::WontDo => return Err(out_of_order(TicketStatus::WontDo)),
                }
                self.check_duplicate(*of)?;
                next.status = TicketStatus::WontDo;
                next.recommendation = None;
                next.duplicate_of = Some(*of);
                next.dismissal = Some(Dismissal {
                    by: *by,
                    at,
                    reason: format!("duplicate of {of}"),
                });
            }
            TicketEvent::Refused { by, .. } => {
                if !by.is_human() {
                    return Err(Refusal::NoteRole {
                        note,
                        role: *by,
                        event: event.action(),
                    });
                }
                let Some(recommendation) = next.recommendation.take() else {
                    return Err(Refusal::TicketAdvice {
                        note,
                        why: "there is no recommendation to refuse",
                    });
                };
                next.refused.push(recommendation.advice);
            }
            TicketEvent::Recommended { by, advice, .. } => {
                if *by != Role::Triage {
                    return Err(Refusal::NoteRole {
                        note,
                        role: *by,
                        event: event.action(),
                    });
                }
                if self.status != TicketStatus::Triage {
                    return Err(Refusal::NoteNotIn {
                        note,
                        status: self.status.as_str(),
                        event: event.action(),
                        required: TicketStatus::Triage.as_str(),
                    });
                }
                match advice {
                    Advice::Accept { .. } => {}
                    Advice::WontDo { reason } => check_line("reason", reason)
                        .map_err(|error| Refusal::NoteReason { note, error })?,
                    Advice::Duplicate { of } => self.check_duplicate(*of)?,
                }
                if self.refused.contains(advice) {
                    return Err(Refusal::TicketAdvice {
                        note,
                        why: "the human refused this recommendation and it is not made again",
                    });
                }
                next.recommendation = Some(Recommendation {
                    advice: advice.clone(),
                    by: *by,
                    at,
                });
            }
            TicketEvent::Followed { mission, to, .. } => {
                let follows = match self.status {
                    TicketStatus::Backlog | TicketStatus::Planned | TicketStatus::InProgress => {
                        true
                    }
                    TicketStatus::Triage
                    | TicketStatus::Shaping
                    | TicketStatus::Done
                    | TicketStatus::WontDo => false,
                };
                let reachable = match to {
                    TicketStatus::Backlog
                    | TicketStatus::Planned
                    | TicketStatus::InProgress
                    | TicketStatus::Done => true,
                    TicketStatus::Triage | TicketStatus::Shaping | TicketStatus::WontDo => false,
                };
                let allowed = follows && reachable && self.status != *to;
                if !allowed {
                    return Err(out_of_order(*to));
                }
                next.status = *to;
                next.followed = Some(*mission);
            }
            TicketEvent::Shaping { .. } => {
                if self.status != TicketStatus::Backlog {
                    return Err(out_of_order(TicketStatus::Shaping));
                }
                next.status = TicketStatus::Shaping;
            }
            TicketEvent::Unshaped { .. } => {
                if self.status != TicketStatus::Shaping {
                    return Err(out_of_order(TicketStatus::Backlog));
                }
                next.status = TicketStatus::Backlog;
            }
            TicketEvent::Bet { .. } => {
                if self.status != TicketStatus::Shaping {
                    return Err(out_of_order(TicketStatus::Planned));
                }
                next.status = TicketStatus::Planned;
            }
        }
        Ok(next)
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let note = self.entity();
        self.check_content().map_err(|error| match error {
            TicketError::Note(error) => SnapshotIssue::Note { note, error },
            TicketError::SourceNotAuthor | TicketError::IssueNumber | TicketError::IdType => {
                SnapshotIssue::TicketSource {
                    ticket: note,
                    error,
                }
            }
        })?;
        match (self.status, &self.dismissal) {
            (TicketStatus::WontDo, Some(dismissal)) => {
                if !may_pass_triage(dismissal.by) {
                    return Err(SnapshotIssue::NoteRecordRole {
                        note,
                        role: dismissal.by,
                    });
                }
                if dismissal.at < self.base.written_at {
                    return Err(SnapshotIssue::NoteBackwards { note });
                }
                check_line("reason", &dismissal.reason)
                    .map_err(|error| SnapshotIssue::Note { note, error })
            }
            (TicketStatus::WontDo, None) => Err(SnapshotIssue::NoteNoReason { note }),
            (
                TicketStatus::Triage
                | TicketStatus::Backlog
                | TicketStatus::Shaping
                | TicketStatus::Planned
                | TicketStatus::InProgress
                | TicketStatus::Done,
                Some(_),
            ) => Err(SnapshotIssue::NoteStatusRecord { note }),
            (
                TicketStatus::Triage
                | TicketStatus::Backlog
                | TicketStatus::Shaping
                | TicketStatus::Planned
                | TicketStatus::InProgress
                | TicketStatus::Done,
                None,
            ) => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
