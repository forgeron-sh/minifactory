//! The Note of DEC-0046: anything that fits no other type. It has no property and lives
//! `open` until a reviewer or the human archives it.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::debt::{StatusRecord, is_reviewer_or_human};
use crate::id::{EntityId, MissionId, NoteId};
use crate::note::{NoteAuthor, NoteBase, NoteError, NoteLink, NoteScope};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteStatus {
    Open,
    Archived,
}

impl NoteStatus {
    pub const ALL: [NoteStatus; 2] = [NoteStatus::Open, NoteStatus::Archived];

    pub const fn as_str(self) -> &'static str {
        match self {
            NoteStatus::Open => "open",
            NoteStatus::Archived => "archived",
        }
    }
}

impl fmt::Display for NoteStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: NoteId,
    pub base: NoteBase,
    pub status: NoteStatus,
    pub record: Option<StatusRecord>,
}

impl Note {
    /// A note as its author writes it: open. `session_mission` is the mission of the
    /// author's session, or `None` for the human.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a field the author gives when writing; a parameter struct would only rename them"
    )]
    pub fn write(
        id: NoteId,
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
        base.check_not_linked_to(EntityId::Note(id))?;
        Ok(Self {
            id,
            base,
            status: NoteStatus::Open,
            record: None,
        })
    }

    pub const fn entity(&self) -> EntityId {
        EntityId::Note(self.id)
    }
}

/// An event on a note's ref. Each carries who and when, so the rule of who may move a
/// status is the model's and not a check of the CLI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteEvent {
    Archived { by: Role, at: Timestamp },
    MovedToProject { by: Role, at: Timestamp },
}

impl NoteEvent {
    const fn by_and_at(&self) -> (Role, Timestamp) {
        match self {
            NoteEvent::Archived { by, at } | NoteEvent::MovedToProject { by, at } => (*by, *at),
        }
    }

    /// What the event does, for a refusal: "{role} cannot {action}".
    const fn action(&self) -> &'static str {
        match self {
            NoteEvent::Archived { .. } => "set the status archived",
            NoteEvent::MovedToProject { .. } => "move a note to the project scope",
        }
    }
}

impl Snapshot for Note {
    type Event = NoteEvent;

    fn apply(&self, event: &NoteEvent) -> Result<Self, Refusal> {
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
            NoteEvent::Archived { .. } => {
                match self.status {
                    NoteStatus::Open => {}
                    NoteStatus::Archived => {
                        return Err(Refusal::NoteNotOpen {
                            note,
                            status: self.status.as_str(),
                            event: event.action(),
                        });
                    }
                }
                next.status = NoteStatus::Archived;
                next.record = Some(StatusRecord {
                    by,
                    at,
                    reason: None,
                });
            }
            NoteEvent::MovedToProject { .. } => {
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
            (NoteStatus::Open, None) => Ok(()),
            (NoteStatus::Open, Some(_)) | (NoteStatus::Archived, None) => {
                Err(SnapshotIssue::NoteStatusRecord { note })
            }
            (NoteStatus::Archived, Some(record)) => {
                // No fold records a reason on an archived note.
                if record.reason.is_some() {
                    return Err(SnapshotIssue::NoteStatusRecord { note });
                }
                if !is_reviewer_or_human(record.by) {
                    return Err(SnapshotIssue::NoteRecordRole {
                        note,
                        role: record.by,
                    });
                }
                if record.at < self.base.written_at {
                    return Err(SnapshotIssue::NoteBackwards { note });
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests;
