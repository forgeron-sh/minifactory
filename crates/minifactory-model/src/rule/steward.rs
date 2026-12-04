//! When a steward session is due (DEC-0051): a pure count over the missions and sessions
//! a caller read, so `rules check` and `orchestrate` give one answer.

use crate::id::SessionId;
use crate::progress::Timestamp;
use crate::role::Role;
use crate::session::{Session, SessionEnd, SessionState};

use super::{MissionFacts, Steward};

/// Whether a steward is due, and what the answer rests on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StewardDue {
    /// Missions done since the last steward session ended.
    pub done: u32,
    /// The lowest-numbered steward session that is running.
    pub running: Option<SessionId>,
    pub launch: bool,
}

pub fn steward_due(
    steward: &Steward,
    missions: &[MissionFacts],
    sessions: &[Session],
    now: Timestamp,
) -> StewardDue {
    let mut stewards = sessions
        .iter()
        .filter(|session| session.role == Role::Steward);
    let base = stewards
        .clone()
        .filter_map(|session| session.end.map(SessionEnd::at))
        .max();
    let running = stewards
        .by_ref()
        .filter(|session| session.state(now) == SessionState::Running)
        .map(|session| session.id)
        .min();
    // Strictly after, as `missions_since` counts: a mission is never on both sides of an end.
    let done = missions
        .iter()
        .filter_map(|mission| mission.done_at)
        .filter(|done_at| base.is_none_or(|base| *done_at > base))
        .count();
    let done = u32::try_from(done).unwrap_or(u32::MAX);
    StewardDue {
        done,
        running,
        launch: running.is_none() && done >= steward.every.get(),
    }
}
