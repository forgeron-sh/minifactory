use std::collections::VecDeque;

use minifactory_model::flow::Hold;
use minifactory_model::{Mission, MissionId, MissionSnapshot, MissionState};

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

#[test]
fn a_done_mission_merges() {
    assert_eq!(
        next_step(&snapshot(MissionState::Done, 0), None),
        Step::Merge
    );
    assert_eq!(
        next_step(&snapshot(MissionState::Done, 2), None),
        Step::Merge
    );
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
        assert_eq!(
            next_step(
                &snapshot(MissionState::Done, round),
                launched(Role::Reviewer, MissionState::Review, round)
            ),
            Step::Merge,
            "round {round}"
        );
    }
}

// The loop.

/// Ports that play a script: each launch moves the board to the next snapshot.
struct Script {
    boards: VecDeque<MissionSnapshot>,
    current: MissionSnapshot,
    launches: Vec<Role>,
    merges: usize,
    after: After,
    refuse_merge: bool,
    /// How many merges conflict and reopen the mission before one succeeds.
    reopen: usize,
    /// The launches after which an interrupt has arrived; 0 is before the first.
    interrupted_after: Option<usize>,
}

impl Script {
    fn new(first: MissionSnapshot, later: Vec<MissionSnapshot>) -> Self {
        Self {
            boards: later.into(),
            current: first,
            launches: Vec::new(),
            merges: 0,
            after: After::Continue,
            refuse_merge: false,
            reopen: 0,
            interrupted_after: None,
        }
    }
}

impl Ports for Script {
    fn interrupted(&mut self) -> bool {
        self.interrupted_after
            .is_some_and(|after| self.launches.len() >= after)
    }

    fn read(&mut self) -> Result<MissionSnapshot> {
        Ok(self.current.clone())
    }

    fn launch(&mut self, role: Role) -> Result<After> {
        self.launches.push(role);
        if let Some(next) = self.boards.pop_front() {
            self.current = next;
        }
        Ok(self.after.clone())
    }

    fn merge(&mut self) -> Result<MergeEnd> {
        self.merges += 1;
        if self.refuse_merge {
            return Ok(MergeEnd::Stopped(Stop {
                reason: "the check boom failed".to_owned(),
                next: format!("minifactory run {ID}"),
            }));
        }
        if self.reopen > 0 {
            self.reopen -= 1;
            if let Some(next) = self.boards.pop_front() {
                self.current = next;
            }
            return Ok(MergeEnd::Reopened);
        }
        Ok(MergeEnd::Merged)
    }
}

#[test]
fn the_loop_carries_a_ready_mission_to_its_merge() {
    let mut script = Script::new(
        snapshot(MissionState::Ready, 0),
        vec![
            snapshot(MissionState::Review, 0),
            snapshot(MissionState::Done, 0),
        ],
    );
    let outcome = drive(id(), &mut script).unwrap();
    assert_eq!(outcome, Outcome::Merged);
    assert_eq!(script.launches, [Role::Coder, Role::Reviewer]);
    assert_eq!(script.merges, 1);
}

#[test]
fn the_loop_launches_at_most_eight_sessions() {
    // A board that always moves, so only the bound can stop the loop: review, then a
    // new round, forever.
    let mut boards = Vec::new();
    for round in 1..=20 {
        boards.push(snapshot(MissionState::Running, round));
        boards.push(snapshot(MissionState::Review, round));
    }
    let mut script = Script::new(snapshot(MissionState::Review, 0), boards);
    let outcome = drive(id(), &mut script).unwrap();
    assert_eq!(script.launches.len(), MAX_SESSIONS);
    assert_eq!(script.merges, 0);
    match outcome {
        Outcome::Stopped(stop) => {
            assert_eq!(stop.reason, "more than 8 sessions");
            assert_next(&stop, "minifactory show");
        }
        Outcome::Merged => panic!("merged"),
    }
}

#[test]
fn a_merge_after_the_eighth_session_is_not_a_ninth_session() {
    let mut boards = Vec::new();
    for round in 1..=3 {
        boards.push(snapshot(MissionState::Running, round));
        boards.push(snapshot(MissionState::Review, round));
    }
    // Eight launches in all: the review at round 0, then three fix and review pairs
    // (seven), and the coder's first session before them.
    let mut first = vec![snapshot(MissionState::Review, 0)];
    first.extend(boards);
    first.push(snapshot(MissionState::Done, 3));
    let mut script = Script::new(snapshot(MissionState::Ready, 0), first);
    let outcome = drive(id(), &mut script).unwrap();
    assert_eq!(script.launches.len(), MAX_SESSIONS);
    assert_eq!(outcome, Outcome::Merged);
    assert_eq!(script.merges, 1);
}

#[test]
fn the_loop_stops_at_a_problem_after_the_eight_sessions_of_the_rounds() {
    let mut later = vec![snapshot(MissionState::Review, 0)];
    for round in 1..=3 {
        later.push(snapshot(MissionState::Running, round));
        later.push(snapshot(MissionState::Review, round));
    }
    later.push(snapshot(MissionState::Problem, 3));
    let mut script = Script::new(snapshot(MissionState::Ready, 0), later);
    let outcome = drive(id(), &mut script).unwrap();
    assert_eq!(script.launches.len(), MAX_SESSIONS);
    match outcome {
        Outcome::Stopped(stop) => assert_eq!(stop.reason, "a human decides"),
        Outcome::Merged => panic!("merged"),
    }
}

#[test]
fn merge_is_called_only_for_a_done_mission() {
    for state in [
        MissionState::Draft,
        MissionState::Ready,
        MissionState::Running,
        MissionState::Review,
        MissionState::Problem,
        MissionState::Abandoned,
        MissionState::Held,
    ] {
        // No launch moves the board, so the loop stops by itself after at most one.
        let mut script = Script::new(snapshot(state, 0), Vec::new());
        drive(id(), &mut script).unwrap();
        assert_eq!(script.merges, 0, "{state:?}");
    }
}

#[test]
fn a_mission_that_does_not_move_is_launched_once() {
    let mut script = Script::new(snapshot(MissionState::Ready, 0), Vec::new());
    let outcome = drive(id(), &mut script).unwrap();
    assert_eq!(script.launches, [Role::Coder]);
    match outcome {
        Outcome::Stopped(stop) => {
            assert_eq!(stop.reason, "the coder ended without moving the mission");
        }
        Outcome::Merged => panic!("merged"),
    }
}

#[test]
fn a_stop_after_a_session_launches_nothing_more() {
    let mut script = Script::new(
        snapshot(MissionState::Ready, 0),
        vec![snapshot(MissionState::Review, 0)],
    );
    let stop = Stop {
        reason: "interrupted".to_owned(),
        next: format!("minifactory run {ID}"),
    };
    script.after = After::Stop(stop.clone());
    let outcome = drive(id(), &mut script).unwrap();
    assert_eq!(outcome, Outcome::Stopped(stop));
    assert_eq!(script.launches, [Role::Coder]);
    assert_eq!(script.merges, 0);
}

#[test]
fn a_refused_merge_is_a_stop() {
    let mut script = Script::new(snapshot(MissionState::Done, 0), Vec::new());
    script.refuse_merge = true;
    let outcome = drive(id(), &mut script).unwrap();
    assert_eq!(script.merges, 1);
    assert!(script.launches.is_empty());
    match outcome {
        Outcome::Stopped(stop) => assert_eq!(stop.reason, "the check boom failed"),
        Outcome::Merged => panic!("merged"),
    }
}

// Fix round 1, item 1.1: an interrupt at any moment of the run.

fn assert_interrupted(outcome: &Outcome) {
    match outcome {
        Outcome::Stopped(stop) => {
            assert_eq!(stop.reason, "interrupted");
            assert_next(stop, "minifactory run");
        }
        Outcome::Merged => panic!("merged"),
    }
}

#[test]
fn an_interrupt_after_a_session_that_moved_the_mission_launches_nothing_more() {
    let mut script = Script::new(
        snapshot(MissionState::Ready, 0),
        vec![snapshot(MissionState::Review, 0)],
    );
    script.interrupted_after = Some(1);
    let outcome = drive(id(), &mut script).unwrap();
    assert_interrupted(&outcome);
    assert_eq!(script.launches, [Role::Coder]);
    assert_eq!(script.merges, 0);
}

#[test]
fn an_interrupt_after_the_review_that_made_the_mission_done_merges_nothing() {
    let mut script = Script::new(
        snapshot(MissionState::Review, 0),
        vec![snapshot(MissionState::Done, 0)],
    );
    script.interrupted_after = Some(1);
    let outcome = drive(id(), &mut script).unwrap();
    assert_interrupted(&outcome);
    assert_eq!(script.launches, [Role::Reviewer]);
    assert_eq!(script.merges, 0);
}

#[test]
fn an_interrupt_before_the_first_launch_launches_nothing() {
    let mut script = Script::new(snapshot(MissionState::Ready, 0), Vec::new());
    script.interrupted_after = Some(0);
    let outcome = drive(id(), &mut script).unwrap();
    assert_interrupted(&outcome);
    assert!(script.launches.is_empty());
}

#[test]
fn an_interrupt_before_the_merge_of_a_done_mission_merges_nothing() {
    let mut script = Script::new(snapshot(MissionState::Done, 0), Vec::new());
    script.interrupted_after = Some(0);
    let outcome = drive(id(), &mut script).unwrap();
    assert_interrupted(&outcome);
    assert_eq!(script.merges, 0);
}

// Item 1.2: every stop has a next command.

#[test]
fn a_merge_failure_without_a_fix_gets_the_merge_command_as_next() {
    let failure = Failure::new("cannot merge MIS-0007", "git worktree refused", None);
    let stop = stop_of(&failure, &format!("minifactory merge {ID}"));
    assert_eq!(stop.reason, "git worktree refused");
    assert_eq!(stop.next, format!("minifactory merge {ID}"));
}

#[test]
fn a_merge_failure_with_a_fix_keeps_it() {
    let failure = Failure::new(
        "cannot merge MIS-0007",
        "conflict",
        Some("resolve it, then minifactory merge MIS-0007 again".to_owned()),
    );
    let stop = stop_of(&failure, &format!("minifactory merge {ID}"));
    assert_eq!(
        stop.next,
        "resolve it, then minifactory merge MIS-0007 again"
    );
}

// MIS-0064: a merge that conflicts reopens the mission for a merge round (DEC-0042).

/// A mission in an open merge round, after `round` rounds of fix.
fn merging(round: u8) -> MissionSnapshot {
    MissionSnapshot {
        merge_rounds: 1,
        merge_fix: Some(minifactory_model::FixId::new(1)),
        ..snapshot(MissionState::Running, round)
    }
}

#[test]
fn a_merge_round_launches_the_coder_and_never_the_fixer_at_every_round() {
    for round in 0..=3 {
        assert_eq!(
            next_step(&merging(round), None),
            Step::Launch(Role::Coder),
            "round {round}"
        );
        // After the coder's session left it as it was, the run stops.
        let last = launched(Role::Coder, MissionState::Running, round);
        assert!(matches!(next_step(&merging(round), last), Step::Stop(_)));
    }
}

#[test]
fn a_conflict_sends_the_mission_to_its_coder_and_its_reviewer_then_merges_again() {
    let mut script = Script::new(
        snapshot(MissionState::Done, 0),
        vec![
            merging(0),
            snapshot(MissionState::Review, 0),
            snapshot(MissionState::Done, 0),
        ],
    );
    script.reopen = 1;
    assert_eq!(drive(id(), &mut script).unwrap(), Outcome::Merged);
    assert_eq!(script.launches, [Role::Coder, Role::Reviewer]);
    assert_eq!(script.merges, 2);
}

#[test]
fn the_sessions_of_two_merge_rounds_come_on_top_of_the_eight_of_the_rounds() {
    let mut boards = vec![snapshot(MissionState::Review, 0)];
    for round in 1..=3 {
        boards.push(snapshot(MissionState::Running, round));
        boards.push(snapshot(MissionState::Review, round));
    }
    boards.push(snapshot(MissionState::Done, 3));
    for _ in 0..2 {
        boards.extend([
            merging(3),
            snapshot(MissionState::Review, 3),
            snapshot(MissionState::Done, 3),
        ]);
    }
    let mut script = Script::new(snapshot(MissionState::Ready, 0), boards);
    script.reopen = 2;
    assert_eq!(drive(id(), &mut script).unwrap(), Outcome::Merged);
    assert_eq!(script.launches.len(), MAX_SESSIONS + 4);
    assert_eq!(script.merges, 3);
}

#[test]
fn a_merge_that_keeps_reopening_the_mission_ends_the_run() {
    let mut script = Script::new(
        snapshot(MissionState::Done, 0),
        vec![
            merging(0),
            snapshot(MissionState::Review, 0),
            snapshot(MissionState::Done, 0),
            merging(0),
            snapshot(MissionState::Review, 0),
            snapshot(MissionState::Done, 0),
            merging(0),
        ],
    );
    script.reopen = 9;
    match drive(id(), &mut script).unwrap() {
        Outcome::Stopped(stop) => assert_eq!(stop.reason, "more than 2 merge rounds"),
        Outcome::Merged => panic!("merged"),
    }
    assert_eq!(script.merges, 3);
}

#[test]
fn a_step_that_conflicts_ends_with_the_coder_next() {
    let mut script = Script::new(snapshot(MissionState::Done, 0), vec![merging(0)]);
    script.reopen = 1;
    assert_eq!(
        drive_step(id(), &mut script).unwrap(),
        StepEnd::Ran(Next::Step)
    );
    assert!(script.launches.is_empty());
}
