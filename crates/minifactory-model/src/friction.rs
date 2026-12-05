//! What an agent says slowed it down (DEC-0091): a report with a kind from a closed list.
//!
//! A report is a lead, never a fact: it is kept apart from the events that corroborate
//! it, so every field says what the agent observed or guessed, and none is trusted.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// The type of the event a report becomes.
pub const REPORT_EVENT: &str = "dev.minifactory.report.v1";

/// The closed list of kinds. New ones come from the inspection grouping `Other`, never
/// from agents inventing labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReportKind {
    ContextMissing,
    InstructionUnclear,
    InstructionConflict,
    ToolSlow,
    ToolFailed,
    ToolMissing,
    SearchCost,
    Environment,
    Other,
}

impl ReportKind {
    pub const ALL: [Self; 9] = [
        Self::ContextMissing,
        Self::InstructionUnclear,
        Self::InstructionConflict,
        Self::ToolSlow,
        Self::ToolFailed,
        Self::ToolMissing,
        Self::SearchCost,
        Self::Environment,
        Self::Other,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ContextMissing => "context-missing",
            Self::InstructionUnclear => "instruction-unclear",
            Self::InstructionConflict => "instruction-conflict",
            Self::ToolSlow => "tool-slow",
            Self::ToolFailed => "tool-failed",
            Self::ToolMissing => "tool-missing",
            Self::SearchCost => "search-cost",
            Self::Environment => "environment",
            Self::Other => "other",
        }
    }
}

impl fmt::Display for ReportKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A kind that is not on the list.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{found:?} is not a report kind; use one of {}", list())]
pub struct UnknownKind {
    pub found: String,
}

fn list() -> String {
    ReportKind::ALL
        .iter()
        .map(|kind| kind.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

impl FromStr for ReportKind {
    type Err = UnknownKind;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
            .ok_or_else(|| UnknownKind {
                found: text.to_owned(),
            })
    }
}

/// A report as the event's `data` holds it. Only `observed` is required: a report that
/// costs work is not written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub kind: ReportKind,
    /// What happened, in one sentence, checkable.
    pub observed: String,
    /// What the agent did instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workaround: Option<String>,
    /// Files read, commands run, retries, minutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<String>,
    /// Event ids, commands, paths, decision ids.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
    /// A hypothesis, kept apart from what was observed.
    #[serde(
        default,
        rename = "suspected-cause",
        skip_serializing_if = "Option::is_none"
    )]
    pub suspected_cause: Option<String>,
}

mod checkpoint;
mod mailbox;

pub use checkpoint::{Checkpoint, CheckpointError, Thresholds};
pub use mailbox::{Entry, EntryKind, Group, Immediate, group, immediate};

#[cfg(test)]
mod tests;
