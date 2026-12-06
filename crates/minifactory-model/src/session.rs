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
    /// The mission it works on. Only the triage agent's session has none: it is bound to the
    /// project (DEC-0114). A session stored before the triage agent always has one, and a
    /// session without one does not write the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission: Option<MissionId>,
    /// An agent role: a human is not launched by `run`.
    pub role: Role,
    /// Free text written by `run`, not a machine identity.
    pub host: String,
    pub started_at: Timestamp,
    pub interval_seconds: u64,
    pub last_heartbeat: Timestamp,
    pub end: Option<SessionEnd>,
    /// The id the agent's own session store knows this session by (DEC-0045).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_session: Option<AgentSessionId>,
    /// The agent session id this session resumed, when it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resumed: Option<AgentSessionId>,
    /// The mission's fix round when the session started, which tells a fixer of round 1
    /// from one of round 3 (NB-0222). Absent from a session recorded before it, and from
    /// the triage agent's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<u8>,
    /// What the agent's own telemetry says the session used, summed once at its end. Absent
    /// when the agent exports none, so Cost shows no figure rather than an estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<SessionCost>,
}

/// The model and the tokens a session used, as the agent counted them (DEC-0087).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SessionCost {
    /// The model that produced the most output tokens, when a session used several.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Input tokens the agent counts apart from the prompt cache.
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// Input served from the prompt cache.
    pub cached_input_tokens: u64,
    /// Input written to the prompt cache.
    pub cache_creation_tokens: u64,
    /// The cost the agent reports, in millionths of a US dollar: an integer so sums are exact.
    pub cost_micros_usd: u64,
}

/// A random UUID, version 4: the id of an agent's session, made by `run` and offered to
/// the agent as `{agent_session}` (DEC-0045).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AgentSessionId(String);

/// Why a text is no agent session id.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0:?} is not a UUID in lowercase hexadecimal, like 123e4567-e89b-42d3-a456-426614174000")]
pub struct AgentSessionIdError(String);

impl AgentSessionId {
    /// The UUID v4 made of 16 random bytes: the version and variant bits are set, the
    /// rest is kept. The caller draws the bytes, since the model does no I/O.
    pub fn from_random(mut bytes: [u8; 16]) -> Self {
        if let Some(byte) = bytes.get_mut(6) {
            *byte = (*byte & 0x0f) | 0x40;
        }
        if let Some(byte) = bytes.get_mut(8) {
            *byte = (*byte & 0x3f) | 0x80;
        }
        let mut text = String::with_capacity(36);
        for (index, byte) in bytes.iter().enumerate() {
            if matches!(index, 4 | 6 | 8 | 10) {
                text.push('-');
            }
            text.push_str(&format!("{byte:02x}"));
        }
        Self(text)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for AgentSessionId {
    type Error = AgentSessionIdError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let groups: Vec<&str> = text.split('-').collect();
        let lengths: Vec<usize> = groups.iter().map(|group| group.len()).collect();
        let hex = text
            .chars()
            .all(|c| c == '-' || c.is_ascii_digit() || ('a'..='f').contains(&c));
        if lengths == [8, 4, 4, 4, 12] && hex {
            Ok(Self(text))
        } else {
            Err(AgentSessionIdError(text))
        }
    }
}

impl From<AgentSessionId> for String {
    fn from(id: AgentSessionId) -> Self {
        id.0
    }
}

impl std::str::FromStr for AgentSessionId {
    type Err = AgentSessionIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::try_from(text.to_owned())
    }
}

impl fmt::Display for AgentSessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Why a session cannot start.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SessionError {
    #[error("a session runs an agent role, not {role}")]
    NotAnAgent { role: Role },
    #[error("a triage session has no mission: start it with Session::for_triage")]
    TriageHasNoMission,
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
        if role == Role::Triage {
            return Err(SessionError::TriageHasNoMission);
        }
        Self::build(
            id,
            Some(mission),
            role,
            host.into(),
            started_at,
            interval_seconds,
        )
    }

    /// The triage agent's session: bound to the project, so it has no mission (DEC-0114).
    pub fn for_triage(
        id: SessionId,
        host: impl Into<String>,
        started_at: Timestamp,
        interval_seconds: u64,
    ) -> Result<Self, SessionError> {
        Self::build(
            id,
            None,
            Role::Triage,
            host.into(),
            started_at,
            interval_seconds,
        )
    }

    fn build(
        id: SessionId,
        mission: Option<MissionId>,
        role: Role,
        host: String,
        started_at: Timestamp,
        interval_seconds: u64,
    ) -> Result<Self, SessionError> {
        if interval_seconds == 0 {
            return Err(SessionError::ZeroInterval);
        }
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
            agent_session: None,
            resumed: None,
            round: None,
            cost: None,
        })
    }

    /// The same session with the agent session id `run` gave it and, when it resumed an
    /// earlier agent session, that one's id.
    #[must_use]
    pub fn with_agent_session(
        self,
        agent_session: AgentSessionId,
        resumed: Option<AgentSessionId>,
    ) -> Self {
        Self {
            agent_session: Some(agent_session),
            resumed,
            ..self
        }
    }

    /// The same session with the mission's fix round when it started.
    #[must_use]
    pub fn with_round(self, round: u8) -> Self {
        Self {
            round: Some(round),
            ..self
        }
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
    Heartbeat {
        at: Timestamp,
    },
    Ended {
        at: Timestamp,
        how: Ending,
    },
    Lost {
        at: Timestamp,
    },
    /// The cost of the session, written once; a second one replaces it. It may follow the end.
    Costed {
        at: Timestamp,
        cost: SessionCost,
    },
}

impl Snapshot for Session {
    type Event = SessionEvent;

    fn apply(&self, event: &SessionEvent) -> Result<Self, Refusal> {
        // An agent may end its own session before the runner has read its telemetry, so the
        // cost is the one event a session takes after its end.
        if self.end.is_some() && !matches!(event, SessionEvent::Costed { .. }) {
            return Err(Refusal::SessionOver { session: self.id });
        }
        let at = match event {
            SessionEvent::Heartbeat { at }
            | SessionEvent::Ended { at, .. }
            | SessionEvent::Lost { at }
            | SessionEvent::Costed { at, .. } => *at,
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
            SessionEvent::Costed { cost, .. } => {
                // The end fixes the last heartbeat: a later cost does not move it past.
                if self.end.is_none() {
                    next.last_heartbeat = at;
                }
                next.cost = Some(cost.clone());
            }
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
        // Only the triage agent is bound to the project; the role's own variant is tested, not
        // the others, so a new role starts as a mission's role.
        match (self.role == Role::Triage, self.mission.is_some()) {
            (true, true) => return Err(SnapshotIssue::SessionTriageWithMission { session }),
            (false, false) => {
                return Err(SnapshotIssue::SessionWithoutMission {
                    session,
                    role: self.role,
                });
            }
            (true, false) | (false, true) => {}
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
