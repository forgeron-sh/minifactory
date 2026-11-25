//! The agent session of DEC-0016: what `run` launched, its heartbeat and how it ended.
//!
//! Whether a session still runs is not written: a dead process cannot write that it
//! died. The reader computes it from the last heartbeat and its own clock.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::id::{MissionId, SessionId};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;

/// How many intervals without a heartbeat make a session stale: one missed heartbeat
/// is noise, three are a dead session.
pub const STALE_AFTER_INTERVALS: u64 = 3;

/// How the process of a session stopped, as `run` saw it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ending {
    Exited { code: i32 },
    TimedOut,
    Interrupted,
}

/// The end of a session: written by its own `run`, or recorded as lost by another one
/// that found it stale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionEnd {
    Ended { at: Timestamp, how: Ending },
    Lost { at: Timestamp },
}

impl SessionEnd {
    pub const fn at(self) -> Timestamp {
        match self {
            SessionEnd::Ended { at, .. } | SessionEnd::Lost { at } => at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub id: SessionId,
    pub mission: MissionId,
    /// An agent role: a human is not launched by `run`.
    pub role: Role,
    /// Free text written by `run`, not a machine identity.
    pub host: String,
    pub started_at: Timestamp,
    pub interval_seconds: u64,
    pub last_heartbeat: Timestamp,
    pub end: Option<SessionEnd>,
}

/// Why a session cannot start.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SessionError {
    #[error("a session runs an agent role, not {role}")]
    NotAnAgent { role: Role },
    #[error("a session needs a heartbeat interval of at least one second")]
    ZeroInterval,
}

/// What a session's state is at a given time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SessionState {
    Running,
    Stale,
    Ended,
    Lost,
}

impl SessionState {
    pub const ALL: [SessionState; 4] = [
        SessionState::Running,
        SessionState::Stale,
        SessionState::Ended,
        SessionState::Lost,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            SessionState::Running => "running",
            SessionState::Stale => "stale",
            SessionState::Ended => "ended",
            SessionState::Lost => "lost",
        }
    }
}

impl fmt::Display for SessionState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Session {
    /// The session `run` creates before it launches the agent: its start is its first
    /// heartbeat.
    pub fn start(
        id: SessionId,
        mission: MissionId,
        role: Role,
        host: impl Into<String>,
        started_at: Timestamp,
        interval_seconds: u64,
    ) -> Result<Self, SessionError> {
        let _ = (role, interval_seconds);
        Ok(Self {
            id,
            mission,
            role,
            host: host.into(),
            started_at,
            interval_seconds,
            last_heartbeat: started_at,
            end: None,
        })
    }

    /// The state at `now`, by the reader's clock.
    pub fn state(&self, now: Timestamp) -> SessionState {
        let _ = now;
        SessionState::Running
    }
}

/// An event on a session's ref. Its start is its creation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionEvent {
    Heartbeat { at: Timestamp },
    Ended { at: Timestamp, how: Ending },
    Lost { at: Timestamp },
}

impl Snapshot for Session {
    type Event = SessionEvent;

    fn apply(&self, event: &SessionEvent) -> Result<Self, Refusal> {
        let _ = event;
        Ok(self.clone())
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        Ok(())
    }
}

#[cfg(test)]
mod tests;
