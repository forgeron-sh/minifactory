use std::num::NonZeroU32;

use super::*;
use crate::entity::{FixItem, Milestone};
use crate::id::{FixId, MilestoneId, MissionId, WorkItemId};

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

fn mission() -> MissionId {
    MissionId::new(1)
}

fn definition(id: &str) -> Milestone {
    let id = mil(id);
    Milestone::new(
        id,
        mission(),
        NonZeroU32::new(id.number()).unwrap(),
        format!("milestone {}", id.number()),
    )
}

/// The plan of every test: three milestones, in this order.
fn planned() -> Progress {
    Progress::new(vec![
        definition("MIL-0001"),
        definition("MIL-0002"),
        definition("MIL-0003"),
    ])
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
    Event::Milestone(MilestoneEvent::Started { milestone: mil(id) })
}

fn tests_written(id: &str, tests: &str) -> Event {
    Event::Milestone(MilestoneEvent::TestsWritten {
        milestone: mil(id),
        tests: hash(tests),
    })
}

fn implemented(id: &str, tree: &str) -> Event {
    Event::Milestone(MilestoneEvent::ImplementationDone {
        milestone: mil(id),
        tree: hash(tree),
    })
}

fn done(id: &str, seconds: u64) -> Event {
    Event::Milestone(MilestoneEvent::Done {
        milestone: mil(id),
        at: at(seconds),
    })
}

fn full_milestone(id: &str) -> Vec<Event> {
    vec![
        started(id),
        tests_written(id, "aa"),
        implemented(id, "bb"),
        done(id, 10),
    ]
}

fn fix_item(id: &str, round: u8) -> FixItem {
    FixItem::new(fix(id), mission(), round, format!("finding {id}"))
}

fn open_round(round: u8, items: &[&str]) -> Event {
    Event::RoundOpened {
        round,
        items: items.iter().map(|i| fix_item(i, round)).collect(),
    }
}

fn item_started(id: &str) -> Event {
    Event::Fix(FixEvent::Started { item: fix(id) })
}

fn item_done(id: &str) -> Event {
    Event::Fix(FixEvent::Done {
        item: fix(id),
        at: at(20),
    })
}

fn problem(id: &str) -> Event {
    Event::Fix(FixEvent::ProblemDeclared { item: fix(id) })
}

fn milestone_state<'a>(progress: &'a Progress, id: &str) -> &'a MilestoneState {
    &progress.milestone(mil(id)).unwrap().state
}

fn fix_state<'a>(progress: &'a Progress, id: &str) -> &'a FixState {
    &progress.fix(fix(id)).unwrap().state
}

/// The milestones that have left the planned state.
fn begun(progress: &Progress) -> usize {
    progress
        .milestones()
        .iter()
        .filter(|m| m.state != MilestoneState::Planned)
        .count()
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
    assert_eq!(
        milestone_state(&progress, "MIL-0001"),
        &MilestoneState::Started
    );
    assert_eq!(
        progress.open_milestone().unwrap().milestone.id,
        mil("MIL-0001")
    );

    assert_eq!(progress.tests_hash(mil("MIL-0001")), None);

    let progress = progress.apply(&tests_written("MIL-0001", "aa")).unwrap();
    assert_eq!(
        milestone_state(&progress, "MIL-0001"),
        &MilestoneState::TestsWritten
    );
    // Finding 2 of the MIS-0001 review: the hash is checked at every state.
    assert_eq!(progress.tests_hash(mil("MIL-0001")), Some(&hash("aa")));
    assert_eq!(progress.tree_hash(mil("MIL-0001")), None);

    let progress = progress.apply(&implemented("MIL-0001", "bb")).unwrap();
    assert_eq!(
        milestone_state(&progress, "MIL-0001"),
        &MilestoneState::ImplementationDone
    );
    assert_eq!(progress.tests_hash(mil("MIL-0001")), Some(&hash("aa")));
    assert_eq!(progress.tree_hash(mil("MIL-0001")), Some(&hash("bb")));

    let progress = progress.apply(&done("MIL-0001", 10)).unwrap();
    assert_eq!(
        milestone_state(&progress, "MIL-0001"),
        &MilestoneState::Done { at: at(10) }
    );
    assert_eq!(progress.tests_hash(mil("MIL-0001")), Some(&hash("aa")));
    assert_eq!(progress.tree_hash(mil("MIL-0001")), Some(&hash("bb")));
    assert!(progress.open_milestone().is_none());
}

#[test]
fn the_next_milestone_may_start_after_the_close() {
    let mut events = full_milestone("MIL-0001");
    events.push(started("MIL-0002"));
    let progress = run(events);
    assert_eq!(
        progress.open_milestone().unwrap().milestone.id,
        mil("MIL-0002")
    );
    assert_eq!(begun(&progress), 2);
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
    assert_eq!(
        milestone_state(&progress, "MIL-0001"),
        &MilestoneState::Started
    );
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
    assert_eq!(begun(&progress), 3);
    assert!(progress.open_milestone().is_none());
}

// Test hash

#[test]
fn the_test_hash_is_kept_so_a_later_change_is_detected() {
    let progress = run(full_milestone("MIL-0001"));
    assert_eq!(progress.tests_hash(mil("MIL-0001")), Some(&hash("aa")));
    assert_eq!(
        progress.tests_changed(mil("MIL-0001"), &hash("aa")),
        Some(false)
    );
    assert_eq!(
        progress.tests_changed(mil("MIL-0001"), &hash("ab")),
        Some(true)
    );
}

#[test]
fn there_is_no_test_hash_before_tests_are_written() {
    let progress = run([started("MIL-0001")]);
    assert_eq!(progress.tests_hash(mil("MIL-0001")), None);
    assert_eq!(progress.tests_changed(mil("MIL-0001"), &hash("aa")), None);
    assert_eq!(progress.tests_hash(mil("MIL-0009")), None);
}

#[test]
fn the_tree_hash_is_kept_with_the_implementation() {
    let progress = run([
        started("MIL-0001"),
        tests_written("MIL-0001", "aa"),
        implemented("MIL-0001", "bb"),
    ]);
    assert_eq!(progress.tree_hash(mil("MIL-0001")), Some(&hash("bb")));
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
        fix_state(&progress, "FIX-0002"),
        FixState::Done { .. }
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

/// Finding 3 of the MIS-0001 review: this refusal path had no test.
#[test]
fn a_pending_item_cannot_be_done_while_another_is_in_progress() {
    let progress = run(with(
        after_milestone(),
        [
            open_round(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
        ],
    ));
    assert_eq!(
        refusal(&progress, item_done("FIX-0002")),
        Refusal::WrongItem {
            open: item("FIX-0001"),
            got: item("FIX-0002"),
            expected: Step::ItemDone,
        }
    );
    assert_eq!(fix_state(&progress, "FIX-0002"), &FixState::Pending);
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
    let progress = run(with(three_rounds(), [problem("FIX-0003")]));
    assert_eq!(fix_state(&progress, "FIX-0003"), &FixState::Problem);
    assert!(progress.has_problem());
    assert_eq!(
        progress.problems().map(|f| f.item.id).collect::<Vec<_>>(),
        [fix("FIX-0003")]
    );
}

#[test]
fn no_problem_before_the_third_round_is_closed() {
    let mut events = after_milestone();
    events.extend(through_round(1, "FIX-0001"));
    let progress = run(events);
    assert_eq!(
        refusal(&progress, problem("FIX-0001")),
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
        refusal(&progress, problem("FIX-0001")),
        Refusal::UnknownItem {
            item: item("FIX-0001")
        }
    );
}

#[test]
fn a_problem_cannot_be_declared_twice() {
    let progress = run(with(three_rounds(), [problem("FIX-0003")]));
    assert_eq!(
        refusal(&progress, problem("FIX-0003")),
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
        refusal(&progress, problem("FIX-0003")),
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

// Per-entity events and snapshots (DEC-0009)

fn milestone_events(id: &str) -> Vec<MilestoneEvent> {
    full_milestone(id)
        .into_iter()
        .filter_map(|event| match event {
            Event::Milestone(event) => Some(event),
            Event::Fix(_) | Event::RoundOpened { .. } | Event::RoundClosed => None,
        })
        .collect()
}

#[test]
fn events_carry_the_entity_they_concern() {
    for event in milestone_events("MIL-0002") {
        assert_eq!(event.milestone(), mil("MIL-0002"));
    }
    let steps: Vec<Step> = milestone_events("MIL-0002")
        .iter()
        .map(MilestoneEvent::step)
        .collect();
    assert_eq!(
        steps,
        [
            Step::MilestoneStarted,
            Step::TestsWritten,
            Step::ImplementationDone,
            Step::MilestoneDone
        ]
    );
    let started = FixEvent::Started {
        item: fix("FIX-0004"),
    };
    assert_eq!(started.item(), fix("FIX-0004"));
    assert_eq!(started.step(), Step::ItemStarted);
}

#[test]
fn a_new_milestone_snapshot_is_planned() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0002"));
    assert_eq!(snapshot.state, MilestoneState::Planned);
    assert_eq!(snapshot.milestone.mission, mission());
    assert_eq!(snapshot.tests, None);
    assert_eq!(snapshot.tree, None);
}

#[test]
fn folding_a_milestone_gives_the_snapshot_of_incremental_application() {
    let start = MilestoneSnapshot::new(definition("MIL-0001"));
    let events = milestone_events("MIL-0001");
    let mut incremental = start.clone();
    for (count, event) in events.iter().enumerate() {
        incremental = incremental.apply(event).unwrap();
        let folded = start.replay(events.iter().take(count + 1)).unwrap();
        assert_eq!(folded, incremental, "after {} events", count + 1);
    }
    assert_eq!(start.replay(&events).unwrap(), incremental);
    assert_eq!(start.replay([]).unwrap(), start);
}

#[test]
fn folding_a_fix_item_gives_the_snapshot_of_incremental_application() {
    let start = FixSnapshot::new(fix_item("FIX-0001", 1));
    assert_eq!(start.state, FixState::Pending);
    let events = [
        FixEvent::Started {
            item: fix("FIX-0001"),
        },
        FixEvent::Done {
            item: fix("FIX-0001"),
            at: at(30),
        },
    ];
    let mut incremental = start.clone();
    for (count, event) in events.iter().enumerate() {
        incremental = incremental.apply(event).unwrap();
        assert_eq!(
            start.replay(events.iter().take(count + 1)).unwrap(),
            incremental
        );
    }
    assert_eq!(incremental.state, FixState::Done { at: at(30) });
}

#[test]
fn the_test_hash_survives_the_close_of_its_milestone() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0001"))
        .replay(&milestone_events("MIL-0001"))
        .unwrap();
    assert_eq!(snapshot.state, MilestoneState::Done { at: at(10) });
    assert_eq!(snapshot.tests, Some(hash("aa")));
    assert_eq!(snapshot.tree, Some(hash("bb")));
    assert_eq!(snapshot.tests_changed(&hash("aa")), Some(false));
    assert_eq!(snapshot.tests_changed(&hash("ab")), Some(true));
}

#[test]
fn a_snapshot_refuses_the_event_of_another_entity() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0001"));
    assert_eq!(
        snapshot
            .apply(&MilestoneEvent::Started {
                milestone: mil("MIL-0002")
            })
            .unwrap_err(),
        Refusal::WrongEntity {
            expected: item("MIL-0001"),
            got: item("MIL-0002"),
        }
    );
    let snapshot = FixSnapshot::new(fix_item("FIX-0001", 1));
    assert_eq!(
        snapshot
            .apply(&FixEvent::Started {
                item: fix("FIX-0002")
            })
            .unwrap_err(),
        Refusal::WrongEntity {
            expected: item("FIX-0001"),
            got: item("FIX-0002"),
        }
    );
}

#[test]
fn a_snapshot_refuses_steps_out_of_order() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0001"));
    assert_eq!(
        snapshot
            .apply(&MilestoneEvent::Done {
                milestone: mil("MIL-0001"),
                at: at(1)
            })
            .unwrap_err(),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::MilestoneDone,
            expected: Step::MilestoneStarted,
        }
    );
    let closed = snapshot.replay(&milestone_events("MIL-0001")).unwrap();
    assert_eq!(
        closed
            .apply(&MilestoneEvent::Started {
                milestone: mil("MIL-0001")
            })
            .unwrap_err(),
        Refusal::AlreadyRecorded {
            item: item("MIL-0001")
        }
    );
    // A refused replay names the first event out of order.
    let mut events = milestone_events("MIL-0001");
    events.swap(1, 2);
    assert_eq!(
        snapshot.replay(&events).unwrap_err(),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::ImplementationDone,
            expected: Step::TestsWritten,
        }
    );
}

#[test]
fn a_snapshot_round_trips_through_its_format() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0001"))
        .replay(&milestone_events("MIL-0001"))
        .unwrap();
    let text = serde_json::to_string(&snapshot).unwrap();
    assert!(text.contains("\"MIL-0001\""), "{text}");
    assert!(text.contains("\"MIS-0001\""), "{text}");
    let read: MilestoneSnapshot = serde_json::from_str(&text).unwrap();
    assert_eq!(read, snapshot);

    let fix = FixSnapshot::new(fix_item("FIX-0001", 2));
    let read: FixSnapshot = serde_json::from_str(&serde_json::to_string(&fix).unwrap()).unwrap();
    assert_eq!(read, fix);
}

#[test]
fn a_snapshot_read_from_its_format_continues_like_a_replay() {
    let start = MilestoneSnapshot::new(definition("MIL-0001"));
    let events = milestone_events("MIL-0001");
    let (first, rest) = events.split_at(2);
    let saved = serde_json::to_string(&start.replay(first).unwrap()).unwrap();
    let read: MilestoneSnapshot = serde_json::from_str(&saved).unwrap();
    assert_eq!(read.replay(rest).unwrap(), start.replay(&events).unwrap());
}

#[test]
fn the_format_refuses_an_unsafe_identifier() {
    let snapshot = MilestoneSnapshot::new(definition("MIL-0001"));
    let text = serde_json::to_string(&snapshot)
        .unwrap()
        .replace("MIL-0001", "..");
    assert!(serde_json::from_str::<MilestoneSnapshot>(&text).is_err());
}

#[test]
fn the_clock_type_is_exported_with_the_events() {
    let at: crate::Timestamp = crate::Timestamp::from_unix_seconds(5);
    assert_eq!(at.as_unix_seconds(), 5);
}
