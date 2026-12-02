//! `note import`: each file of the archive drive named `notebook` becomes one typed note
//! (DEC-0046). This module is the pure half: a file's bytes map to a planned note or to
//! the reason it is skipped, and nothing is read from or written to the store.

use minifactory_model::DriveId;
use minifactory_model::note::{Actor as NoteActor, Evidence, NoteLink};

/// The note types an old note can become: the six that have an `open` start, no alert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Type {
    Debt,
    Defect,
    Risk,
    Note,
    Trap,
    Question,
}

impl Type {
    /// The word `note write` and `notes` use for the type.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Type::Debt => "debt",
            Type::Defect => "defect",
            Type::Risk => "risk",
            Type::Note => "note",
            Type::Trap => "trap",
            Type::Question => "question",
        }
    }
}

/// The move that takes a note from its first status to its target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Move {
    Fix,
    Mitigate,
    Archive,
    Obsolete(String),
    Answer(String),
}

/// A note as it will be written, before the store gives it an identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Plan {
    pub(crate) kind: Type,
    /// The old identifier, `NB-` and four digits.
    pub(crate) notebook_id: String,
    /// The status after the move, or the first status when there is none.
    pub(crate) status: &'static str,
    pub(crate) moved: Option<Move>,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) links: Vec<NoteLink>,
    pub(crate) evidence: Option<Evidence>,
    pub(crate) actor: Option<NoteActor>,
}

/// The note in the file `path` of drive `drive`, or the reason it is skipped.
pub(crate) fn plan(path: &str, bytes: &[u8], drive: DriveId) -> Result<Plan, String> {
    let _ = (path, bytes, drive);
    Err("not implemented".to_owned())
}

#[cfg(test)]
mod tests;
