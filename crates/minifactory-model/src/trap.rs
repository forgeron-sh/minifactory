//! The Trap of DEC-0046: a lesson the next agent must know. It has no property and lives
//! `active` until a reviewer or the human makes it obsolete, with a reason.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::debt::{StatusRecord, is_reviewer_or_human};
use crate::id::{EntityId, MissionId, TrapId};
use crate::note::{NoteAuthor, NoteBase, NoteError, NoteLink, NoteScope, check_line};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrapStatus {
    Active,
    Obsolete,
}

impl TrapStatus {
    pub const ALL: [TrapStatus; 2] = [TrapStatus::Active, TrapStatus::Obsolete];

    pub const fn as_str(self) -> &'static str {
        match self {
            TrapStatus::Active => "active",
            TrapStatus::Obsolete => "obsolete",
        }
    }
}

impl fmt::Display for TrapStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trap {
    pub id: TrapId,
    pub base: NoteBase,
    pub status: TrapStatus,
    pub record: Option<StatusRecord>,
}

impl Trap {
    /// A trap as its author writes it: active. `session_mission` is the mission of the
    /// author's session, or `None` for the human.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a field the author gives when writing; a parameter struct would only rename them"
    )]
    pub fn write(
        id: TrapId,
        title: impl Into<String>,
        body: impl Into<String>,
        scope: NoteScope,
        author: NoteAuthor,
        session_mission: Option<MissionId>,
        links: Vec<NoteLink>,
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
        base.check_not_linked_to(EntityId::Trap(id))?;
        Ok(Self {
            id,
            base,
            status: TrapStatus::Active,
            record: None,
        })
    }

    pub const fn entity(&self) -> EntityId {
        EntityId::Trap(self.id)
    }
}

/// An event on a trap's ref. Each carries who and when, so the rule of who may move a
/// status is the model's and not a check of the CLI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrapEvent {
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

impl TrapEvent {
    const fn by_and_at(&self) -> (Role, Timestamp) {
        match self {
            TrapEvent::Obsoleted { by, at, .. } | TrapEvent::MovedToProject { by, at } => {
                (*by, *at)
            }
        }
    }

    /// What the event does, for a refusal: "{role} cannot {action}".
    const fn action(&self) -> &'static str {
        match self {
            TrapEvent::Obsoleted { .. } => "set the status obsolete",
            TrapEvent::MovedToProject { .. } => "move a note to the project scope",
        }
    }
}

impl Snapshot for Trap {
    type Event = TrapEvent;

    fn apply(&self, event: &TrapEvent) -> Result<Self, Refusal> {
        let note = self.entity();
        let (by, at) = event.by_and_at();
        if at < self.base.written_at {
            return Err(Refusal::NoteBackwards {
                note,
                at,
                written: self.base.written_at,
            });
        }
        if !is_reviewer_or_human(by) {
            return Err(Refusal::NoteRole {
                note,
                role: by,
                event: event.action(),
            });
        }
        let mut next = self.clone();
        match event {
            TrapEvent::Obsoleted { reason, .. } => {
                match self.status {
                    TrapStatus::Active => {}
                    TrapStatus::Obsolete => {
                        return Err(Refusal::NoteNotIn {
                            note,
                            status: self.status.as_str(),
                            event: event.action(),
                            required: TrapStatus::Active.as_str(),
                        });
                    }
                }
                check_line("reason", reason)
                    .map_err(|error| Refusal::NoteReason { note, error })?;
                next.status = TrapStatus::Obsolete;
                next.record = Some(StatusRecord {
                    by,
                    at,
                    reason: Some(reason.clone()),
                });
            }
            TrapEvent::MovedToProject { .. } => {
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
        match (self.status, &self.record) {
            (TrapStatus::Active, None) => Ok(()),
            (TrapStatus::Active, Some(_)) | (TrapStatus::Obsolete, None) => {
                Err(SnapshotIssue::NoteStatusRecord { note })
            }
            (TrapStatus::Obsolete, Some(record)) => {
                if !is_reviewer_or_human(record.by) {
                    return Err(SnapshotIssue::NoteRecordRole {
                        note,
                        role: record.by,
                    });
                }
                if record.at < self.base.written_at {
                    return Err(SnapshotIssue::NoteBackwards { note });
                }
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
