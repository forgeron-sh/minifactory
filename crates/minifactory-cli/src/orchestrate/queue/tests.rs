use minifactory_model::{Mission, MissionSnapshot, MissionState, Question, Role, SessionId};

use super::*;
use minifactory_model::{QuestionEvent, Snapshot as _};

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

fn snapshot(state: MissionState) -> MissionSnapshot {
    candidate(1, state, at(1)).snapshot
}

#[test]
fn an_interrupt_holds_nothing_whatever_the_state() {
    for state in [
        MissionState::Ready,
        MissionState::Running,
        MissionState::Review,
        MissionState::Done,
    ] {
        assert_eq!(
            dispose(true, &snapshot(state), &[]),
            Disposition::Interrupted,
            "{state:?}"
        );
    }
}

#[test]
fn a_stop_on_an_open_question_of_the_turn_is_waiting() {
    let asked = [question(7, 1, Role::Coder)];
    assert_eq!(
        dispose(false, &snapshot(MissionState::Ready), &asked),
        Disposition::Waiting {
            question: "QST-0007".parse().unwrap(),
            first_line: "Which name?".to_owned()
        }
    );
}

#[test]
fn a_stop_beside_a_non_blocking_question_is_not_waiting_and_a_blocking_one_still_is() {
    let snapshot = snapshot(MissionState::Ready);
    let only_free = [free(question(6, 1, Role::Coder))];
    assert_eq!(dispose(false, &snapshot, &only_free), Disposition::Hold);
    // An older non-blocking question does not hide the blocking one.
    let mut older = free(question(6, 1, Role::Coder));
    older.asked_at = Timestamp::from_unix_seconds(1);
    let both = [older, question(7, 1, Role::Coder)];
    assert_eq!(
        dispose(false, &snapshot, &both),
        Disposition::Waiting {
            question: "QST-0007".parse().unwrap(),
            first_line: "Which name?".to_owned()
        }
    );
}

#[test]
fn a_question_on_another_role_does_not_make_a_stop_waiting() {
    let asked = [question(7, 1, Role::Reviewer)];
    assert_eq!(
        dispose(false, &snapshot(MissionState::Ready), &asked),
        Disposition::Hold
    );
}

#[test]
fn a_stop_in_problem_is_not_held() {
    assert_eq!(
        dispose(false, &snapshot(MissionState::Problem), &[]),
        Disposition::Problem
    );
}

#[test]
fn a_mission_a_human_changed_is_left_as_it_is() {
    for state in [
        MissionState::Draft,
        MissionState::Abandoned,
        MissionState::Held,
    ] {
        assert_eq!(
            dispose(false, &snapshot(state), &[]),
            Disposition::Left(state)
        );
    }
}

#[test]
fn any_other_stop_in_a_carried_state_is_held() {
    for state in [
        MissionState::Ready,
        MissionState::Running,
        MissionState::Review,
        MissionState::Done,
    ] {
        assert_eq!(
            dispose(false, &snapshot(state), &[]),
            Disposition::Hold,
            "{state:?}"
        );
    }
}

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

#[test]
fn next_is_the_oldest_validation_among_those_not_carried() {
    let candidates = [
        candidate(1, MissionState::Ready, at(300)),
        candidate(2, MissionState::Ready, at(100)),
        candidate(3, MissionState::Ready, at(200)),
    ];
    assert_eq!(next(&candidates, &[], &[]), Some(id(2)));
    assert_eq!(next(&candidates, &[], &[id(2)]), Some(id(3)));
    assert_eq!(next(&candidates, &[], &[id(2), id(3)]), Some(id(1)));
}

#[test]
fn next_is_none_when_every_mission_was_carried_or_none_is_queued() {
    let candidates = [candidate(1, MissionState::Ready, at(100))];
    assert_eq!(next(&candidates, &[], &[id(1)]), None);
    assert_eq!(next(&[], &[], &[]), None);
}

#[test]
fn a_mission_validated_after_the_first_read_is_found_by_the_next_one() {
    let before = [candidate(1, MissionState::Ready, at(100))];
    assert_eq!(next(&before, &[], &[]), Some(id(1)));
    let after = [
        merged(1, MissionState::Done, at(100)),
        candidate(2, MissionState::Ready, at(500)),
    ];
    assert_eq!(next(&after, &[], &[id(1)]), Some(id(2)));
}

#[test]
fn a_mission_stopped_on_is_not_carried_again_even_when_the_queue_still_holds_it() {
    // A stop that could not be held leaves the mission ready: it is not retried.
    let candidates = [
        candidate(1, MissionState::Ready, at(100)),
        candidate(2, MissionState::Ready, at(200)),
    ];
    assert_eq!(next(&candidates, &[], &[id(1)]), Some(id(2)));
}

#[test]
fn next_leaves_out_what_build_leaves_out() {
    let candidates = [
        candidate(1, MissionState::Held, at(10)),
        candidate(2, MissionState::Problem, at(20)),
        merged(3, MissionState::Done, at(30)),
        candidate(4, MissionState::Ready, at(40)),
    ];
    assert_eq!(next(&candidates, &[], &[]), Some(id(4)));
    let waiting = [question(1, 4, Role::Coder)];
    assert_eq!(next(&candidates, &waiting, &[]), None);
}

// MIS-0191 milestone 2: the route before the human.

#[test]
fn a_coders_question_is_routed_to_the_author_and_reaches_the_inbox_only_once_declined() {
    use minifactory_model::Route;
    let open = question(1, 1, Role::Coder);
    assert_eq!(open.route(), Some(Route::Agent(Role::Author)));
    let declined = open
        .apply(&QuestionEvent::Declined {
            at: Timestamp::from_unix_seconds(20),
            reason: "no record covers it".to_owned(),
        })
        .unwrap();
    assert_eq!(declined.route(), Some(Route::Human));
}

#[test]
fn the_mission_is_queued_again_once_the_author_answered_from_the_record() {
    let candidates = [candidate(1, MissionState::Ready, at(1))];
    let open = question(1, 1, Role::Coder);
    assert!(build(&candidates, std::slice::from_ref(&open)).is_empty());
    let answered = open
        .apply(&QuestionEvent::AnsweredFromRecord {
            at: Timestamp::from_unix_seconds(20),
            text: "keep it".to_owned(),
            reference: "DEC-0017".to_owned(),
        })
        .unwrap();
    assert_eq!(numbers(&build(&candidates, &[answered])), [1]);
}
