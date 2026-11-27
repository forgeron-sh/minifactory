//! One reading of every project of the list, each on its own.

use std::path::PathBuf;

use minifactory_model::Timestamp;
use serde_json::Value;

use super::projects::Project;

/// What one readable project holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub running: usize,
    pub waiting: usize,
    pub queued: usize,
    pub strays: usize,
}

/// One project, read: its counts, or the error that stopped the reading, on one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub name: String,
    pub path: PathBuf,
    pub state: Result<Counts, String>,
}

impl Line {
    /// The line as the screen and the printed form show it.
    pub fn text(&self) -> String {
        String::new()
    }

    pub fn json(&self) -> Value {
        Value::Null
    }
}

/// Reads every project of `projects` at the clock `now`, in order.
pub fn read_all(_projects: &[Project], _now: Timestamp) -> Vec<Line> {
    Vec::new()
}
