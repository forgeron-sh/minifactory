use minifactory_model::{Mission, MissionSnapshot, MissionState, Question, Role, SessionId};

use super::*;

fn id(number: u32) -> MissionId {
    MissionId::new(number)
}

fn at(seconds: u64) -> Option<Timestamp> {
    Some(Timestamp::from_unix_seconds(seconds))
}

fn candidate(number: u32, state: MissionState, validated: Option<Timestamp>) -> Candidate {
    Candidate {
        snapshot: MissionSnapshot {
            mission: Mission::new(id(number), "Queued"),
            state,
            round: 0,
            held: None,
            round_fixes: Vec::new(),
            merge_rounds: 0,
            merge_fix: None,
            change_open: false,
            route: None,
        },
        validated,
        merged: false,
    }
}

fn merged(number: u32, state: MissionState, validated: Option<Timestamp>) -> Candidate {
    Candidate {
        merged: true,
        ..candidate(number, state, validated)
    }
}

/// An open question of `role` on mission `number`.
fn question(number: u32, mission: u32, role: Role) -> Question {
    Question::ask(
        format!("QST-{number:04}").parse().unwrap(),
        id(mission),
        SessionId::new(1),
        role,
        "Which name?\nMore text.",
        Vec::new(),
        Timestamp::from_unix_seconds(10),
    )
    .unwrap()
}

fn numbers(queue: &[MissionId]) -> Vec<u32> {
    queue.iter().map(|id| id.number()).collect()
}

// Milestone 1: the queue.

#[test]
fn missions_validated_out_of_number_order_queue_by_validation_time() {
    let candidates = [
        candidate(1, MissionState::Ready, at(300)),
        candidate(2, MissionState::Ready, at(100)),
        candidate(3, MissionState::Ready, at(200)),
    ];
    assert_eq!(numbers(&build(&candidates, &[])), [2, 3, 1]);
}

#[test]
fn a_tie_on_validation_time_goes_to_the_lower_number() {
    let candidates = [
        candidate(5, MissionState::Ready, at(100)),
        candidate(3, MissionState::Ready, at(100)),
        candidate(4, MissionState::Ready, at(50)),
    ];
    assert_eq!(numbers(&build(&candidates, &[])), [4, 3, 5]);
}

#[test]
fn a_mission_with_no_validation_time_goes_last() {
    let candidates = [
        candidate(1, MissionState::Ready, None),
        candidate(2, MissionState::Ready, at(100)),
    ];
    assert_eq!(numbers(&build(&candidates, &[])), [2, 1]);
}

#[test]
fn ready_running_review_and_done_missions_are_queued() {
    let candidates = [
        candidate(1, MissionState::Ready, at(1)),
        candidate(2, MissionState::Running, at(2)),
        candidate(3, MissionState::Review, at(3)),
        candidate(4, MissionState::Done, at(4)),
    ];
    assert_eq!(numbers(&build(&candidates, &[])), [1, 2, 3, 4]);
}

#[test]
fn draft_problem_abandoned_and_held_missions_are_left_out() {
    for state in [
        MissionState::Draft,
        MissionState::Problem,
        MissionState::Abandoned,
        MissionState::Held,
    ] {
        let candidates = [
            candidate(1, state, at(1)),
            candidate(2, MissionState::Ready, at(2)),
        ];
        assert_eq!(numbers(&build(&candidates, &[])), [2], "{state:?}");
    }
}

#[test]
fn a_question_on_the_role_whose_turn_it_is_leaves_the_mission_out() {
    let candidates = [
        candidate(1, MissionState::Ready, at(1)),
        candidate(2, MissionState::Review, at(2)),
        candidate(3, MissionState::Running, at(3)),
        candidate(4, MissionState::Ready, at(4)),
    ];
    let questions = [
        question(1, 1, Role::Coder),
        question(2, 2, Role::Reviewer),
        // Milestones under way: the coder's turn.
        question(3, 3, Role::Coder),
    ];
    assert_eq!(numbers(&build(&candidates, &questions)), [4]);
}

/// `question` as a non-blocking one.
fn free(mut question: Question) -> Question {
    question.blocking = false;
    question
}

#[test]
fn only_a_blocking_question_of_the_turn_leaves_the_mission_out() {
    let candidates = [
        candidate(1, MissionState::Ready, at(1)),
        candidate(2, MissionState::Review, at(2)),
        candidate(3, MissionState::Running, at(3)),
        candidate(4, MissionState::Ready, at(4)),
    ];
    // The same missions and roles as a blocking question leaves out, one on each.
    let non_blocking = [
        free(question(1, 1, Role::Coder)),
        free(question(2, 2, Role::Reviewer)),
        free(question(3, 3, Role::Coder)),
    ];
    assert_eq!(numbers(&build(&candidates, &non_blocking)), [1, 2, 3, 4]);
    // A blocking one beside a non-blocking one on the same mission and role still does.
    let both = [
        free(question(1, 1, Role::Coder)),
        question(5, 1, Role::Coder),
    ];
    assert_eq!(numbers(&build(&candidates, &both)), [2, 3, 4]);
    // A fix round: the fixer's non-blocking question keeps the mission.
    let mut fixing = candidate(1, MissionState::Running, at(1));
    fixing.snapshot.round = 1;
    assert_eq!(
        numbers(&build(&[fixing], &[free(question(1, 1, Role::Fixer))])),
        [1]
    );
}

#[test]
fn a_fix_round_waits_on_the_fixer_not_the_coder() {
    let mut fixing = candidate(1, MissionState::Running, at(1));
    fixing.snapshot.round = 1;
    assert_eq!(
        numbers(&build(&[fixing.clone()], &[question(1, 1, Role::Fixer)])),
        Vec::<u32>::new()
    );
    assert_eq!(
        numbers(&build(&[fixing], &[question(1, 1, Role::Coder)])),
        [1]
    );
}

#[test]
fn a_question_on_another_role_or_another_mission_or_answered_leaves_it_in() {
    let candidates = [candidate(1, MissionState::Ready, at(1))];
    let mut answered = question(3, 1, Role::Coder);
    answered.answer = Some(minifactory_model::Answer {
        text: "This one".to_owned(),
        at: Timestamp::from_unix_seconds(20),
        by: minifactory_model::Answerer::Human,
        reference: None,
    });
    let questions = [
        question(1, 1, Role::Reviewer),
        question(2, 2, Role::Coder),
        answered,
    ];
    assert_eq!(numbers(&build(&candidates, &questions)), [1]);
}

#[test]
fn a_done_mission_is_kept_for_its_merge() {
    let candidates = [candidate(1, MissionState::Done, at(1))];
    assert_eq!(numbers(&build(&candidates, &[])), [1]);
}

// Milestone 2: what becomes of a stopped mission.

// MIS-0056 milestone 3: a done mission whose branch is merged is not carried.

#[test]
fn a_done_mission_whose_branch_is_merged_is_left_out() {
    let candidates = [
        merged(1, MissionState::Done, at(100)),
        candidate(2, MissionState::Ready, at(200)),
    ];
    assert_eq!(numbers(&build(&candidates, &[])), [2]);
}

#[test]
fn a_done_mission_whose_branch_is_not_merged_is_kept() {
    let candidates = [
        candidate(1, MissionState::Done, at(100)),
        merged(2, MissionState::Done, at(50)),
    ];
    assert_eq!(numbers(&build(&candidates, &[])), [1]);
}

#[test]
fn a_ready_running_or_review_mission_is_kept_whatever_its_merged_flag_says() {
    let candidates = [
        merged(1, MissionState::Review, at(300)),
        merged(2, MissionState::Ready, at(100)),
        merged(3, MissionState::Running, at(200)),
    ];
    assert_eq!(numbers(&build(&candidates, &[])), [2, 3, 1]);
}

// MIS-0061 milestone 2: the queue is read again after each mission.
