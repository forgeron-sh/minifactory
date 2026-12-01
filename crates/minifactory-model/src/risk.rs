//! The Risk note of DEC-0046: something that may go wrong. It lives `open`; a reviewer or
//! the human sets it `mitigated` or `obsolete`, and only the human sets it `accepted`,
//! because accepting a risk is a gate (DEC-0010). A risk has no fix claim.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::debt::{StatusRecord, is_reviewer_or_human};
use crate::id::{EntityId, MissionId, RiskId};
use crate::note::{
    Actor, NoteAuthor, NoteBase, NoteError, NoteLink, NoteScope, Severity, check_line,
};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskStatus {
    Open,
    Mitigated,
    Accepted,
    Obsolete,
}

impl RiskStatus {
    pub const ALL: [RiskStatus; 4] = [
        RiskStatus::Open,
        RiskStatus::Mitigated,
        RiskStatus::Accepted,
        RiskStatus::Obsolete,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            RiskStatus::Open => "open",
            RiskStatus::Mitigated => "mitigated",
            RiskStatus::Accepted => "accepted",
            RiskStatus::Obsolete => "obsolete",
        }
    }
}

impl fmt::Display for RiskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// `severity` and `actor` are empty on an imported risk (DEC-0046), so a stored risk may
/// lack them; writing one requires both.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Risk {
    pub id: RiskId,
    pub base: NoteBase,
    pub status: RiskStatus,
    pub severity: Option<Severity>,
    pub actor: Option<Actor>,
    pub record: Option<StatusRecord>,
}

impl Risk {
    /// A risk as its author writes it: open. `session_mission` is the mission of the
    /// author's session, or `None` for the human.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a field the author gives when writing; a parameter struct would only rename them"
    )]
    pub fn write(
        id: RiskId,
        title: impl Into<String>,
        body: impl Into<String>,
        scope: NoteScope,
        author: NoteAuthor,
        session_mission: Option<MissionId>,
        links: Vec<NoteLink>,
        severity: Severity,
        actor: Actor,
        written_at: Timestamp,
    ) -> Result<Self, NoteError> {
        let base = NoteBase::new(
            title,
            body,
            scope,
            author,
            session_mission,
            links,
            written_at,
        )?;
        base.check_not_linked_to(EntityId::Risk(id))?;
        Ok(Self {
            id,
            base,
            status: RiskStatus::Open,
            severity: Some(severity),
            actor: Some(actor),
            record: None,
        })
    }

    pub const fn entity(&self) -> EntityId {
        EntityId::Risk(self.id)
    }
}

/// An event on a risk's ref. Each carries who and when, so the rule of who may move a
/// status is the model's and not a check of the CLI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskEvent {
    Mitigated {
        by: Role,
        at: Timestamp,
    },
    /// The human's gate (DEC-0010): no agent role sets it.
    Accepted {
        by: Role,
        at: Timestamp,
    },
    Obsoleted {
        by: Role,
        at: Timestamp,
        reason: String,
    },
    MovedToProject {
        by: Role,
        at: Timestamp,
    },
}

impl RiskEvent {
    const fn by_and_at(&self) -> (Role, Timestamp) {
        match self {
            RiskEvent::Mitigated { by, at }
            | RiskEvent::Accepted { by, at }
            | RiskEvent::Obsoleted { by, at, .. }
            | RiskEvent::MovedToProject { by, at } => (*by, *at),
        }
    }

    /// What the event does, for a refusal: "{role} cannot {action}".
    const fn action(&self) -> &'static str {
        match self {
            RiskEvent::Mitigated { .. } => "set the status mitigated",
            RiskEvent::Accepted { .. } => "set the status accepted",
            RiskEvent::Obsoleted { .. } => "set the status obsolete",
            RiskEvent::MovedToProject { .. } => "move a note to the project scope",
        }
    }
}

impl Risk {
    /// Mitigating, accepting and making obsolete are for an open risk only.
    fn require_open(&self, event: &RiskEvent) -> Result<(), Refusal> {
        match self.status {
            RiskStatus::Open => Ok(()),
            RiskStatus::Mitigated | RiskStatus::Accepted | RiskStatus::Obsolete => {
                Err(Refusal::NoteNotOpen {
                    note: self.entity(),
                    status: self.status.as_str(),
                    event: event.action(),
                })
            }
        }
    }
}

impl Snapshot for Risk {
    type Event = RiskEvent;

    fn apply(&self, event: &RiskEvent) -> Result<Self, Refusal> {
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
            RiskEvent::Accepted { .. } => by.is_human(),
            RiskEvent::Mitigated { .. }
            | RiskEvent::Obsoleted { .. }
            | RiskEvent::MovedToProject { .. } => is_reviewer_or_human(by),
        };
        if !allowed {
            return Err(Refusal::NoteRole {
                note,
                role: by,
                event: event.action(),
            });
        }
        let mut next = self.clone();
        match event {
            RiskEvent::Mitigated { .. } => {
                self.require_open(event)?;
                next.status = RiskStatus::Mitigated;
                next.record = Some(StatusRecord {
                    by,
                    at,
                    reason: None,
                });
            }
            RiskEvent::Accepted { .. } => {
                self.require_open(event)?;
                next.status = RiskStatus::Accepted;
                next.record = Some(StatusRecord {
                    by,
                    at,
                    reason: None,
                });
            }
            RiskEvent::Obsoleted { reason, .. } => {
                self.require_open(event)?;
                check_line("reason", reason)
                    .map_err(|error| Refusal::NoteReason { note, error })?;
                next.status = RiskStatus::Obsolete;
                next.record = Some(StatusRecord {
                    by,
                    at,
                    reason: Some(reason.clone()),
                });
            }
            RiskEvent::MovedToProject { .. } => {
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
        if self.base.scope == NoteScope::Initiative {
            return Err(issue(NoteError::InitiativeScope));
        }
        self.base.check_not_linked_to(note).map_err(issue)?;
        let check_time = |record: &StatusRecord| {
            if record.at < self.base.written_at {
                Err(SnapshotIssue::NoteBackwards { note })
            } else {
                Ok(())
            }
        };
        // A mitigated or obsolete risk is set by a reviewer or the human.
        let check_reviewed = |record: &StatusRecord| {
            if !is_reviewer_or_human(record.by) {
                return Err(SnapshotIssue::NoteRecordRole {
                    note,
                    role: record.by,
                });
            }
            check_time(record)
        };
        match (self.status, &self.record) {
            (RiskStatus::Open, None) => Ok(()),
            (RiskStatus::Open, Some(_))
            | (RiskStatus::Mitigated | RiskStatus::Accepted | RiskStatus::Obsolete, None) => {
                Err(SnapshotIssue::NoteStatusRecord { note })
            }
            // Only an obsolete risk has a reason: no fold records one on another status.
            (RiskStatus::Mitigated, Some(record)) => {
                check_reviewed(record)?;
                match record.reason {
                    None => Ok(()),
                    Some(_) => Err(SnapshotIssue::NoteStatusRecord { note }),
                }
            }
            (RiskStatus::Accepted, Some(record)) => {
                if !record.by.is_human() {
                    return Err(SnapshotIssue::NoteGateRole {
                        note,
                        role: record.by,
                        status: RiskStatus::Accepted.as_str(),
                    });
                }
                check_time(record)?;
                match record.reason {
                    None => Ok(()),
                    Some(_) => Err(SnapshotIssue::NoteStatusRecord { note }),
                }
            }
            (RiskStatus::Obsolete, Some(record)) => {
                check_reviewed(record)?;
                match &record.reason {
                    Some(reason) => check_line("reason", reason).map_err(issue),
                    None => Err(SnapshotIssue::NoteNoReason { note }),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
