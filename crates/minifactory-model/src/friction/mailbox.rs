//! The mailbox of DEC-0091: everything that may point at something to improve, grouped
//! so that a repeat raises a count instead of adding a line.

use std::collections::BTreeSet;

use super::{Report, ReportKind};

/// Entries from this many sessions, at least, make a group recurrent (DEC-0073).
const RECURRENT_SESSIONS: usize = 2;
/// Entries, at least, that make a group recurrent.
const RECURRENT_COUNT: usize = 3;

/// What an entry is. Classified human messages join with MIS-0144.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Report(ReportKind),
    /// An alert of severity `inspection`.
    Alert,
    /// A ticket a review declined (DEC-0086).
    Declined,
}

/// One input of the mailbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub kind: EntryKind,
    /// What it is about: a command, a file, a decision. Two entries about the same thing
    /// share it.
    pub target: String,
    /// Event ids, commands, paths, decision ids.
    pub evidence: Option<String>,
    pub session: String,
}

impl Entry {
    /// The entry of a report. The target is the first line of its evidence, which names
    /// what the agent points at; a report with no evidence is about what it observed.
    pub fn of_report(report: &Report, session: &str) -> Self {
        let target = report
            .evidence
            .as_deref()
            .and_then(|evidence| {
                evidence
                    .lines()
                    .map(str::trim)
                    .find(|line| !line.is_empty())
            })
            .unwrap_or(report.observed.trim());
        Self {
            kind: EntryKind::Report(report.kind),
            target: target.to_owned(),
            evidence: report.evidence.clone(),
            session: session.to_owned(),
        }
    }
}

/// Entries of one kind about one target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub kind: EntryKind,
    pub target: String,
    pub count: usize,
    pub sessions: BTreeSet<String>,
    /// Each distinct evidence, in the order entries came.
    pub evidence: Vec<String>,
    /// Three entries from two sessions: a pattern, not an accident.
    pub recurrent: bool,
}

/// Groups `entries` by kind and target, in order of first appearance. Evidence is
/// collected rather than matched on: it is an event id or a path that differs on every
/// occurrence, so keying on it would never group a repeat.
pub fn group(entries: &[Entry]) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for entry in entries {
        let found = groups
            .iter_mut()
            .find(|group| group.kind == entry.kind && group.target == entry.target);
        let slot = match found {
            Some(group) => group,
            None => {
                groups.push(Group {
                    kind: entry.kind,
                    target: entry.target.clone(),
                    count: 0,
                    sessions: BTreeSet::new(),
                    evidence: Vec::new(),
                    recurrent: false,
                });
                match groups.last_mut() {
                    Some(group) => group,
                    None => continue,
                }
            }
        };
        slot.count += 1;
        slot.sessions.insert(entry.session.clone());
        if let Some(evidence) = &entry.evidence
            && !slot.evidence.contains(evidence)
        {
            slot.evidence.push(evidence.clone());
        }
        slot.recurrent = slot.count >= RECURRENT_COUNT && slot.sessions.len() >= RECURRENT_SESSIONS;
    }
    groups
}

/// The two entries that go to the Inbox at once, without waiting for an inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Immediate {
    BrokenTool,
    ContradictsDecision,
}

/// Whether `entry` goes to the Inbox now: a broken tool, or an instruction in conflict
/// with an accepted decision, which a report says by citing a `DEC-NNNN` in its evidence.
pub fn immediate(entry: &Entry) -> Option<Immediate> {
    match entry.kind {
        EntryKind::Report(ReportKind::ToolFailed) => Some(Immediate::BrokenTool),
        EntryKind::Report(ReportKind::InstructionConflict)
            if entry.evidence.as_deref().is_some_and(cites_a_decision) =>
        {
            Some(Immediate::ContradictsDecision)
        }
        EntryKind::Report(
            ReportKind::ContextMissing
            | ReportKind::InstructionUnclear
            | ReportKind::InstructionConflict
            | ReportKind::ToolSlow
            | ReportKind::ToolMissing
            | ReportKind::SearchCost
            | ReportKind::Environment
            | ReportKind::Other,
        )
        | EntryKind::Alert
        | EntryKind::Declined => None,
    }
}

fn cites_a_decision(text: &str) -> bool {
    text.match_indices("DEC-").any(|(at, marker)| {
        text.get(at + marker.len()..)
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
    })
}
