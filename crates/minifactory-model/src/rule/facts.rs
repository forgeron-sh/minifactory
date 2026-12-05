//! The snapshot a rule is evaluated over: every note and every mission, as plain facts.

use crate::alert::{Alert, AlertStatus};
use crate::debt::Debt;
use crate::defect::Defect;
use crate::flow::{MissionSnapshot, MissionState};
use crate::id::{EntityId, MissionId};
use crate::note::{
    Actor, Effort, Evidence, Level, NoteBase, NoteLink, NoteScope, Priority, Severity,
};
use crate::plain_note::Note;
use crate::progress::Timestamp;
use crate::question::{Question, QuestionState};
use crate::risk::Risk;
use crate::trap::Trap;

use super::{NoteType, RuleName};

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

    pub fn of_debt(debt: &Debt) -> Self {
        Self {
            priority: debt.priority,
            effort: debt.effort,
            ..Self::of_base(
                debt.entity(),
                NoteType::Debt,
                debt.status.as_str(),
                &debt.base,
            )
        }
    }

    pub fn of_defect(defect: &Defect) -> Self {
        Self {
            severity: defect.severity,
            effort: defect.effort,
            evidence: defect.evidence,
            actor: defect.actor,
            ..Self::of_base(
                defect.entity(),
                NoteType::Defect,
                defect.status.as_str(),
                &defect.base,
            )
        }
    }

    pub fn of_risk(risk: &Risk) -> Self {
        Self {
            severity: risk.severity,
            actor: risk.actor,
            ..Self::of_base(
                risk.entity(),
                NoteType::Risk,
                risk.status.as_str(),
                &risk.base,
            )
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

    pub fn of_alert(alert: &Alert) -> Self {
        let open = match alert.status {
            AlertStatus::Raised | AlertStatus::Acknowledged => true,
            AlertStatus::Closed => false,
        };
        Self {
            level: Some(alert.level),
            rule: alert.rule.clone(),
            links: entity_links(&alert.base.links),
            open,
            ..Self::of_base(
                alert.entity(),
                NoteType::Alert,
                alert.status.as_str(),
                &alert.base,
            )
        }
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
