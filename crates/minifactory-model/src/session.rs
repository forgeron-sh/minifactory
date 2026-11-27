//! The agent session of DEC-0016: what `run` launched, its heartbeat and how it ended.
//!
//! Whether a session still runs is not written: a dead process cannot write that it
//! died. The reader computes it from the last heartbeat and its own clock.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::id::{EntityId, MissionId, SessionId};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp, one_line};
use crate::role::Role;

/// How many intervals without a heartbeat make a session stale: one missed heartbeat
/// is noise, three are a dead session.
pub const STALE_AFTER_INTERVALS: u64 = 3;

/// How the process of a session stopped, as `run` saw it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ending {
    Exited {
        code: i32,
    },
    TimedOut,
    Interrupted,
    /// The agent stopped on its own while a question it asked was open (DEC-0017). The
    /// question names its session, so the end names no question.
    Waiting,
    /// `run` could not launch the agent or wait for it, so what the agent did is unknown
    /// to it: a missing program, a deadline the clock cannot hold, a failed wait.
    Failed,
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
    #[error("a session host cannot hold a control character")]
    ControlInHost,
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
        if role.is_human() {
            return Err(SessionError::NotAnAgent { role });
        }
        if interval_seconds == 0 {
            return Err(SessionError::ZeroInterval);
        }
        let host = host.into();
        if host.chars().any(char::is_control) {
            return Err(SessionError::ControlInHost);
        }
        Ok(Self {
            id,
            mission,
            role,
            host,
            started_at,
            interval_seconds,
            last_heartbeat: started_at,
            end: None,
        })
    }

    /// The state at `now`, by the reader's clock.
    pub fn state(&self, now: Timestamp) -> SessionState {
        match self.end {
            Some(SessionEnd::Ended { .. }) => SessionState::Ended,
            Some(SessionEnd::Lost { .. }) => SessionState::Lost,
            None => {
                // A reader whose clock is behind the heartbeat sees no silence: the skew
                // is the accepted risk of MIS-0020, not a dead session.
                let silent = now
                    .as_unix_seconds()
                    .saturating_sub(self.last_heartbeat.as_unix_seconds());
                if silent < self.interval_seconds.saturating_mul(STALE_AFTER_INTERVALS) {
                    SessionState::Running
                } else {
                    SessionState::Stale
                }
            }
        }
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
        if self.end.is_some() {
            return Err(Refusal::SessionOver { session: self.id });
        }
        let at = match event {
            SessionEvent::Heartbeat { at }
            | SessionEvent::Ended { at, .. }
            | SessionEvent::Lost { at } => *at,
        };
        if at < self.last_heartbeat {
            return Err(Refusal::SessionBackwards {
                session: self.id,
                at,
                last: self.last_heartbeat,
            });
        }
        // Another process records a session lost once it is stale: a session that still
        // runs by its own last heartbeat is not lost.
        if matches!(event, SessionEvent::Lost { .. }) && self.state(at) == SessionState::Running {
            return Err(Refusal::SessionRunning {
                session: self.id,
                at,
            });
        }
        let mut next = self.clone();
        match event {
            SessionEvent::Heartbeat { .. } => next.last_heartbeat = at,
            SessionEvent::Ended { how, .. } => {
                next.end = Some(SessionEnd::Ended { at, how: *how });
            }
            SessionEvent::Lost { .. } => next.end = Some(SessionEnd::Lost { at }),
        }
        Ok(next)
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let session = self.id;
        if self.role.is_human() {
            return Err(SnapshotIssue::SessionNotAnAgent {
                session,
                role: self.role,
            });
        }
        if self.interval_seconds == 0 {
            return Err(SnapshotIssue::SessionZeroInterval { session });
        }
        one_line(EntityId::Session(session), "host", &self.host)?;
        let ends_before = self.end.is_some_and(|end| end.at() < self.last_heartbeat);
        if self.last_heartbeat < self.started_at || ends_before {
            return Err(SnapshotIssue::SessionBackwards { session });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
