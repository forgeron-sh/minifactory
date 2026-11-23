use super::*;
use crate::id::{FixId, MilestoneId, WorkItemId};

fn item(text: &str) -> WorkItemId {
    text.parse().unwrap()
}

fn mil(text: &str) -> MilestoneId {
    text.parse().unwrap()
}

fn fix(text: &str) -> FixId {
    text.parse().unwrap()
}

fn hash(text: &str) -> ContentHash {
    text.parse().unwrap()
}

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

/// The plan of every test: three milestones, in this order.
fn planned() -> Progress {
    Progress::new(vec![mil("MIL-0001"), mil("MIL-0002"), mil("MIL-0003")])
}

fn run(events: impl IntoIterator<Item = Event>) -> Progress {
    events
        .into_iter()
        .try_fold(planned(), |progress, event| progress.apply(&event))
        .unwrap()
}

fn refusal(progress: &Progress, event: Event) -> Refusal {
    progress.apply(&event).unwrap_err()
}

fn started(id: &str) -> Event {
    Event::MilestoneStarted { milestone: mil(id) }
}

fn tests_written(id: &str, tests: &str) -> Event {
    Event::TestsWritten {
        milestone: mil(id),
        tests: hash(tests),
    }
}

fn implemented(id: &str, tree: &str) -> Event {
    Event::ImplementationDone {
        milestone: mil(id),
        tree: hash(tree),
    }
}

fn done(id: &str, seconds: u64) -> Event {
    Event::MilestoneDone {
        milestone: mil(id),
        at: at(seconds),
    }
}

fn full_milestone(id: &str) -> Vec<Event> {
    vec![
        started(id),
        tests_written(id, "aa"),
        implemented(id, "bb"),
        done(id, 10),
    ]
}

fn open_round(round: u8, items: &[&str]) -> Event {
    Event::RoundOpened {
        round,
        items: items.iter().map(|i| fix(i)).collect(),
    }
}

fn item_started(id: &str) -> Event {
    Event::ItemStarted { item: fix(id) }
}

fn item_done(id: &str) -> Event {
    Event::ItemDone {
        item: fix(id),
        at: at(20),
    }
}

fn state_of<'a>(progress: &'a Progress, id: &str) -> &'a WorkState {
    &progress.work_item(&item(id)).unwrap().state
}

// Text forms

#[test]
fn item_ids_hashes_and_steps_round_trip() {
    assert_eq!(item("MIL-0001").to_string(), "MIL-0001");
    assert_eq!(hash("00ff9a").to_string(), "00ff9a");
    for text in ["", "a b", "A"] {
        assert!(text.parse::<ContentHash>().is_err());
    }
    for text in ["", "a b", ".", "..", "MIL-0001/..", "J1"] {
        assert!(text.parse::<WorkItemId>().is_err(), "{text:?}");
    }
    for step in Step::ALL {
        assert_eq!(step.to_string().parse::<Step>().unwrap(), step);
    }
}

// The happy path

#[test]
fn a_milestone_goes_through_its_four_steps() {
    let progress = run([started("MIL-0001")]);
    assert_eq!(state_of(&progress, "MIL-0001"), &WorkState::Started);
    assert_eq!(progress.open_milestone().unwrap().id, item("MIL-0001"));

    let progress = progress.apply(&tests_written("MIL-0001", "aa")).unwrap();
    assert_eq!(state_of(&progress, "MIL-0001"), &WorkState::TestsWritten);

    let progress = progress.apply(&implemented("MIL-0001", "bb")).unwrap();
    assert_eq!(
        state_of(&progress, "MIL-0001"),
        &WorkState::ImplementationDone
    );

    let progress = progress.apply(&done("MIL-0001", 10)).unwrap();
    assert_eq!(
        state_of(&progress, "MIL-0001"),
        &WorkState::Done { at: at(10) }
    );
    assert!(progress.open_milestone().is_none());
}

#[test]
fn the_next_milestone_may_start_after_the_close() {
    let mut events = full_milestone("MIL-0001");
    events.push(started("MIL-0002"));
    let progress = run(events);
    assert_eq!(progress.open_milestone().unwrap().id, item("MIL-0002"));
    assert_eq!(progress.milestones().len(), 2);
}

#[test]
fn applying_an_event_does_not_change_the_previous_state() {
    let before = run([started("MIL-0001")]);
    let snapshot = before.clone();
    let _ = before.apply(&tests_written("MIL-0001", "aa")).unwrap();
    assert_eq!(before, snapshot);
}

// Refusals, each naming the expected step

#[test]
fn implementation_before_tests_is_refused() {
    let progress = run([started("MIL-0001")]);
    let err = refusal(&progress, implemented("MIL-0001", "bb"));
    assert_eq!(
        err,
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::ImplementationDone,
            expected: Step::TestsWritten,
        }
    );
    assert!(err.to_string().contains("tests written"));
    // A refusal leaves the state as it was.
    assert_eq!(state_of(&progress, "MIL-0001"), &WorkState::Started);
}

#[test]
fn closing_without_tests_is_refused() {
    let progress = run([started("MIL-0001")]);
    assert_eq!(
        refusal(&progress, done("MIL-0001", 10)),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::MilestoneDone,
            expected: Step::TestsWritten,
        }
    );
}

#[test]
fn closing_without_the_implementation_is_refused() {
    let progress = run([started("MIL-0001"), tests_written("MIL-0001", "aa")]);
    assert_eq!(
        refusal(&progress, done("MIL-0001", 10)),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::MilestoneDone,
            expected: Step::ImplementationDone,
        }
    );
}

#[test]
fn a_step_cannot_be_declared_twice() {
    let progress = run([started("MIL-0001"), tests_written("MIL-0001", "aa")]);
    assert_eq!(
        refusal(&progress, tests_written("MIL-0001", "cc")),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::TestsWritten,
            expected: Step::ImplementationDone,
        }
    );
}

#[test]
fn a_second_open_milestone_is_refused() {
    let progress = run([started("MIL-0001")]);
    assert_eq!(
        refusal(&progress, started("MIL-0002")),
        Refusal::MilestoneOpen {
            open: mil("MIL-0001"),
            expected: Step::TestsWritten,
            rejected: mil("MIL-0002"),
        }
    );
}

/// Finding 9 of the MIS-0001 review: the refusal names the rejected milestone too.
#[test]
fn the_refusal_of_a_second_open_milestone_names_both() {
    let progress = run([started("MIL-0001")]);
    let text = refusal(&progress, started("MIL-0002")).to_string();
    assert!(text.contains("MIL-0001"), "{text}");
    assert!(text.contains("MIL-0002"), "{text}");
    assert!(text.contains("tests written"), "{text}");
    assert!(!text.contains('\n'));
}

#[test]
fn starting_the_next_milestone_before_the_close_is_refused() {
    let progress = run([
        started("MIL-0001"),
        tests_written("MIL-0001", "aa"),
        implemented("MIL-0001", "bb"),
    ]);
    assert_eq!(
        refusal(&progress, started("MIL-0002")),
        Refusal::MilestoneOpen {
            open: mil("MIL-0001"),
            expected: Step::MilestoneDone,
            rejected: mil("MIL-0002"),
        }
    );
}

#[test]
fn a_step_for_another_milestone_than_the_open_one_is_refused() {
    let progress = run([started("MIL-0001")]);
    assert_eq!(
        refusal(&progress, tests_written("MIL-0002", "aa")),
        Refusal::WrongItem {
            open: item("MIL-0001"),
            got: item("MIL-0002"),
            expected: Step::TestsWritten,
        }
    );
}

#[test]
fn a_step_with_no_open_milestone_expects_a_start() {
    let progress = planned();
    assert_eq!(
        refusal(&progress, tests_written("MIL-0001", "aa")),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::TestsWritten,
            expected: Step::MilestoneStarted,
        }
    );
    assert!(matches!(
        refusal(&progress, done("MIL-0001", 1)),
        Refusal::OutOfOrder {
            expected: Step::MilestoneStarted,
            ..
        }
    ));
}

#[test]
fn a_closed_milestone_cannot_start_again() {
    let progress = run(full_milestone("MIL-0001"));
    assert_eq!(
        refusal(&progress, started("MIL-0001")),
        Refusal::AlreadyRecorded {
            item: item("MIL-0001")
        }
    );
}

// Plan order (finding 7 of the MIS-0001 review)

#[test]
fn a_milestone_started_out_of_order_is_refused_naming_the_expected_one() {
    let progress = planned();
    let err = refusal(&progress, started("MIL-0002"));
    assert_eq!(
        err,
        Refusal::OutOfPlan {
            got: mil("MIL-0002"),
            expected: mil("MIL-0001"),
        }
    );
    let text = err.to_string();
    assert!(
        text.contains("MIL-0001") && text.contains("MIL-0002"),
        "{text}"
    );

    let progress = run(full_milestone("MIL-0001"));
    assert_eq!(
        refusal(&progress, started("MIL-0003")),
        Refusal::OutOfPlan {
            got: mil("MIL-0003"),
            expected: mil("MIL-0002"),
        }
    );
    assert!(progress.apply(&started("MIL-0002")).is_ok());
}

#[test]
fn a_milestone_outside_the_plan_is_refused() {
    let progress = planned();
    assert_eq!(
        refusal(&progress, started("MIL-0009")),
        Refusal::NotInPlan {
            milestone: mil("MIL-0009")
        }
    );
}

#[test]
fn every_planned_milestone_can_run_in_order() {
    let mut events = full_milestone("MIL-0001");
    events.extend(full_milestone("MIL-0002"));
    events.extend(full_milestone("MIL-0003"));
    let progress = run(events);
    assert_eq!(progress.milestones().len(), 3);
    assert!(progress.open_milestone().is_none());
}

// Test hash

#[test]
fn the_test_hash_is_kept_so_a_later_change_is_detected() {
    let progress = run(full_milestone("MIL-0001"));
    assert_eq!(progress.tests_hash(&item("MIL-0001")), Some(&hash("aa")));
    assert_eq!(
        progress.tests_changed(&item("MIL-0001"), &hash("aa")),
        Some(false)
    );
    assert_eq!(
        progress.tests_changed(&item("MIL-0001"), &hash("ab")),
        Some(true)
    );
}

#[test]
fn there_is_no_test_hash_before_tests_are_written() {
    let progress = run([started("MIL-0001")]);
    assert_eq!(progress.tests_hash(&item("MIL-0001")), None);
    assert_eq!(progress.tests_changed(&item("MIL-0001"), &hash("aa")), None);
    assert_eq!(progress.tests_hash(&item("MIL-0009")), None);
}

#[test]
fn the_tree_hash_is_kept_with_the_implementation() {
    let progress = run([
        started("MIL-0001"),
        tests_written("MIL-0001", "aa"),
        implemented("MIL-0001", "bb"),
    ]);
    assert_eq!(progress.tree_hash(&item("MIL-0001")), Some(&hash("bb")));
}

// Rounds of fix

fn after_milestone() -> Vec<Event> {
    full_milestone("MIL-0001")
}

fn with(mut events: Vec<Event>, more: impl IntoIterator<Item = Event>) -> Vec<Event> {
    events.extend(more);
    events
}

#[test]
fn a_round_handles_its_items_one_at_a_time_then_closes() {
    let progress = run(with(
        after_milestone(),
        [
            open_round(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
            item_started("FIX-0002"),
            item_done("FIX-0002"),
            Event::RoundClosed,
        ],
    ));
    assert_eq!(progress.rounds().len(), 1);
    assert!(progress.rounds().iter().all(Round::is_closed));
    assert!(matches!(
        state_of(&progress, "FIX-0002"),
        WorkState::Done { .. }
    ));
}

#[test]
fn a_round_closed_with_an_untreated_item_is_refused() {
    let progress = run(with(
        after_milestone(),
        [
            open_round(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
        ],
    ));
    assert_eq!(
        refusal(&progress, Event::RoundClosed),
        Refusal::UntreatedItem {
            item: item("FIX-0002")
        }
    );
}

#[test]
fn a_round_closed_with_an_item_in_progress_is_refused() {
    let progress = run(with(
        after_milestone(),
        [open_round(1, &["FIX-0001"]), item_started("FIX-0001")],
    ));
    assert_eq!(
        refusal(&progress, Event::RoundClosed),
        Refusal::UntreatedItem {
            item: item("FIX-0001")
        }
    );
}

#[test]
fn a_second_open_item_is_refused() {
    let progress = run(with(
        after_milestone(),
        [
            open_round(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
        ],
    ));
    assert_eq!(
        refusal(&progress, item_started("FIX-0002")),
        Refusal::OutOfOrder {
            item: item("FIX-0001"),
            got: Step::ItemStarted,
            expected: Step::ItemDone,
        }
    );
}

#[test]
fn an_item_cannot_be_done_before_it_is_started() {
    let progress = run(with(after_milestone(), [open_round(1, &["FIX-0001"])]));
    assert_eq!(
        refusal(&progress, item_done("FIX-0001")),
        Refusal::OutOfOrder {
            item: item("FIX-0001"),
            got: Step::ItemDone,
            expected: Step::ItemStarted,
        }
    );
}

#[test]
fn an_item_outside_the_round_is_unknown() {
    let progress = run(with(after_milestone(), [open_round(1, &["FIX-0001"])]));
    assert_eq!(
        refusal(&progress, item_started("FIX-0009")),
        Refusal::UnknownItem {
            item: item("FIX-0009")
        }
    );
}

#[test]
fn a_finished_item_cannot_be_started_or_done_again() {
    let progress = run(with(
        after_milestone(),
        [
            open_round(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
        ],
    ));
    assert_eq!(
        refusal(&progress, item_started("FIX-0001")),
        Refusal::AlreadyRecorded {
            item: item("FIX-0001")
        }
    );
    assert_eq!(
        refusal(&progress, item_done("FIX-0001")),
        Refusal::AlreadyRecorded {
            item: item("FIX-0001")
        }
    );
}

#[test]
fn item_steps_need_an_open_round() {
    let progress = run(after_milestone());
    assert_eq!(
        refusal(&progress, item_started("FIX-0001")),
        Refusal::NoRoundOpen
    );
    assert_eq!(refusal(&progress, Event::RoundClosed), Refusal::NoRoundOpen);
}

#[test]
fn a_round_cannot_open_while_a_milestone_is_open() {
    let progress = run([started("MIL-0001"), tests_written("MIL-0001", "aa")]);
    assert_eq!(
        refusal(&progress, open_round(1, &["FIX-0001"])),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::RoundOpened,
            expected: Step::ImplementationDone,
        }
    );
}

#[test]
fn a_round_needs_a_finished_milestone_and_items() {
    assert_eq!(
        refusal(&planned(), open_round(1, &["FIX-0001"])),
        Refusal::NothingToReview
    );
    let progress = run(after_milestone());
    assert_eq!(refusal(&progress, open_round(1, &[])), Refusal::EmptyRound);
    assert_eq!(
        refusal(&progress, open_round(1, &["FIX-0001", "FIX-0001"])),
        Refusal::AlreadyRecorded {
            item: item("FIX-0001")
        }
    );
}

#[test]
fn rounds_are_numbered_in_sequence() {
    let progress = run(after_milestone());
    assert_eq!(
        refusal(&progress, open_round(2, &["FIX-0001"])),
        Refusal::RoundOutOfSequence {
            expected: 1,
            got: 2
        }
    );
}

#[test]
fn a_round_cannot_open_while_another_is_open() {
    let progress = run(with(after_milestone(), [open_round(1, &["FIX-0001"])]));
    assert_eq!(
        refusal(&progress, open_round(2, &["FIX-0002"])),
        Refusal::RoundOpen { round: 1 }
    );
}

#[test]
fn milestone_steps_are_refused_once_rounds_have_begun() {
    let progress = run(with(after_milestone(), [open_round(1, &["FIX-0001"])]));
    assert_eq!(
        refusal(&progress, started("MIL-0002")),
        Refusal::MilestonePhaseOver
    );
}

#[test]
fn an_item_id_cannot_be_reused_across_rounds() {
    let progress = run(with(
        after_milestone(),
        [
            open_round(1, &["FIX-0001"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
            Event::RoundClosed,
        ],
    ));
    assert_eq!(
        refusal(&progress, open_round(2, &["FIX-0001"])),
        Refusal::AlreadyRecorded {
            item: item("FIX-0001")
        }
    );
}

// Problem state

fn through_round(round: u8, id: &str) -> Vec<Event> {
    vec![
        open_round(round, &[id]),
        item_started(id),
        item_done(id),
        Event::RoundClosed,
    ]
}

fn three_rounds() -> Vec<Event> {
    let mut events = after_milestone();
    events.extend(through_round(1, "FIX-0001"));
    events.extend(through_round(2, "FIX-0002"));
    events.extend(through_round(3, "FIX-0003"));
    events
}

#[test]
fn a_fourth_round_is_refused() {
    let progress = run(three_rounds());
    assert_eq!(
        refusal(&progress, open_round(4, &["FIX-0004"])),
        Refusal::FixRoundsExhausted {
            max: MAX_FIX_ROUNDS
        }
    );
}

#[test]
fn a_problem_item_after_the_third_round_is_representable() {
    let progress = run(with(
        three_rounds(),
        [Event::ProblemDeclared {
            item: fix("FIX-0003"),
        }],
    ));
    assert_eq!(state_of(&progress, "FIX-0003"), &WorkState::Problem);
    assert!(progress.has_problem());
    assert_eq!(
        progress.problems().map(|i| i.id).collect::<Vec<_>>(),
        [item("FIX-0003")]
    );
}

#[test]
fn no_problem_before_the_third_round_is_closed() {
    let mut events = after_milestone();
    events.extend(through_round(1, "FIX-0001"));
    let progress = run(events);
    assert_eq!(
        refusal(
            &progress,
            Event::ProblemDeclared {
                item: fix("FIX-0001")
            }
        ),
        Refusal::ProblemTooEarly {
            rounds: 1,
            required: MAX_FIX_ROUNDS
        }
    );
    assert!(!progress.has_problem());
}

#[test]
fn a_problem_must_name_an_item_of_the_last_round() {
    let progress = run(three_rounds());
    assert_eq!(
        refusal(
            &progress,
            Event::ProblemDeclared {
                item: fix("FIX-0001")
            }
        ),
        Refusal::UnknownItem {
            item: item("FIX-0001")
        }
    );
}

#[test]
fn a_problem_cannot_be_declared_twice() {
    let progress = run(with(
        three_rounds(),
        [Event::ProblemDeclared {
            item: fix("FIX-0003"),
        }],
    ));
    assert_eq!(
        refusal(
            &progress,
            Event::ProblemDeclared {
                item: fix("FIX-0003")
            }
        ),
        Refusal::AlreadyRecorded {
            item: item("FIX-0003")
        }
    );
}

#[test]
fn a_problem_waits_for_the_round_to_be_closed() {
    let mut events = after_milestone();
    events.extend(through_round(1, "FIX-0001"));
    events.extend(through_round(2, "FIX-0002"));
    events.extend([open_round(3, &["FIX-0003"])]);
    let progress = run(events);
    assert_eq!(
        refusal(
            &progress,
            Event::ProblemDeclared {
                item: fix("FIX-0003")
            }
        ),
        Refusal::RoundOpen { round: 3 }
    );
}

#[test]
fn refusals_read_as_one_line_naming_the_expected_step() {
    let err = Refusal::OutOfOrder {
        item: item("MIL-0001"),
        got: Step::ImplementationDone,
        expected: Step::TestsWritten,
    };
    let text = err.to_string();
    assert!(!text.contains('\n'));
    assert!(text.contains("MIL-0001"));
    assert!(text.contains("implementation done"));
    assert!(text.contains("tests written"));
}
