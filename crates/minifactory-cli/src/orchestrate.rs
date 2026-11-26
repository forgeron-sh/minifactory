//! `minifactory orchestrate`: one mission carried from ready to merged, one session at a
//! time (DEC-0021). The rule that says what comes next is pure; the loop that applies it
//! reaches the world only through [`Ports`].

use anyhow::Result;
use minifactory_model::{MissionId, MissionSnapshot, MissionState, Role};

use crate::run::{Turn, turn};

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

/// The next step on `snapshot`, given the last session launched. A session that left the
/// state and the round as they were stops the run: relaunching blind could loop.
pub fn next_step(snapshot: &MissionSnapshot, last: Option<Launched>) -> Step {
    let id = snapshot.mission.id;
    let board = format!("minifactory board {id}");
    let stop = |reason: &str, next: String| {
        Step::Stop(Stop {
            reason: reason.to_owned(),
            next,
        })
    };
    match turn(snapshot) {
        Turn::Agent(role) => match role {
            Role::Coder | Role::Reviewer | Role::Fixer => {
                match last.filter(|last| last.before == Seen::of(snapshot)) {
                    Some(unmoved) => Step::Stop(Stop {
                        reason: format!("the {} ended without moving the mission", unmoved.role),
                        next: board,
                    }),
                    None => Step::Launch(role),
                }
            }
            Role::Author | Role::Human(_) => stop(
                "a draft is written and validated by the human first",
                format!("minifactory mission ready {id}"),
            ),
        },
        Turn::Milestones => stop("the coder ended with milestones under way", board),
        Turn::Human => stop(
            "a human decides",
            format!("minifactory mission resolve {id} done|abandoned"),
        ),
        Turn::Closed => match snapshot.state {
            MissionState::Done => Step::Merge,
            MissionState::Abandoned => stop("abandoned", board),
            // `turn` closes only these two; any other state would be a mission to look at.
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Running
            | MissionState::Review
            | MissionState::Problem => stop("the mission is not closed", board),
        },
    }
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

/// Applies [`next_step`] until the mission merges or a stop. Every pass either ends the
/// run or launches a session, and at most [`MAX_SESSIONS`] launch, so it always ends.
pub fn drive(id: MissionId, ports: &mut impl Ports) -> Result<Outcome> {
    let mut last = None;
    let mut launched = 0_usize;
    loop {
        let snapshot = ports.read()?;
        match next_step(&snapshot, last) {
            Step::Stop(stop) => return Ok(Outcome::Stopped(stop)),
            Step::Merge => {
                return Ok(match ports.merge()? {
                    Ok(()) => Outcome::Merged,
                    Err(stop) => Outcome::Stopped(stop),
                });
            }
            Step::Launch(role) => {
                if launched >= MAX_SESSIONS {
                    return Ok(Outcome::Stopped(Stop {
                        reason: format!("more than {MAX_SESSIONS} sessions"),
                        next: format!("minifactory board {id}"),
                    }));
                }
                launched = launched.saturating_add(1);
                last = Some(Launched {
                    role,
                    before: Seen::of(&snapshot),
                });
                match ports.launch(role)? {
                    After::Continue => {}
                    After::Stop(stop) => return Ok(Outcome::Stopped(stop)),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
