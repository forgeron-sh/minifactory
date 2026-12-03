//! The launch of a steward session between two missions (DEC-0051): what `orchestrate`
//! decides after a carried mission, and what it reports.

use std::num::NonZeroU32;

use minifactory_model::rule::StewardDue;
use minifactory_model::{MissionId, SessionId};
use serde_json::{Value, json};

/// What `orchestrate` does about the steward after a mission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Decision {
    /// Not due: nothing is said.
    Nothing,
    Launch,
    /// Due, and not launched: `cause` is one line.
    NotLaunched {
        cause: String,
    },
}

/// The decision, from the answer of `steward_due` and whether an earlier attempt of this
/// run recorded no session.
pub(super) fn decide(every: NonZeroU32, due: &StewardDue, earlier_recorded_none: bool) -> Decision {
    let _ = (every, due, earlier_recorded_none);
    Decision::Nothing
}

/// What was said after one mission: the session launched, or why none was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    pub after: MissionId,
    pub outcome: Result<SessionId, String>,
}

impl Entry {
    pub(super) fn line(&self) -> String {
        let _ = &self.outcome;
        String::new()
    }

    pub(super) fn json(&self) -> Value {
        json!({})
    }
}

#[cfg(test)]
mod tests;
