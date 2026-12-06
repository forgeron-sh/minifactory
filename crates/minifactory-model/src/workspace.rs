//! The pack of files a session reads (DEC-0115): the same facts of the model, laid out
//! as the folder `.minifactory/` for one mission and one role.
//!
//! The composition is a pure function. The server reads its facts in one transaction and
//! calls it, so every file of a pack comes from one `syncId`.

use crate::{
    Decision, Drive, FixSnapshot, MilestoneSnapshot, MissionSnapshot, Question, Role, Ticket,
};

/// One file of the pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackFile {
    /// With `/` between segments, relative to `.minifactory/`.
    pub path: String,
    pub content: String,
    /// Always true for what `pack` writes: a session changes the factory through the
    /// CLI, which the server judges, never by editing its brief.
    pub read_only: bool,
}

/// A file the mission lists under context, read on its base. `content` is none when the
/// base does not hold the path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextEntry {
    pub path: String,
    pub content: Option<String>,
}

/// What `pack` reads: the entities of one snapshot of the project.
#[derive(Debug, Clone, Copy)]
pub struct Facts<'a> {
    pub mission: &'a MissionSnapshot,
    pub milestones: &'a [MilestoneSnapshot],
    pub decisions: &'a [Decision],
    pub tickets: &'a [Ticket],
    pub questions: &'a [Question],
    pub fixes: &'a [FixSnapshot],
    pub drives: &'a [Drive],
    pub context: &'a [ContextEntry],
}

pub fn pack(_facts: &Facts<'_>, _role: Role) -> Vec<PackFile> {
    Vec::new()
}

#[cfg(test)]
mod tests;
