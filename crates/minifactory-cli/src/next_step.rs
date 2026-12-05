//! The pure rule that says what a mission's next step is. The loop that applied it was
//! `run` and `orchestrate`, which DEC-0110 retires: the server's orchestrator will use it
//! once it lives in the model.

use minifactory_model::{MissionSnapshot, MissionState, Role};

use crate::run::{Turn, held_fix, held_why, turn};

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
            Role::Author | Role::Human(_) => stop(
                "a draft is written and validated by the human first",
                format!("minifactory mission ready {id}"),
            ),
            // Never a mission's turn: the steward is bound to the project (DEC-0051).
            Role::Steward => stop("the steward has no turn on a mission", board),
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
mod tests {
    use minifactory_model::flow::Hold;
    use minifactory_model::{Mission, MissionId};

    use super::*;

    const ID: &str = "MIS-0007";

    fn id() -> MissionId {
        MissionId::new(7)
    }

    fn snapshot(state: MissionState, round: u8) -> MissionSnapshot {
        MissionSnapshot {
            mission: Mission::new(id(), "Orchestrated"),
            state,
            round,
            held: None,
            round_fixes: Vec::new(),
            merge_rounds: 0,
            merge_fix: None,
            change_open: false,
        }
    }

    fn launched(role: Role, state: MissionState, round: u8) -> Option<Launched> {
        Some(Launched {
            role,
            before: Seen { state, round },
        })
    }

    fn stopped(step: Step) -> Stop {
        match step {
            Step::Stop(stop) => stop,
            other => panic!("expected a stop, got {other:?}"),
        }
    }

    /// A stop names what to do next as a command on this mission.
    fn assert_next(stop: &Stop, command: &str) {
        assert!(
            stop.next.starts_with(command),
            "next {:?} does not start with {command:?}",
            stop.next
        );
        assert!(stop.next.contains(ID), "{:?} does not name {ID}", stop.next);
    }

    // Milestone 1: whose turn, as a step.

    #[test]
    fn each_agent_turn_launches_its_role() {
        for (state, role) in [
            (MissionState::Ready, Role::Coder),
            (MissionState::Review, Role::Reviewer),
        ] {
            assert_eq!(
                next_step(&snapshot(state, 0), None),
                Step::Launch(role),
                "{state:?}"
            );
        }
    }

    #[test]
    fn a_fix_round_launches_the_fixer_at_every_round() {
        for round in 1..=3 {
            assert_eq!(
                next_step(&snapshot(MissionState::Running, round), None),
                Step::Launch(Role::Fixer),
                "round {round}"
            );
        }
    }

    /// The server does the merge, so no session starts.
    #[test]
    fn a_done_mission_merges() {
        for round in [0, 2] {
            let stop = stopped(next_step(&snapshot(MissionState::Done, round), None));
            assert_eq!(stop.reason, "the server merges the change");
        }
    }

    #[test]
    fn an_abandoned_mission_stops() {
        let stop = stopped(next_step(&snapshot(MissionState::Abandoned, 0), None));
        assert_eq!(stop.reason, "abandoned");
        assert_next(&stop, "minifactory show");
    }

    #[test]
    fn a_problem_mission_stops_for_a_human() {
        for round in [0, 3] {
            let stop = stopped(next_step(&snapshot(MissionState::Problem, round), None));
            assert_eq!(stop.reason, "a human decides", "round {round}");
            assert_next(&stop, "minifactory mission resolve");
        }
    }

    #[test]
    fn a_held_mission_stops_with_its_reason_and_the_release() {
        for round in [0, 3] {
            let held = MissionSnapshot {
                held: Some(Hold {
                    from: MissionState::Done,
                    round,
                    reason: "the merge had a conflict".to_owned(),
                    next: "minifactory merge MIS-0007".to_owned(),
                }),
                ..snapshot(MissionState::Held, round)
            };
            let stop = stopped(next_step(&held, None));
            // Held first, then the reason (the plain form, as under the test runner).
            assert_eq!(
                stop.reason, "MIS-0007 held: the merge had a conflict",
                "round {round}"
            );
            assert_eq!(
                stop.next, "minifactory mission release MIS-0007, then minifactory run MIS-0007",
                "round {round}"
            );
            // Neither a session nor a merge follows, whatever the last session did.
            let last = launched(Role::Reviewer, MissionState::Held, round);
            assert!(matches!(next_step(&held, last), Step::Stop(_)));
        }
    }

    #[test]
    fn a_draft_stops_for_its_validation() {
        let stop = stopped(next_step(&snapshot(MissionState::Draft, 0), None));
        assert_eq!(
            stop.reason,
            "a draft is written and validated by the human first"
        );
        assert_next(&stop, "minifactory");
    }

    #[test]
    fn running_at_round_zero_launches_the_coder_when_the_run_has_launched_nothing() {
        assert_eq!(
            next_step(&snapshot(MissionState::Running, 0), None),
            Step::Launch(Role::Coder)
        );
    }

    #[test]
    fn running_at_round_zero_stops_after_a_coder_session_that_moved_the_mission() {
        let stop = stopped(next_step(
            &snapshot(MissionState::Running, 0),
            launched(Role::Coder, MissionState::Ready, 0),
        ));
        assert_eq!(stop.reason, "the coder ended with milestones under way");
    }

    #[test]
    fn an_unmoved_mission_stops_for_each_agent_role() {
        for (role, state, round) in [
            (Role::Coder, MissionState::Ready, 0),
            (Role::Reviewer, MissionState::Review, 0),
            (Role::Reviewer, MissionState::Review, 3),
            (Role::Fixer, MissionState::Running, 1),
            (Role::Fixer, MissionState::Running, 2),
            (Role::Fixer, MissionState::Running, 3),
        ] {
            let stop = stopped(next_step(
                &snapshot(state, round),
                launched(role, state, round),
            ));
            assert_eq!(
                stop.reason,
                format!("the {role} ended without moving the mission"),
                "{role} {state:?} {round}"
            );
            assert_next(&stop, "minifactory show");
        }
    }

    #[test]
    fn a_new_round_in_the_same_state_is_a_move() {
        // A reviewer that refused: back to running, a round opened.
        assert_eq!(
            next_step(
                &snapshot(MissionState::Running, 2),
                launched(Role::Fixer, MissionState::Running, 1)
            ),
            Step::Launch(Role::Fixer)
        );
        assert_eq!(
            next_step(
                &snapshot(MissionState::Running, 1),
                launched(Role::Reviewer, MissionState::Review, 0)
            ),
            Step::Launch(Role::Fixer)
        );
        assert_eq!(
            next_step(
                &snapshot(MissionState::Review, 1),
                launched(Role::Fixer, MissionState::Running, 1)
            ),
            Step::Launch(Role::Reviewer)
        );
    }

    #[test]
    fn a_done_mission_after_a_review_merges() {
        for round in [0, 3] {
            let stop = stopped(next_step(
                &snapshot(MissionState::Done, round),
                launched(Role::Reviewer, MissionState::Review, round),
            ));
            assert_eq!(stop.reason, "the server merges the change", "round {round}");
        }
    }
}
