//! `minifactory orchestrate`: one mission carried from ready to merged, one session at a
//! time (DEC-0021). The rule that says what comes next is pure; the loop that applies it
//! reaches the world only through [`Ports`].

use anyhow::Result;
use minifactory_model::{MissionId, MissionSnapshot, MissionState, Role};

/// The most sessions one run launches: the coder, four reviews and three fixers.
pub const MAX_SESSIONS: usize = 8;

/// What a mission's board said at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    pub state: MissionState,
    pub round: u8,
}

impl Seen {
    pub const fn of(snapshot: &MissionSnapshot) -> Self {
        Self {
            state: snapshot.state,
            round: snapshot.round,
        }
    }
}

/// The last session launched, and what the board said before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Launched {
    pub role: Role,
    pub before: Seen,
}

/// Why the orchestrator stops, and the command the human runs next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stop {
    pub reason: String,
    pub next: String,
}

/// What to do next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Launch(Role),
    Merge,
    Stop(Stop),
}

/// The next step on `snapshot`, given the last session launched.
pub fn next_step(snapshot: &MissionSnapshot, last: Option<Launched>) -> Step {
    let _ = (snapshot, last);
    Step::Stop(Stop {
        reason: "not written".to_owned(),
        next: String::new(),
    })
}

/// What happened after a session, when the loop goes on or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum After {
    Continue,
    Stop(Stop),
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Merged,
    Stopped(Stop),
}

/// What the loop needs from the world.
pub trait Ports {
    /// The mission's board, read afresh.
    fn read(&mut self) -> Result<MissionSnapshot>;
    /// Runs the session of `role` to its end and says whether to go on.
    fn launch(&mut self, role: Role) -> Result<After>;
    /// Merges the mission: its stop when the merge is refused.
    fn merge(&mut self) -> Result<std::result::Result<(), Stop>>;
}

/// Applies [`next_step`] until the mission merges or a stop.
pub fn drive(id: MissionId, ports: &mut impl Ports) -> Result<Outcome> {
    let _ = (id, ports);
    Ok(Outcome::Stopped(Stop {
        reason: "not written".to_owned(),
        next: String::new(),
    }))
}

#[cfg(test)]
mod tests;
