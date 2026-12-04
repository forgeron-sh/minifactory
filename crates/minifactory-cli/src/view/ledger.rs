//! The records of the store the view lists and opens (DEC-0060): the rows of
//! Initiatives, Drives and Decisions, and the notes and questions a ticket shows, as data. Pure functions of a [`Snapshot`], so
//! they are tested without a terminal.

use minifactory_model::{
    Decision, DecisionStatus, Drive, Initiative, InitiativeStatus, MissionState, Question,
    Timestamp,
};
use minifactory_store::Store;

use super::icons::Icon;
use super::model::{Snapshot, span};
use crate::failure::Failure;
use crate::read::{Listed, listed, missions_of};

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
    pub word: &'static str,
    pub status: &'static str,
    pub title: String,
    pub scope: String,
    pub written_at: Timestamp,
    /// Not closed: its status is open, active, raised or acknowledged.
    pub live: bool,
    /// An alert's level, which its row of the Inbox says.
    pub level: Option<&'static str>,
}

/// A row of Initiatives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitiativeRow {
    pub id: String,
    pub title: String,
    pub status: InitiativeStatus,
    pub glyph: Icon,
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

/// A row of Decisions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionRow {
    pub id: String,
    pub status: DecisionStatus,
    pub title: String,
}

/// Reads the records of the five kinds, each as the command of its kind reads it. A ref
/// that cannot be read is left to `list` and `notes`, which name it.
pub fn read(store: &Store) -> Result<Ledger, Failure> {
    let Listed {
        snapshots: initiatives,
        ..
    } = listed::<Initiative>(store)?;
    let Listed {
        snapshots: drives, ..
    } = listed::<Drive>(store)?;
    let drives = drives
        .into_iter()
        .map(|drive| {
            // A cleaned drive's content is gone. A history that cannot be read leaves the
            // row without a last save: `list drives` reports the ref.
            let last_save = if drive.cleaned.is_some() {
                None
            } else {
                store
                    .drive_history(drive.id)
                    .ok()
                    .and_then(|saves| saves.last().map(|save| save.at))
            };
            DriveInfo { drive, last_save }
        })
        .collect();
    let notes = crate::notes::typed(store)?
        .iter()
        .map(|entry| NoteInfo {
            id: entry.id.clone(),
            word: entry.word,
            status: entry.status,
            title: entry.title.clone(),
            scope: crate::note::scope_text(entry.scope),
            written_at: entry.written_at,
            live: crate::notes::live(entry.status),
            level: entry.property("level"),
        })
        .collect();
    let Listed {
        snapshots: decisions,
        ..
    } = listed::<Decision>(store)?;
    let Listed {
        snapshots: questions,
        ..
    } = listed::<Question>(store)?;
    Ok(Ledger {
        initiatives,
        drives,
        notes,
        decisions,
        questions,
    })
}

/// The ten-cell progress bar: `done` of `total`, filled cells rounded as the prototype's
/// `round()` does, half to the even cell.
pub fn bar(done: usize, total: usize) -> String {
    let scaled = done.saturating_mul(10);
    let (whole, rest) = if total == 0 {
        (0, 0)
    } else {
        (scaled / total, scaled % total)
    };
    let filled = match (rest * 2).cmp(&total) {
        std::cmp::Ordering::Greater => whole + 1,
        std::cmp::Ordering::Equal if whole % 2 == 1 => whole + 1,
        std::cmp::Ordering::Equal | std::cmp::Ordering::Less => whole,
    }
    .min(10);
    format!("{}{}", "▮".repeat(filled), "▯".repeat(10 - filled))
}

/// The glyph of an initiative's status (DEC-0060): `draft` is the prototype's `planned`.
pub const fn initiative_glyph(status: InitiativeStatus) -> Icon {
    match status {
        InitiativeStatus::Draft => Icon::Ready,
        InitiativeStatus::Active => Icon::Running,
        InitiativeStatus::Done => Icon::Done,
        InitiativeStatus::Abandoned => Icon::Abandoned,
    }
}

/// Every initiative, newest first, with the missions `Done` over all its missions.
pub fn initiatives(snapshot: &Snapshot) -> Vec<InitiativeRow> {
    let mut rows: Vec<InitiativeRow> = snapshot
        .ledger
        .initiatives
        .iter()
        .map(|initiative| {
            let missions = missions_of(snapshot.missions.values(), initiative.id);
            let done = missions
                .iter()
                .filter(|mission| mission.state == MissionState::Done)
                .count();
            InitiativeRow {
                id: initiative.id.to_string(),
                title: initiative.title.clone(),
                status: initiative.status,
                glyph: initiative_glyph(initiative.status),
                done,
                total: missions.len(),
                bar: bar(done, missions.len()),
            }
        })
        .collect();
    rows.reverse();
    rows
}

/// Every drive, newest first.
pub fn drives(snapshot: &Snapshot, now: Timestamp) -> Vec<DriveRow> {
    let at = now.as_unix_seconds();
    let mut rows: Vec<DriveRow> = snapshot
        .ledger
        .drives
        .iter()
        .map(|info| {
            let cleaned = info.drive.cleaned.is_some();
            DriveRow {
                id: info.drive.id.to_string(),
                name: info.drive.name.clone(),
                scope: info.drive.scope.as_str(),
                state: if cleaned { "cleaned" } else { "active" },
                saved: match (cleaned, info.last_save) {
                    (true, _) => String::new(),
                    (false, None) => "never".to_owned(),
                    (false, Some(saved)) => span(at.saturating_sub(saved.as_unix_seconds())),
                },
            }
        })
        .collect();
    rows.reverse();
    rows
}

/// Every decision, by identifier, the highest first.
pub fn decisions(snapshot: &Snapshot) -> Vec<DecisionRow> {
    let mut rows: Vec<DecisionRow> = snapshot
        .ledger
        .decisions
        .iter()
        .map(|decision| DecisionRow {
            id: decision.id.to_string(),
            status: decision.status,
            title: decision.title.clone(),
        })
        .collect();
    rows.reverse();
    rows
}
