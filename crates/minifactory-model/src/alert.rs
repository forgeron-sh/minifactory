//! The Alert of DEC-0046: something critical, pointing at other entities. Anyone writes
//! one; `acknowledged` and then `closed` are human gates (DEC-0010), in that order only.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::debt::StatusRecord;
use crate::id::{AlertId, EntityId};
use crate::note::{Level, NoteAuthor, NoteBase, NoteError, NoteLink, NoteScope, SessionPlace};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;
use crate::rule::{Action, Proposal, ProposalError, RuleName};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertStatus {
    Raised,
    Acknowledged,
    Closed,
}

impl AlertStatus {
    pub const ALL: [AlertStatus; 3] = [
        AlertStatus::Raised,
        AlertStatus::Acknowledged,
        AlertStatus::Closed,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            AlertStatus::Raised => "raised",
            AlertStatus::Acknowledged => "acknowledged",
            AlertStatus::Closed => "closed",
        }
    }
}

impl fmt::Display for AlertStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// `level` is required: no old note is imported as an alert (DEC-0046), so no stored
/// alert has an empty one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alert {
    pub id: AlertId,
    pub base: NoteBase,
    pub status: AlertStatus,
    pub level: Level,
    pub acknowledged: Option<StatusRecord>,
    pub closed: Option<StatusRecord>,
    /// The rule of DEC-0050 that raised it. An alert written before rules has none, and
    /// its snapshot does not write the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<RuleName>,
}

impl Alert {
    /// An alert as its author raises it: `raised`, linking at least one entity.
    /// `place` is the mission of the author's session, or `None` for the human.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a field the author gives when writing; a parameter struct would only rename them"
    )]
    pub fn write(
        id: AlertId,
        title: impl Into<String>,
        body: impl Into<String>,
        scope: NoteScope,
        author: NoteAuthor,
        place: Option<SessionPlace>,
        links: Vec<NoteLink>,
        level: Level,
        written_at: Timestamp,
    ) -> Result<Self, NoteError> {
        let base = NoteBase::new(title, body, scope, author, place, links, written_at)?;
        let note = EntityId::Alert(id);
        base.check_not_linked_to(note)?;
        base.check_entity_link(note)?;
        Ok(Self {
            id,
            base,
            status: AlertStatus::Raised,
            level,
            acknowledged: None,
            closed: None,
            rule: None,
        })
    }

    pub const fn entity(&self) -> EntityId {
        EntityId::Alert(self.id)
    }

    /// The alert a rule of DEC-0050 proposes: `raised` at the rule's level, at the project
    /// scope whatever the author's role, since the rule, a file of the repository, decides
    /// and not the role. It checks the content and the author, not the scope rule.
    pub fn raise_by_rule(
        id: AlertId,
        proposal: &Proposal,
        author: NoteAuthor,
        written_at: Timestamp,
    ) -> Result<Self, ProposalError> {
        // Any other action is refused, so a new one needs no answer here.
        let Action::Alert { level, .. } = &proposal.action else {
            return Err(proposal.wrong_action("alert"));
        };
        let base = NoteBase {
            title: proposal.title.clone(),
            body: proposal.body.clone(),
            scope: NoteScope::Project,
            author,
            links: proposal.links(),
            written_at,
        };
        base.check_content()?;
        let note = EntityId::Alert(id);
        base.check_not_linked_to(note)?;
        base.check_entity_link(note)?;
        Ok(Self {
            id,
            base,
            status: AlertStatus::Raised,
            level: *level,
            acknowledged: None,
            closed: None,
            rule: Some(proposal.rule.clone()),
        })
    }
}

/// An event on an alert's ref. Each carries who and when, so the rule of who may move a
/// status is the model's and not a check of the CLI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertEvent {
    /// The human's gate (DEC-0010): no agent role sets it.
    Acknowledged {
        by: Role,
        at: Timestamp,
    },
    /// The human's gate (DEC-0010), after the acknowledgment.
    Closed {
        by: Role,
        at: Timestamp,
    },
    MovedToProject {
        by: Role,
        at: Timestamp,
    },
}

impl AlertEvent {
    const fn by_and_at(&self) -> (Role, Timestamp) {
        match self {
            AlertEvent::Acknowledged { by, at }
            | AlertEvent::Closed { by, at }
            | AlertEvent::MovedToProject { by, at } => (*by, *at),
        }
    }

    /// What the event does, for a refusal: "{role} cannot {action}".
    const fn action(&self) -> &'static str {
        match self {
            AlertEvent::Acknowledged { .. } => "set the status acknowledged",
            AlertEvent::Closed { .. } => "set the status closed",
            AlertEvent::MovedToProject { .. } => "move a note to the project scope",
        }
    }
}

impl Alert {
    /// Acknowledging needs a raised alert, closing an acknowledged one.
    fn require(&self, required: AlertStatus, event: &AlertEvent) -> Result<(), Refusal> {
        if self.status == required {
            Ok(())
        } else {
            Err(Refusal::NoteNotIn {
                note: self.entity(),
                status: self.status.as_str(),
                event: event.action(),
                required: required.as_str(),
            })
        }
    }
}

impl Snapshot for Alert {
    type Event = AlertEvent;

    fn apply(&self, event: &AlertEvent) -> Result<Self, Refusal> {
        let note = self.entity();
        let (by, at) = event.by_and_at();
        if at < self.base.written_at {
            return Err(Refusal::NoteBackwards {
                note,
                at,
                written: self.base.written_at,
            });
        }
        let allowed = match event {
            AlertEvent::Acknowledged { .. } | AlertEvent::Closed { .. } => by.is_human(),
            AlertEvent::MovedToProject { .. } => crate::debt::is_reviewer_or_human(by),
        };
        if !allowed {
            return Err(Refusal::NoteRole {
                note,
                role: by,
                event: event.action(),
            });
        }
        let mut next = self.clone();
        let record = StatusRecord {
            by,
            at,
            reason: None,
        };
        match event {
            AlertEvent::Acknowledged { .. } => {
                self.require(AlertStatus::Raised, event)?;
                next.status = AlertStatus::Acknowledged;
                next.acknowledged = Some(record);
            }
            AlertEvent::Closed { .. } => {
                self.require(AlertStatus::Acknowledged, event)?;
                if let Some(acknowledged) = &self.acknowledged
                    && at < acknowledged.at
                {
                    return Err(Refusal::NoteClosedBeforeAcknowledged {
                        note,
                        at,
                        acknowledged: acknowledged.at,
                    });
                }
                next.status = AlertStatus::Closed;
                next.closed = Some(record);
            }
            AlertEvent::MovedToProject { .. } => {
                if self.base.scope == NoteScope::Project {
                    return Err(Refusal::NoteAlreadyProject { note });
                }
                next.base.scope = NoteScope::Project;
            }
        }
        Ok(next)
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let note = self.entity();
        let issue = |error| SnapshotIssue::Note { note, error };
        self.base.check_content().map_err(issue)?;
        self.base.check_not_linked_to(note).map_err(issue)?;
        self.base.check_entity_link(note).map_err(issue)?;
        let (acknowledged, closed) = match (self.status, &self.acknowledged, &self.closed) {
            (AlertStatus::Raised, None, None) => return Ok(()),
            (AlertStatus::Acknowledged, Some(acknowledged), None) => (acknowledged, None),
            (AlertStatus::Closed, Some(acknowledged), Some(closed)) => (acknowledged, Some(closed)),
            (AlertStatus::Raised | AlertStatus::Acknowledged | AlertStatus::Closed, _, _) => {
                return Err(SnapshotIssue::NoteStatusRecord { note });
            }
        };
        let gates = [
            (AlertStatus::Acknowledged, Some(acknowledged)),
            (AlertStatus::Closed, closed),
        ];
        for (status, record) in gates {
            let Some(record) = record else { continue };
            if record.reason.is_some() {
                return Err(SnapshotIssue::NoteStatusRecord { note });
            }
            if !record.by.is_human() {
                return Err(SnapshotIssue::NoteGateRole {
                    note,
                    role: record.by,
                    status: status.as_str(),
                });
            }
            if record.at < self.base.written_at {
                return Err(SnapshotIssue::NoteBackwards { note });
            }
        }
        match closed {
            Some(closed) if closed.at < acknowledged.at => {
                Err(SnapshotIssue::NoteClosedBeforeAcknowledged { note })
            }
            Some(_) | None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
