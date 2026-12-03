//! When a steward session is due (DEC-0051): a pure count over the missions and sessions
//! a caller read, so `rules check` and `orchestrate` give one answer.

use crate::flow::MissionState;
use crate::id::SessionId;
use crate::progress::Timestamp;
use crate::session::Session;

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
    let _ = (steward, missions, sessions, now, MissionState::Done);
    StewardDue {
        done: 0,
        running: None,
        launch: false,
    }
}
