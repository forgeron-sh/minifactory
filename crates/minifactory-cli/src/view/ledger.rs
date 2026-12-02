//! The pages that list the records of the store (DEC-0060): Initiatives, Drives,
//! Notebooks, Decisions and Questions, as data. Pure functions of a [`Snapshot`], so
//! they are tested without a terminal.

use minifactory_model::{
    Decision, DecisionStatus, Drive, Initiative, InitiativeStatus, Question, Timestamp,
};

use super::model::Snapshot;

/// What the store holds of the five kinds the ledger pages list, as the read layer of
/// `list`, `show` and `notes` reads it, in identifier order.
#[derive(Debug, Clone, Default)]
pub struct Ledger {
    pub initiatives: Vec<Initiative>,
    pub drives: Vec<DriveInfo>,
    pub notes: Vec<NoteInfo>,
    pub decisions: Vec<Decision>,
    pub questions: Vec<Question>,
}

/// A drive and when it was last saved.
#[derive(Debug, Clone)]
pub struct DriveInfo {
    pub drive: Drive,
    /// None when it was never saved, and for a cleaned drive, whose content is gone.
    pub last_save: Option<Timestamp>,
}

/// A note of one of the six types of DEC-0046, as `minifactory notes` reads it.
#[derive(Debug, Clone)]
pub struct NoteInfo {
    pub id: String,
    pub number: u32,
    pub word: &'static str,
    pub status: &'static str,
    pub title: String,
    pub scope: String,
    pub written_at: Timestamp,
    /// Not closed: its status is open, active, raised or acknowledged.
    pub live: bool,
}

/// A row of Initiatives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitiativeRow {
    pub id: String,
    pub title: String,
    pub status: InitiativeStatus,
    pub glyph: &'static str,
    pub done: usize,
    pub total: usize,
    /// Ten cells, filled for the missions done.
    pub bar: String,
}

/// A row of Drives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveRow {
    pub id: String,
    pub name: String,
    pub scope: &'static str,
    /// `active` or `cleaned`.
    pub state: &'static str,
    /// How long ago it was last saved, `never`, or nothing for a cleaned drive.
    pub saved: String,
}

/// A row of Notebooks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteRow {
    pub id: String,
    pub word: &'static str,
    pub status: &'static str,
    pub scope: String,
    pub title: String,
    pub live: bool,
    pub age: String,
}

/// A row of Decisions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionRow {
    pub id: String,
    pub status: DecisionStatus,
    pub title: String,
}

/// A row of Questions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionRow {
    pub id: String,
    pub open: bool,
    pub blocking: bool,
    pub scope: String,
    pub title: String,
    pub age: String,
}

pub fn initiatives(_snapshot: &Snapshot) -> Vec<InitiativeRow> {
    Vec::new()
}

pub fn drives(_snapshot: &Snapshot, _now: Timestamp) -> Vec<DriveRow> {
    Vec::new()
}

pub fn notes(_snapshot: &Snapshot, _now: Timestamp) -> Vec<NoteRow> {
    Vec::new()
}

pub fn decisions(_snapshot: &Snapshot) -> Vec<DecisionRow> {
    Vec::new()
}

pub fn questions(_snapshot: &Snapshot, _now: Timestamp) -> Vec<QuestionRow> {
    Vec::new()
}

/// The ten-cell progress bar: `done` of `total`, filled cells rounded as the prototype's
/// `round()` does, half to the even cell.
pub fn bar(_done: usize, _total: usize) -> String {
    "▯".repeat(10)
}
