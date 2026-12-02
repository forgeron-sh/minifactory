//! The snapshot a rule is evaluated over: every note and every mission, as plain facts.

use crate::alert::Alert;
use crate::debt::Debt;
use crate::defect::Defect;
use crate::flow::{MissionSnapshot, MissionState};
use crate::id::{EntityId, MissionId};
use crate::note::{Actor, Effort, Evidence, Level, NoteScope, Priority, Severity};
use crate::plain_note::Note;
use crate::progress::Timestamp;
use crate::question::Question;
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
    fn blank(id: EntityId, note_type: NoteType) -> Self {
        Self {
            id,
            note_type,
            title: String::new(),
            status: "",
            scope: NoteScope::Project,
            priority: None,
            severity: None,
            effort: None,
            evidence: None,
            actor: None,
            level: None,
            blocking: None,
            code_paths: Vec::new(),
            written_at: Timestamp::from_unix_seconds(0),
            rule: None,
            links: Vec::new(),
            open: false,
        }
    }

    pub fn of_debt(debt: &Debt) -> Self {
        Self::blank(debt.entity(), NoteType::Debt)
    }

    pub fn of_defect(defect: &Defect) -> Self {
        Self::blank(defect.entity(), NoteType::Defect)
    }

    pub fn of_risk(risk: &Risk) -> Self {
        Self::blank(risk.entity(), NoteType::Risk)
    }

    pub fn of_note(note: &Note) -> Self {
        Self::blank(note.entity(), NoteType::Note)
    }

    pub fn of_trap(trap: &Trap) -> Self {
        Self::blank(trap.entity(), NoteType::Trap)
    }

    pub fn of_alert(alert: &Alert) -> Self {
        Self::blank(alert.entity(), NoteType::Alert)
    }

    pub fn of_question(question: &Question) -> Self {
        Self::blank(EntityId::Question(question.id), NoteType::Question)
    }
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
            state: MissionState::Draft,
            done_at,
            rule: None,
            links: Vec::new(),
        }
    }
}
