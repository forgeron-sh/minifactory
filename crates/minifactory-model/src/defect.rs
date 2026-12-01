//! The Defect note of DEC-0046: a flaw in the product that someone saw. It lives `open`, then a
//! reviewer or the human sets it `fixed` or `obsolete`; a coder or a fixer can only claim
//! a fix. Its life cycle is that of a debt, written over its own types.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::debt::{FixClaim, StatusRecord, is_claim_link, is_reviewer_or_human};
use crate::id::{DefectId, EntityId, MissionId};
use crate::note::{
    Actor, Effort, Evidence, NoteAuthor, NoteBase, NoteError, NoteLink, NoteScope, Severity,
    check_line, check_link,
};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefectStatus {
    Open,
    Fixed,
    Obsolete,
}

impl DefectStatus {
    pub const ALL: [DefectStatus; 3] = [
        DefectStatus::Open,
        DefectStatus::Fixed,
        DefectStatus::Obsolete,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            DefectStatus::Open => "open",
            DefectStatus::Fixed => "fixed",
            DefectStatus::Obsolete => "obsolete",
        }
    }
}

impl fmt::Display for DefectStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// `severity`, `effort`, `evidence` and `actor` are empty on an imported defect
/// (DEC-0046), so a stored defect may lack them; writing one requires all four.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Defect {
    pub id: DefectId,
    pub base: NoteBase,
    pub status: DefectStatus,
    pub severity: Option<Severity>,
    pub effort: Option<Effort>,
    pub evidence: Option<Evidence>,
    pub actor: Option<Actor>,
    pub claims: Vec<FixClaim>,
    pub record: Option<StatusRecord>,
}

impl Defect {
    /// A defect as its author writes it: open, with no claim. `session_mission` is the
    /// mission of the author's session, or `None` for the human.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a field the author gives when writing; a parameter struct would only rename them"
    )]
    pub fn write(
        id: DefectId,
        title: impl Into<String>,
        body: impl Into<String>,
        scope: NoteScope,
        author: NoteAuthor,
        session_mission: Option<MissionId>,
        links: Vec<NoteLink>,
        severity: Severity,
        effort: Effort,
        evidence: Evidence,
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
        base.check_not_linked_to(EntityId::Defect(id))?;
        Ok(Self {
            id,
            base,
            status: DefectStatus::Open,
            severity: Some(severity),
            effort: Some(effort),
            evidence: Some(evidence),
            actor: Some(actor),
            claims: Vec::new(),
            record: None,
        })
    }

    pub const fn entity(&self) -> EntityId {
        EntityId::Defect(self.id)
    }
}

/// An event on a defect's ref. Each carries who and when, so the rule of who may move a
/// status is the model's and not a check of the CLI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefectEvent {
    FixClaimed {
        by: Role,
        at: Timestamp,
        link: NoteLink,
    },
    Fixed {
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

impl DefectEvent {
    const fn by_and_at(&self) -> (Role, Timestamp) {
        match self {
            DefectEvent::FixClaimed { by, at, .. }
            | DefectEvent::Fixed { by, at }
            | DefectEvent::Obsoleted { by, at, .. }
            | DefectEvent::MovedToProject { by, at } => (*by, *at),
        }
    }

    /// What the event does, for a refusal: "{role} cannot {action}".
    const fn action(&self) -> &'static str {
        match self {
            DefectEvent::FixClaimed { .. } => "claim a fix",
            DefectEvent::Fixed { .. } => "set the status fixed",
            DefectEvent::Obsoleted { .. } => "set the status obsolete",
            DefectEvent::MovedToProject { .. } => "move a note to the project scope",
        }
    }
}

impl Defect {
    /// Claiming, fixing and making obsolete are for an open defect only.
    fn require_open(&self, event: &DefectEvent) -> Result<(), Refusal> {
        match self.status {
            DefectStatus::Open => Ok(()),
            DefectStatus::Fixed | DefectStatus::Obsolete => Err(Refusal::NoteNotOpen {
                note: self.entity(),
                status: self.status.as_str(),
                event: event.action(),
            }),
        }
    }
}

impl Snapshot for Defect {
    type Event = DefectEvent;

    fn apply(&self, event: &DefectEvent) -> Result<Self, Refusal> {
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
            DefectEvent::FixClaimed { .. } => matches!(by, Role::Coder | Role::Fixer),
            DefectEvent::Fixed { .. }
            | DefectEvent::Obsoleted { .. }
            | DefectEvent::MovedToProject { .. } => is_reviewer_or_human(by),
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
            DefectEvent::FixClaimed { link, .. } => {
                self.require_open(event)?;
                check_link(self.claims.len() + 1, link)
                    .map_err(|error| Refusal::NoteLinkRefused { note, error })?;
                if !is_claim_link(link) {
                    return Err(Refusal::NoteClaimLink {
                        note,
                        link: link.clone(),
                    });
                }
                next.claims.push(FixClaim {
                    link: link.clone(),
                    by,
                    at,
                });
            }
            DefectEvent::Fixed { .. } => {
                self.require_open(event)?;
                next.status = DefectStatus::Fixed;
                next.record = Some(StatusRecord {
                    by,
                    at,
                    reason: None,
                });
            }
            DefectEvent::Obsoleted { reason, .. } => {
                self.require_open(event)?;
                check_line("reason", reason)
                    .map_err(|error| Refusal::NoteReason { note, error })?;
                next.status = DefectStatus::Obsolete;
                next.record = Some(StatusRecord {
                    by,
                    at,
                    reason: Some(reason.clone()),
                });
            }
            DefectEvent::MovedToProject { .. } => {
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
        for (index, claim) in self.claims.iter().enumerate() {
            if !matches!(claim.by, Role::Coder | Role::Fixer) {
                return Err(SnapshotIssue::NoteClaimRole {
                    note,
                    role: claim.by,
                });
            }
            check_link(index + 1, &claim.link).map_err(issue)?;
            if !is_claim_link(&claim.link) {
                return Err(SnapshotIssue::NoteClaimLink {
                    note,
                    link: claim.link.clone(),
                });
            }
            if claim.at < self.base.written_at {
                return Err(SnapshotIssue::NoteBackwards { note });
            }
        }
        let check_record = |record: &StatusRecord| {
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
        };
        match (self.status, &self.record) {
            (DefectStatus::Open, None) => Ok(()),
            (DefectStatus::Open, Some(_))
            | (DefectStatus::Fixed | DefectStatus::Obsolete, None) => {
                Err(SnapshotIssue::NoteStatusRecord { note })
            }
            // Only an obsolete defect has a reason: no fold records one on a fixed defect.
            (DefectStatus::Fixed, Some(record)) => {
                check_record(record)?;
                match record.reason {
                    None => Ok(()),
                    Some(_) => Err(SnapshotIssue::NoteStatusRecord { note }),
                }
            }
            (DefectStatus::Obsolete, Some(record)) => {
                check_record(record)?;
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
