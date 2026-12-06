use crate::flow::Hold;
use crate::{Mission, MissionId, MissionSnapshot, MissionState, Role};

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
        route: None,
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
