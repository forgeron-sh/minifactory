//! The pure rule that says what a mission's next step is. The server calls it after each
//! write (DEC-0110); the CLI has no loop of its own any more.

mod job;

pub use job::{
    Account, Billing, DEFAULT_AGENT_TOOL, HEARTBEAT_SECONDS, Isolation, JobKind, JobKindError,
    LEASE_SECONDS, MAX_JOB_FAILURES, Needs, Offer, Pick, Pool, budget_micros, job_for, missing,
    month_start, triage_batch, triage_due, triage_job,
};

use crate::{MissionId, MissionSnapshot, MissionState, Role};

/// Who has the next step on a mission, read from its board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// A session of this agent role has the next step.
    Agent(Role),
    /// The coder's milestones are under way.
    Milestones,
    /// A human decides.
    Human,
    /// A human holds it and releases it (DEC-0025).
    Held,
    /// Nothing is left to do.
    Closed,
}

/// Whose turn it is on `mission`. The round tells a fix round from the milestones: a
/// mission back to running after a verdict has a round, so its last verdict was not valid.
pub fn turn(mission: &MissionSnapshot) -> Turn {
    match mission.state {
        MissionState::Draft => Turn::Agent(Role::Author),
        MissionState::Ready => Turn::Agent(Role::Coder),
        // A merge round is the coder's, worked like a fix round (DEC-0042).
        MissionState::Running if mission.merge_fix.is_some() => Turn::Agent(Role::Coder),
        MissionState::Running if mission.round == 0 => Turn::Milestones,
        MissionState::Running => Turn::Agent(Role::Fixer),
        MissionState::Review => Turn::Agent(Role::Reviewer),
        // The server drives checks, and a human approves at `human`: no agent has a turn.
        MissionState::Checks | MissionState::Human | MissionState::Problem => Turn::Human,
        MissionState::Held => Turn::Held,
        MissionState::Done | MissionState::Abandoned => Turn::Closed,
    }
}

/// Why a held mission stops the flow, in the plain form: the model has no output form, and
/// the server's answer is read by programs.
fn held_why(mission: &MissionSnapshot) -> String {
    let reason = mission
        .held
        .as_ref()
        .map_or("no reason recorded", |hold| hold.reason.as_str());
    format!("{} held: {reason}", mission.mission.id)
}

/// What to run for a held mission: only a release leaves `held` (DEC-0025), then the run.
fn held_fix(id: MissionId) -> String {
    format!("minifactory mission release {id}, then minifactory run {id}")
}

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
    Stop(Stop),
}

/// The next step on `snapshot`, given the last session launched. A session that left the
/// state and the round as they were stops the run: relaunching blind could loop.
pub fn next_step(snapshot: &MissionSnapshot, last: Option<Launched>) -> Step {
    let id = snapshot.mission.id;
    let board = format!("minifactory show {id}");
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
            Role::Author | Role::Human(_) | Role::Policy => stop(
                "a draft is written and validated by the human first",
                format!("minifactory mission ready {id}"),
            ),
            // Never a mission's turn: the triage agent is bound to the project (DEC-0114).
            Role::Triage => stop("the triage agent has no turn on a mission", board),
        },
        // Milestones under way at the start of a run are resumed; after a session of this
        // run they are something the human looks at before more sessions are spent.
        Turn::Milestones => match last {
            None => Step::Launch(Role::Coder),
            Some(_) => stop("the coder ended with milestones under way", board),
        },
        Turn::Human => stop(
            "a human decides",
            format!("minifactory mission resolve {id} done|abandoned"),
        ),
        Turn::Held => stop(&held_why(snapshot), held_fix(id)),
        Turn::Closed => match snapshot.state {
            // The server merges a done mission's change (DEC-0064): no session has a turn.
            MissionState::Done => stop("the server merges the change", board),
            MissionState::Abandoned => stop("abandoned", board),
            // `turn` closes only these two; any other state would be a mission to look at.
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Problem
            | MissionState::Held => stop("the mission is not closed", board),
        },
    }
}

#[cfg(test)]
mod tests;
