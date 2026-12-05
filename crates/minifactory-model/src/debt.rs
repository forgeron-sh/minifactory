//! The Debt note of DEC-0046: design, refactoring, naming or a missing test that someone
//! saw and left. It lives `open`, then a reviewer or the human sets it `fixed` or
//! `obsolete`; a coder or a fixer can only claim a fix.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::id::{DebtId, EntityId};
use crate::note::{
    Effort, NoteAuthor, NoteBase, NoteError, NoteLink, NoteScope, Priority, SessionPlace,
    check_line, check_link,
};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DebtStatus {
    Open,
    Fixed,
    Obsolete,
}

impl DebtStatus {
    pub const ALL: [DebtStatus; 3] = [DebtStatus::Open, DebtStatus::Fixed, DebtStatus::Obsolete];

    pub const fn as_str(self) -> &'static str {
        match self {
            DebtStatus::Open => "open",
            DebtStatus::Fixed => "fixed",
            DebtStatus::Obsolete => "obsolete",
        }
    }
}

impl fmt::Display for DebtStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A coder's or a fixer's belief that the debt is fixed, as a link from its fix. It does
/// not change the status: the reviewer sets `fixed` on the next review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixClaim {
    pub link: NoteLink,
    pub by: Role,
    pub at: Timestamp,
}

/// Who set `fixed` or `obsolete`, when, and for `obsolete` why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusRecord {
    pub by: Role,
    pub at: Timestamp,
    pub reason: Option<String>,
}

/// `priority` and `effort` are empty on an imported debt (DEC-0046), so a stored debt may
/// lack them; writing one requires both.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Debt {
    pub id: DebtId,
    pub base: NoteBase,
    pub status: DebtStatus,
    pub priority: Option<Priority>,
    pub effort: Option<Effort>,
    pub claims: Vec<FixClaim>,
    pub record: Option<StatusRecord>,
}

impl Debt {
    /// A debt as its author writes it: open, with no claim. `place` is the
    /// mission of the author's session, or `None` for the human.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a field the author gives when writing; a parameter struct would only rename them"
    )]
    pub fn write(
        id: DebtId,
        title: impl Into<String>,
        body: impl Into<String>,
        scope: NoteScope,
        author: NoteAuthor,
        place: Option<SessionPlace>,
        links: Vec<NoteLink>,
        priority: Priority,
        effort: Effort,
        written_at: Timestamp,
    ) -> Result<Self, NoteError> {
        let base = NoteBase::new(title, body, scope, author, place, links, written_at)?;
        base.check_not_linked_to(EntityId::Debt(id))?;
        Ok(Self {
            id,
            base,
            status: DebtStatus::Open,
            priority: Some(priority),
            effort: Some(effort),
            claims: Vec::new(),
            record: None,
        })
    }

    pub const fn entity(&self) -> EntityId {
        EntityId::Debt(self.id)
    }
}

/// An event on a debt's ref. Each carries who and when, so the rule of who may move a
/// status is the model's and not a check of the CLI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DebtEvent {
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

/// Whether a claim may link `link`: code, or the fix item or milestone that made the fix.
pub(crate) fn is_claim_link(link: &NoteLink) -> bool {
    match link {
        NoteLink::Code { .. } => true,
        NoteLink::Entity(EntityId::Fix(_) | EntityId::Milestone(_)) => true,
        NoteLink::Drive { .. }
        | NoteLink::Entity(
            EntityId::Mission(_)
            | EntityId::Decision(_)
            | EntityId::Drive(_)
            | EntityId::Session(_)
            | EntityId::Question(_)
            | EntityId::Debt(_)
            | EntityId::Defect(_)
            | EntityId::Risk(_)
            | EntityId::Note(_)
            | EntityId::Trap(_)
            | EntityId::Alert(_)
            | EntityId::Initiative(_)
            | EntityId::Delivery(_)
            | EntityId::StrategicInitiative(_)
            | EntityId::Ticket(_)
            | EntityId::Product(_)
            | EntityId::Research(_)
            | EntityId::Bench(_)
            | EntityId::Architecture(_),
        ) => false,
    }
}

/// Whether `role` sets `fixed`, `obsolete` or the project scope.
pub(crate) const fn is_reviewer_or_human(role: Role) -> bool {
    match role {
        Role::Reviewer | Role::Human(_) => true,
        Role::Author | Role::Coder | Role::Fixer | Role::Steward | Role::Policy => false,
    }
}

impl DebtEvent {
    const fn by_and_at(&self) -> (Role, Timestamp) {
        match self {
            DebtEvent::FixClaimed { by, at, .. }
            | DebtEvent::Fixed { by, at }
            | DebtEvent::Obsoleted { by, at, .. }
            | DebtEvent::MovedToProject { by, at } => (*by, *at),
        }
    }

    /// What the event does, for a refusal: "{role} cannot {action}".
    const fn action(&self) -> &'static str {
        match self {
            DebtEvent::FixClaimed { .. } => "claim a fix",
            DebtEvent::Fixed { .. } => "set the status fixed",
            DebtEvent::Obsoleted { .. } => "set the status obsolete",
            DebtEvent::MovedToProject { .. } => "move a note to the project scope",
        }
    }
}

impl Debt {
    /// Claiming, fixing and making obsolete are for an open debt only.
    fn require_open(&self, event: &DebtEvent) -> Result<(), Refusal> {
        match self.status {
            DebtStatus::Open => Ok(()),
            DebtStatus::Fixed | DebtStatus::Obsolete => Err(Refusal::NoteNotOpen {
                note: self.entity(),
                status: self.status.as_str(),
                event: event.action(),
            }),
        }
    }
}

impl Snapshot for Debt {
    type Event = DebtEvent;

    fn apply(&self, event: &DebtEvent) -> Result<Self, Refusal> {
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
            DebtEvent::FixClaimed { .. } => matches!(by, Role::Coder | Role::Fixer),
            DebtEvent::Fixed { .. }
            | DebtEvent::Obsoleted { .. }
            | DebtEvent::MovedToProject { .. } => is_reviewer_or_human(by),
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
            DebtEvent::FixClaimed { link, .. } => {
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
            DebtEvent::Fixed { .. } => {
                self.require_open(event)?;
                next.status = DebtStatus::Fixed;
                next.record = Some(StatusRecord {
                    by,
                    at,
                    reason: None,
                });
            }
            DebtEvent::Obsoleted { reason, .. } => {
                self.require_open(event)?;
                check_line("reason", reason)
                    .map_err(|error| Refusal::NoteReason { note, error })?;
                next.status = DebtStatus::Obsolete;
                next.record = Some(StatusRecord {
                    by,
                    at,
                    reason: Some(reason.clone()),
                });
            }
            DebtEvent::MovedToProject { .. } => {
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
            (DebtStatus::Open, None) => Ok(()),
            (DebtStatus::Open, Some(_)) | (DebtStatus::Fixed | DebtStatus::Obsolete, None) => {
                Err(SnapshotIssue::NoteStatusRecord { note })
            }
            // Only an obsolete debt has a reason: no fold records one on a fixed debt.
            (DebtStatus::Fixed, Some(record)) => {
                check_record(record)?;
                match record.reason {
                    None => Ok(()),
                    Some(_) => Err(SnapshotIssue::NoteStatusRecord { note }),
                }
            }
            (DebtStatus::Obsolete, Some(record)) => {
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
