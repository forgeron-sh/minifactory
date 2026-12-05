//! The snapshot a rule is evaluated over: every note and every mission, as plain facts.

use crate::flow::{MissionSnapshot, MissionState};
use crate::id::{EntityId, MissionId};
use crate::note::{
    Actor, Effort, Evidence, Level, NoteBase, NoteLink, NoteScope, Priority, Severity,
};
use crate::plain_note::Note;
use crate::progress::Timestamp;
use crate::question::{Question, QuestionState};
use crate::ticket::{Properties, Ticket, TicketStatus};
use crate::trap::Trap;

use super::{NoteType, RuleName};
use crate::ticket::TicketType;

/// What the rules need of every note and mission of the store.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    pub notes: Vec<NoteFacts>,
    pub missions: Vec<MissionFacts>,
}

/// One note. A property the type does not have, or the stored note lacks, is none.
/// `rule`, `links` and `open` are an alert's and a question's: the others give none, no
/// link and not open, since no rule counts them as an open proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteFacts {
    pub id: EntityId,
    pub note_type: NoteType,
    pub title: String,
    /// The type's own word.
    pub status: &'static str,
    pub scope: NoteScope,
    pub priority: Option<Priority>,
    pub severity: Option<Severity>,
    pub effort: Option<Effort>,
    pub evidence: Option<Evidence>,
    pub actor: Option<Actor>,
    pub level: Option<Level>,
    pub blocking: Option<bool>,
    /// The paths of its code links, in the order of its links.
    pub code_paths: Vec<String>,
    /// When it was written; for a question, when it was asked.
    pub written_at: Timestamp,
    pub rule: Option<RuleName>,
    pub links: Vec<EntityId>,
    pub open: bool,
}

impl NoteFacts {
    /// What every type shares, from its base; each constructor adds its own properties.
    fn of_base(id: EntityId, note_type: NoteType, status: &'static str, base: &NoteBase) -> Self {
        Self {
            id,
            note_type,
            title: base.title.clone(),
            status,
            scope: base.scope,
            priority: None,
            severity: None,
            effort: None,
            evidence: None,
            actor: None,
            level: None,
            blocking: None,
            code_paths: code_paths(&base.links),
            written_at: base.written_at,
            rule: None,
            links: Vec::new(),
            open: false,
        }
    }

    /// A ticket, under the rule type of its own type. Its `open` is the one an alert had:
    /// anything not yet `done` or `won't do`.
    pub fn of_ticket(ticket: &Ticket) -> Self {
        let note_type = match ticket.properties.ticket_type() {
            TicketType::Bug => NoteType::Defect,
            TicketType::Incident => NoteType::Alert,
            TicketType::Risk => NoteType::Risk,
            TicketType::Debt => NoteType::Debt,
            TicketType::Task => NoteType::Task,
            TicketType::Request => NoteType::Request,
        };
        let open = match ticket.status {
            TicketStatus::Triage
            | TicketStatus::Backlog
            | TicketStatus::Shaping
            | TicketStatus::Planned
            | TicketStatus::InProgress => true,
            TicketStatus::Done | TicketStatus::WontDo => false,
        };
        let base = Self::of_base(
            ticket.entity(),
            note_type,
            ticket.status.as_str(),
            &ticket.base,
        );
        let base = Self {
            priority: Some(ticket.priority),
            rule: ticket.rule.clone(),
            links: entity_links(&ticket.base.links),
            open,
            ..base
        };
        match &ticket.properties {
            Properties::Bug {
                severity,
                effort,
                evidence,
                actor,
            } => Self {
                severity: Some(*severity),
                effort: Some(*effort),
                evidence: Some(*evidence),
                actor: Some(*actor),
                ..base
            },
            Properties::Incident { level } => Self {
                level: Some(*level),
                ..base
            },
            Properties::Risk { severity, actor } => Self {
                severity: Some(*severity),
                actor: Some(*actor),
                ..base
            },
            Properties::Debt { effort } | Properties::Task { effort } => Self {
                effort: Some(*effort),
                ..base
            },
            Properties::Request => base,
        }
    }

    pub fn of_note(note: &Note) -> Self {
        Self::of_base(
            note.entity(),
            NoteType::Note,
            note.status.as_str(),
            &note.base,
        )
    }

    pub fn of_trap(trap: &Trap) -> Self {
        Self::of_base(
            trap.entity(),
            NoteType::Trap,
            trap.status.as_str(),
            &trap.base,
        )
    }

    pub fn of_question(question: &Question) -> Self {
        let state = question.state();
        Self {
            id: EntityId::Question(question.id),
            note_type: NoteType::Question,
            title: question.first_line().to_owned(),
            status: state.as_str(),
            scope: question.scope(),
            priority: None,
            severity: None,
            effort: None,
            evidence: None,
            actor: None,
            level: None,
            blocking: Some(question.blocking),
            code_paths: code_paths(&question.links),
            written_at: question.asked_at,
            rule: question.rule.clone(),
            links: entity_links(&question.links),
            open: match state {
                QuestionState::Open => true,
                QuestionState::Answered | QuestionState::Assumed => false,
            },
        }
    }
}

fn code_paths(links: &[NoteLink]) -> Vec<String> {
    links
        .iter()
        .filter_map(|link| match link {
            NoteLink::Code { path, .. } => Some(path.clone()),
            NoteLink::Drive { .. } | NoteLink::Entity(_) => None,
        })
        .collect()
}

fn entity_links(links: &[NoteLink]) -> Vec<EntityId> {
    links
        .iter()
        .filter_map(|link| match link {
            NoteLink::Entity(id) => Some(*id),
            NoteLink::Code { .. } | NoteLink::Drive { .. } => None,
        })
        .collect()
}

/// One mission, as far as the rules look.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionFacts {
    pub id: MissionId,
    pub state: MissionState,
    /// When it became `done`, given by the caller; none when it is not done.
    pub done_at: Option<Timestamp>,
    pub rule: Option<RuleName>,
    pub links: Vec<EntityId>,
}

impl MissionFacts {
    pub fn new(snapshot: &MissionSnapshot, done_at: Option<Timestamp>) -> Self {
        Self {
            id: snapshot.mission.id,
            state: snapshot.state,
            done_at,
            rule: snapshot.mission.rule.clone(),
            links: snapshot.mission.links.clone(),
        }
    }
}
