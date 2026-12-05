use std::num::NonZeroU32;

use super::*;
use crate::entity::{FixItem, Milestone, Mission, PlanIssue};
use crate::gate::ReviewRoute;
use crate::id::{EntityId, FixId, MilestoneId, MissionId, WorkItemId};
use crate::progress::{
    ContentHash, FixEvent, FixSnapshot, FixState, MAX_FIX_ROUNDS, MAX_MERGE_ROUNDS, MilestoneEvent,
    MilestoneSnapshot, MilestoneState, Refusal, Snapshot, SnapshotIssue, Step, Timestamp,
};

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

/// The mission of every test: three milestones, in this order, still a draft.
fn draft() -> Board {
    let mut mission = Mission::new(mission(), "Model");
    mission.milestones = vec![mil("MIL-0001"), mil("MIL-0002"), mil("MIL-0003")];
    Board::new(
        mission,
        vec![
            definition("MIL-0001"),
            definition("MIL-0002"),
            definition("MIL-0003"),
        ],
    )
    .unwrap()
}

/// The same mission once a human has validated it.
fn planned() -> Board {
    draft().declare(&Declaration::Validate).unwrap().1
}

fn run(declarations: impl IntoIterator<Item = Declaration>) -> Board {
    declarations
        .into_iter()
        .try_fold(planned(), |board, declaration| {
            board.declare(&declaration).map(|(_, next)| next)
        })
        .unwrap()
}

fn refusal(board: &Board, declaration: Declaration) -> Refusal {
    board.decide(&declaration).unwrap_err()
}

fn group(board: &Board, declaration: Declaration) -> Vec<Change> {
    board.decide(&declaration).unwrap().changes().to_vec()
}

/// Applies changes as if they had been read back from the refs, without `decide`.
fn apply_raw(board: &Board, changes: Vec<Change>) -> Result<Board, Refusal> {
    board.apply(&Group::new(changes))
}

fn started(id: &str) -> Declaration {
    Declaration::Milestone(MilestoneEvent::Started { milestone: mil(id) })
}

fn tests_written(id: &str, tests: &str) -> Declaration {
    Declaration::Milestone(MilestoneEvent::TestsWritten {
        milestone: mil(id),
        tests: hash(tests),
    })
}

fn implemented(id: &str, tree: &str) -> Declaration {
    Declaration::Milestone(MilestoneEvent::ImplementationDone {
        milestone: mil(id),
        tree: hash(tree),
    })
}

fn done(id: &str, seconds: u64) -> Declaration {
    Declaration::Milestone(MilestoneEvent::Done {
        milestone: mil(id),
        at: at(seconds),
    })
}

fn full_milestone(id: &str) -> Vec<Declaration> {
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

/// The reviewer refuses with these findings. The round is the board's: `round` says
/// which one the caller means, and after the last one no item is listed.
fn not_valid(round: u8, items: &[&str]) -> Declaration {
    Declaration::NotValid {
        findings: items.iter().map(|i| finding(i)).collect(),
        fixes: if round > MAX_FIX_ROUNDS {
            Vec::new()
        } else {
            items.iter().map(|i| fix(i)).collect()
        },
    }
}

fn finding(id: &str) -> Finding {
    Finding {
        title: format!("finding {id}"),
        body: String::new(),
    }
}

fn item_started(id: &str) -> Declaration {
    Declaration::Fix(FixEvent::Started { item: fix(id) })
}

fn item_done(id: &str) -> Declaration {
    Declaration::Fix(FixEvent::Done {
        item: fix(id),
        at: at(20),
    })
}

fn review_requested() -> Change {
    Change::Mission(MissionEvent::ReviewRequested { mission: mission() })
}

fn milestone_state<'a>(board: &'a Board, id: &str) -> &'a MilestoneState {
    &board.milestone(mil(id)).unwrap().state
}

fn fix_state<'a>(board: &'a Board, id: &str) -> &'a FixState {
    &board.fix(fix(id)).unwrap().state
}

fn state(board: &Board) -> MissionState {
    board.mission().state
}

/// The milestones that have left the planned state.
fn begun(board: &Board) -> usize {
    board
        .milestones()
        .iter()
        .filter(|m| m.state != MilestoneState::Planned)
        .count()
}

// The happy path

#[test]
fn a_milestone_goes_through_its_four_steps() {
    let board = run([started("MIL-0001")]);
    assert_eq!(
        milestone_state(&board, "MIL-0001"),
        &MilestoneState::Started
    );
    assert_eq!(
        board.open_milestone().unwrap().milestone.id,
        mil("MIL-0001")
    );

    assert_eq!(board.tests_hash(mil("MIL-0001")), None);

    let board = board.declare(&tests_written("MIL-0001", "aa")).unwrap().1;
    assert_eq!(
        milestone_state(&board, "MIL-0001"),
        &MilestoneState::TestsWritten
    );
    // Finding 2 of the MIS-0001 review: the hash is checked at every state.
    assert_eq!(board.tests_hash(mil("MIL-0001")), Some(&hash("aa")));
    assert_eq!(board.tree_hash(mil("MIL-0001")), None);

    let board = board.declare(&implemented("MIL-0001", "bb")).unwrap().1;
    assert_eq!(
        milestone_state(&board, "MIL-0001"),
        &MilestoneState::ImplementationDone
    );
    assert_eq!(board.tests_hash(mil("MIL-0001")), Some(&hash("aa")));
    assert_eq!(board.tree_hash(mil("MIL-0001")), Some(&hash("bb")));

    let board = board.declare(&done("MIL-0001", 10)).unwrap().1;
    assert_eq!(
        milestone_state(&board, "MIL-0001"),
        &MilestoneState::Done { at: at(10) }
    );
    assert_eq!(board.tests_hash(mil("MIL-0001")), Some(&hash("aa")));
    assert_eq!(board.tree_hash(mil("MIL-0001")), Some(&hash("bb")));
    assert!(board.open_milestone().is_none());
}

#[test]
fn the_next_milestone_may_start_after_the_close() {
    let mut events = full_milestone("MIL-0001");
    events.push(started("MIL-0002"));
    let board = run(events);
    assert_eq!(
        board.open_milestone().unwrap().milestone.id,
        mil("MIL-0002")
    );
    assert_eq!(begun(&board), 2);
}

#[test]
fn applying_an_event_does_not_change_the_previous_state() {
    let before = run([started("MIL-0001")]);
    let snapshot = before.clone();
    let _ = before.declare(&tests_written("MIL-0001", "aa")).unwrap().1;
    assert_eq!(before, snapshot);
}

// Refusals, each naming the expected step

#[test]
fn implementation_before_tests_is_refused() {
    let board = run([started("MIL-0001")]);
    let err = refusal(&board, implemented("MIL-0001", "bb"));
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
        milestone_state(&board, "MIL-0001"),
        &MilestoneState::Started
    );
}

#[test]
fn closing_without_tests_is_refused() {
    let board = run([started("MIL-0001")]);
    assert_eq!(
        refusal(&board, done("MIL-0001", 10)),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::MilestoneDone,
            expected: Step::TestsWritten,
        }
    );
}

#[test]
fn closing_without_the_implementation_is_refused() {
    let board = run([started("MIL-0001"), tests_written("MIL-0001", "aa")]);
    assert_eq!(
        refusal(&board, done("MIL-0001", 10)),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::MilestoneDone,
            expected: Step::ImplementationDone,
        }
    );
}

#[test]
fn a_step_cannot_be_declared_twice() {
    let board = run([started("MIL-0001"), tests_written("MIL-0001", "aa")]);
    assert_eq!(
        refusal(&board, tests_written("MIL-0001", "cc")),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::TestsWritten,
            expected: Step::ImplementationDone,
        }
    );
}

#[test]
fn a_second_open_milestone_is_refused() {
    let board = run([started("MIL-0001")]);
    assert_eq!(
        refusal(&board, started("MIL-0002")),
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
    let board = run([started("MIL-0001")]);
    let text = refusal(&board, started("MIL-0002")).to_string();
    assert!(text.contains("MIL-0001"), "{text}");
    assert!(text.contains("MIL-0002"), "{text}");
    assert!(text.contains("tests written"), "{text}");
    assert!(!text.contains('\n'));
}

#[test]
fn starting_the_next_milestone_before_the_close_is_refused() {
    let board = run([
        started("MIL-0001"),
        tests_written("MIL-0001", "aa"),
        implemented("MIL-0001", "bb"),
    ]);
    assert_eq!(
        refusal(&board, started("MIL-0002")),
        Refusal::MilestoneOpen {
            open: mil("MIL-0001"),
            expected: Step::MilestoneDone,
            rejected: mil("MIL-0002"),
        }
    );
}

#[test]
fn a_step_for_another_milestone_than_the_open_one_is_refused() {
    let board = run([started("MIL-0001")]);
    assert_eq!(
        refusal(&board, tests_written("MIL-0002", "aa")),
        Refusal::WrongItem {
            open: item("MIL-0001"),
            got: item("MIL-0002"),
            expected: Step::TestsWritten,
        }
    );
}

#[test]
fn a_step_with_no_open_milestone_expects_a_start() {
    let board = planned();
    assert_eq!(
        refusal(&board, tests_written("MIL-0001", "aa")),
        Refusal::OutOfOrder {
            item: item("MIL-0001"),
            got: Step::TestsWritten,
            expected: Step::MilestoneStarted,
        }
    );
    assert!(matches!(
        refusal(&board, done("MIL-0001", 1)),
        Refusal::OutOfOrder {
            expected: Step::MilestoneStarted,
            ..
        }
    ));
}

#[test]
fn a_closed_milestone_cannot_start_again() {
    let board = run(full_milestone("MIL-0001"));
    assert_eq!(
        refusal(&board, started("MIL-0001")),
        Refusal::AlreadyRecorded {
            item: item("MIL-0001")
        }
    );
}

// Plan order (finding 7 of the MIS-0001 review)

#[test]
fn a_milestone_started_out_of_order_is_refused_naming_the_expected_one() {
    let board = planned();
    let err = refusal(&board, started("MIL-0002"));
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

    let board = run(full_milestone("MIL-0001"));
    assert_eq!(
        refusal(&board, started("MIL-0003")),
        Refusal::OutOfPlan {
            got: mil("MIL-0003"),
            expected: mil("MIL-0002"),
        }
    );
    assert!(board.decide(&started("MIL-0002")).is_ok());
}

#[test]
fn a_milestone_outside_the_plan_is_refused() {
    let board = planned();
    assert_eq!(
        refusal(&board, started("MIL-0009")),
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
    let board = run(events);
    assert_eq!(begun(&board), 3);
    assert!(board.open_milestone().is_none());
}

// Test hash

#[test]
fn the_test_hash_is_kept_so_a_later_change_is_detected() {
    let board = run(full_milestone("MIL-0001"));
    assert_eq!(board.tests_hash(mil("MIL-0001")), Some(&hash("aa")));
    assert_eq!(
        board.tests_changed(mil("MIL-0001"), &hash("aa")),
        Some(false)
    );
    assert_eq!(
        board.tests_changed(mil("MIL-0001"), &hash("ab")),
        Some(true)
    );
}

#[test]
fn there_is_no_test_hash_before_tests_are_written() {
    let board = run([started("MIL-0001")]);
    assert_eq!(board.tests_hash(mil("MIL-0001")), None);
    assert_eq!(board.tests_changed(mil("MIL-0001"), &hash("aa")), None);
    assert_eq!(board.tests_hash(mil("MIL-0009")), None);
}

#[test]
fn the_tree_hash_is_kept_with_the_implementation() {
    let board = run([
        started("MIL-0001"),
        tests_written("MIL-0001", "aa"),
        implemented("MIL-0001", "bb"),
    ]);
    assert_eq!(board.tree_hash(mil("MIL-0001")), Some(&hash("bb")));
}

// Rounds of fix. A round opens with a `not valid` verdict and closes, sending the
// mission back to review, when its last item is done.

fn after_milestones() -> Vec<Declaration> {
    let mut declarations = full_milestone("MIL-0001");
    declarations.extend(full_milestone("MIL-0002"));
    declarations.extend(full_milestone("MIL-0003"));
    declarations
}

fn with(
    mut declarations: Vec<Declaration>,
    more: impl IntoIterator<Item = Declaration>,
) -> Vec<Declaration> {
    declarations.extend(more);
    declarations
}

#[test]
fn a_round_handles_its_items_one_at_a_time_then_closes() {
    let board = run(with(
        after_milestones(),
        [
            not_valid(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
            item_started("FIX-0002"),
            item_done("FIX-0002"),
        ],
    ));
    // The round is closed: it is the first, and the mission is back in review.
    assert_eq!(board.mission().round, 1);
    assert_eq!(state(&board), MissionState::Review);
    assert!(matches!(
        fix_state(&board, "FIX-0002"),
        FixState::Done { .. }
    ));
}

#[test]
fn a_round_closed_with_an_untreated_item_is_refused() {
    let board = run(with(
        after_milestones(),
        [
            not_valid(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
        ],
    ));
    assert_eq!(state(&board), MissionState::Running);
    assert_eq!(
        apply_raw(&board, vec![review_requested()]).unwrap_err(),
        Refusal::UntreatedItem {
            item: item("FIX-0002")
        }
    );
}

#[test]
fn a_round_closed_with_an_item_in_progress_is_refused() {
    let board = run(with(
        after_milestones(),
        [not_valid(1, &["FIX-0001"]), item_started("FIX-0001")],
    ));
    assert_eq!(
        apply_raw(&board, vec![review_requested()]).unwrap_err(),
        Refusal::UntreatedItem {
            item: item("FIX-0001")
        }
    );
}

#[test]
fn a_second_open_item_is_refused() {
    let board = run(with(
        after_milestones(),
        [
            not_valid(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
        ],
    ));
    assert_eq!(
        refusal(&board, item_started("FIX-0002")),
        Refusal::OutOfOrder {
            item: item("FIX-0001"),
            got: Step::ItemStarted,
            expected: Step::ItemDone,
        }
    );
}

#[test]
fn an_item_cannot_be_done_before_it_is_started() {
    let board = run(with(after_milestones(), [not_valid(1, &["FIX-0001"])]));
    assert_eq!(
        refusal(&board, item_done("FIX-0001")),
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
    let board = run(with(
        after_milestones(),
        [
            not_valid(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
        ],
    ));
    assert_eq!(
        refusal(&board, item_done("FIX-0002")),
        Refusal::WrongItem {
            open: item("FIX-0001"),
            got: item("FIX-0002"),
            expected: Step::ItemDone,
        }
    );
    assert_eq!(fix_state(&board, "FIX-0002"), &FixState::Pending);
}

#[test]
fn an_item_outside_the_round_is_unknown() {
    let board = run(with(after_milestones(), [not_valid(1, &["FIX-0001"])]));
    assert_eq!(
        refusal(&board, item_started("FIX-0009")),
        Refusal::UnknownItem {
            item: item("FIX-0009")
        }
    );
}

#[test]
fn a_finished_item_cannot_be_started_or_done_again() {
    let board = run(with(
        after_milestones(),
        [
            not_valid(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
        ],
    ));
    assert_eq!(
        refusal(&board, item_started("FIX-0001")),
        Refusal::AlreadyRecorded {
            item: item("FIX-0001")
        }
    );
    assert_eq!(
        refusal(&board, item_done("FIX-0001")),
        Refusal::AlreadyRecorded {
            item: item("FIX-0001")
        }
    );
}

#[test]
fn item_steps_need_an_open_round() {
    let board = run(after_milestones());
    assert_eq!(
        refusal(&board, item_started("FIX-0001")),
        Refusal::NoRoundOpen
    );
    // Already in review: there is no round to close.
    assert_eq!(
        apply_raw(&board, vec![review_requested()]).unwrap_err(),
        Refusal::MissionOutOfOrder {
            mission: mission(),
            got: MissionStep::ReviewRequested,
            state: MissionState::Review,
        }
    );
}

#[test]
fn a_round_cannot_open_while_a_milestone_is_open() {
    let board = run([started("MIL-0001"), tests_written("MIL-0001", "aa")]);
    assert_eq!(
        refusal(&board, not_valid(1, &["FIX-0001"])),
        Refusal::MissionOutOfOrder {
            mission: mission(),
            got: MissionStep::Verdict,
            state: MissionState::Running,
        }
    );
}

#[test]
fn a_round_needs_finished_milestones_and_items() {
    assert_eq!(
        refusal(&planned(), not_valid(1, &["FIX-0001"])),
        Refusal::MissionOutOfOrder {
            mission: mission(),
            got: MissionStep::Verdict,
            state: MissionState::Ready,
        }
    );
    let board = run(after_milestones());
    assert_eq!(refusal(&board, not_valid(1, &[])), Refusal::EmptyRound);
    assert_eq!(
        refusal(&board, not_valid(1, &["FIX-0001", "FIX-0001"])),
        Refusal::AlreadyRecorded {
            item: item("FIX-0001")
        }
    );
}

#[test]
fn review_needs_every_planned_milestone_done() {
    let board = run(full_milestone("MIL-0001"));
    assert_eq!(state(&board), MissionState::Running);
    assert_eq!(
        apply_raw(&board, vec![review_requested()]).unwrap_err(),
        Refusal::UnfinishedMilestone {
            milestone: mil("MIL-0002")
        }
    );
}

#[test]
fn review_needs_a_milestone() {
    let mut empty = Board::new(Mission::new(mission(), "Empty"), Vec::new())
        .unwrap()
        .declare(&Declaration::Validate)
        .unwrap()
        .1;
    empty = apply_raw(
        &empty,
        vec![Change::Mission(MissionEvent::Started {
            mission: mission(),
        })],
    )
    .unwrap();
    assert_eq!(
        apply_raw(&empty, vec![review_requested()]).unwrap_err(),
        Refusal::NothingToReview
    );
}

#[test]
fn rounds_are_numbered_in_sequence() {
    let board = run(after_milestones());
    // Built by hand: `declare` numbers the round itself.
    assert_eq!(
        apply_raw(
            &board,
            vec![
                Change::Mission(MissionEvent::Verdict {
                    mission: mission(),
                    verdict: Verdict::NotValid,
                    fixes: vec![fix("FIX-0001")],
                    findings: Vec::new(),
                }),
                Change::NewFix(fix_item("FIX-0001", 2)),
            ]
        )
        .unwrap_err(),
        Refusal::RoundOutOfSequence {
            expected: 1,
            got: 2
        }
    );
}

#[test]
fn a_round_cannot_open_while_another_is_open() {
    let board = run(with(after_milestones(), [not_valid(1, &["FIX-0001"])]));
    assert_eq!(
        refusal(&board, not_valid(2, &["FIX-0002"])),
        Refusal::MissionOutOfOrder {
            mission: mission(),
            got: MissionStep::Verdict,
            state: MissionState::Running,
        }
    );
}

#[test]
fn milestone_steps_are_refused_once_rounds_have_begun() {
    let board = run(with(after_milestones(), [not_valid(1, &["FIX-0001"])]));
    assert_eq!(
        refusal(&board, started("MIL-0002")),
        Refusal::MilestonePhaseOver
    );
}

#[test]
fn an_item_id_cannot_be_reused_across_rounds() {
    let board = run(with(after_milestones(), through_round(1, "FIX-0001")));
    assert_eq!(
        refusal(&board, not_valid(2, &["FIX-0001"])),
        Refusal::AlreadyRecorded {
            item: item("FIX-0001")
        }
    );
}

#[test]
fn a_fix_item_belongs_to_the_mission() {
    let board = run(after_milestones());
    let mut stranger = fix_item("FIX-0001", 1);
    stranger.mission = MissionId::new(2);
    // Built by hand: `declare` gives every item the board's mission.
    let group = Group::new(vec![
        Change::Mission(MissionEvent::Verdict {
            mission: mission(),
            verdict: Verdict::NotValid,
            fixes: vec![fix("FIX-0001")],
            findings: Vec::new(),
        }),
        Change::NewFix(stranger),
    ]);
    assert_eq!(
        board.apply(&group).unwrap_err(),
        Refusal::OtherMission {
            expected: mission(),
            got: MissionId::new(2),
        }
    );
}

// Verdicts and the end of the flow (finding 8)

fn through_round(round: u8, id: &str) -> Vec<Declaration> {
    vec![not_valid(round, &[id]), item_started(id), item_done(id)]
}

fn three_rounds() -> Vec<Declaration> {
    let mut declarations = after_milestones();
    declarations.extend(through_round(1, "FIX-0001"));
    declarations.extend(through_round(2, "FIX-0002"));
    declarations.extend(through_round(3, "FIX-0003"));
    declarations
}

#[test]
fn a_valid_verdict_ends_in_done() {
    let board = run(after_milestones());
    assert_eq!(state(&board), MissionState::Review);
    assert_eq!(
        group(&board, Declaration::Valid),
        [Change::Mission(MissionEvent::Verdict {
            mission: mission(),
            verdict: Verdict::Valid,
            fixes: Vec::new(),
            findings: Vec::new()
        })]
    );
    let board = board.declare(&Declaration::Valid).unwrap().1;
    assert_eq!(state(&board), MissionState::Done);
    // Done is an end: nothing more is accepted.
    assert!(matches!(
        refusal(&board, Declaration::Valid),
        Refusal::MissionOutOfOrder {
            state: MissionState::Done,
            ..
        }
    ));
}

#[test]
fn a_valid_verdict_after_a_round_ends_in_done() {
    let board = run(with(
        with(after_milestones(), through_round(1, "FIX-0001")),
        [Declaration::Valid],
    ));
    assert_eq!(state(&board), MissionState::Done);
    assert_eq!(board.mission().round, 1);
}

#[test]
fn a_not_valid_verdict_opens_a_fix_round() {
    let board = run(after_milestones());
    let changes = group(&board, not_valid(1, &["FIX-0001", "FIX-0002"]));
    assert_eq!(
        changes,
        [
            Change::Mission(MissionEvent::Verdict {
                mission: mission(),
                verdict: Verdict::NotValid,
                fixes: vec![fix("FIX-0001"), fix("FIX-0002")],
                findings: Vec::new()
            }),
            Change::NewFix(fix_item("FIX-0001", 1)),
            Change::NewFix(fix_item("FIX-0002", 1)),
        ]
    );
    let board = board
        .declare(&not_valid(1, &["FIX-0001", "FIX-0002"]))
        .unwrap()
        .1;
    assert_eq!(state(&board), MissionState::Running);
    assert_eq!(board.mission().round, 1);
    assert_eq!(fix_state(&board, "FIX-0001"), &FixState::Pending);
    assert_eq!(fix_state(&board, "FIX-0002"), &FixState::Pending);
}

#[test]
fn no_problem_before_the_third_round_is_closed() {
    let board = run(with(
        with(after_milestones(), through_round(1, "FIX-0001")),
        [not_valid(2, &["FIX-0002"])],
    ));
    assert_eq!(state(&board), MissionState::Running);
    assert_eq!(board.mission().round, 2);
}

#[test]
fn a_refusal_after_the_third_round_ends_in_problem() {
    let board = run(three_rounds());
    assert_eq!(state(&board), MissionState::Review);
    assert_eq!(board.mission().round, MAX_FIX_ROUNDS);
    // The findings of this refusal open no round: a human decides.
    assert_eq!(
        group(&board, not_valid(4, &["FIX-0004"])),
        [Change::Mission(MissionEvent::Verdict {
            mission: mission(),
            verdict: Verdict::NotValid,
            fixes: Vec::new(),
            findings: vec![finding("FIX-0004")]
        })]
    );
    let board = board.declare(&not_valid(4, &["FIX-0004"])).unwrap().1;
    assert_eq!(state(&board), MissionState::Problem);
    assert_eq!(board.fix(fix("FIX-0004")), None);
}

#[test]
fn a_fourth_round_is_refused() {
    let board = run(with(three_rounds(), [not_valid(4, &["FIX-0004"])]));
    assert_eq!(state(&board), MissionState::Problem);
    assert_eq!(
        apply_raw(&board, vec![Change::NewFix(fix_item("FIX-0004", 4))]).unwrap_err(),
        Refusal::FixRoundsExhausted {
            max: MAX_FIX_ROUNDS
        }
    );
    // Even read back from refs, a fourth round cannot be opened from review.
    let in_review = run(three_rounds());
    assert_eq!(
        apply_raw(
            &in_review,
            vec![
                Change::Mission(MissionEvent::Verdict {
                    mission: mission(),
                    verdict: Verdict::NotValid,
                    fixes: Vec::new(),
                    findings: Vec::new()
                }),
                Change::NewFix(fix_item("FIX-0004", 4)),
            ]
        )
        .unwrap_err(),
        Refusal::FixRoundsExhausted {
            max: MAX_FIX_ROUNDS
        }
    );
}

#[test]
fn a_problem_cannot_be_declared_twice() {
    let board = run(with(three_rounds(), [not_valid(4, &["FIX-0004"])]));
    assert_eq!(
        refusal(&board, not_valid(4, &["FIX-0005"])),
        Refusal::MissionOutOfOrder {
            mission: mission(),
            got: MissionStep::Verdict,
            state: MissionState::Problem,
        }
    );
}

#[test]
fn a_problem_waits_for_the_round_to_be_closed() {
    let mut declarations = after_milestones();
    declarations.extend(through_round(1, "FIX-0001"));
    declarations.extend(through_round(2, "FIX-0002"));
    declarations.push(not_valid(3, &["FIX-0003"]));
    let board = run(declarations);
    assert_eq!(
        refusal(&board, not_valid(4, &["FIX-0004"])),
        Refusal::MissionOutOfOrder {
            mission: mission(),
            got: MissionStep::Verdict,
            state: MissionState::Running,
        }
    );
}

// Mission states

#[test]
fn a_mission_goes_from_draft_to_done() {
    let board = draft();
    assert_eq!(state(&board), MissionState::Draft);
    assert!(matches!(
        refusal(&board, started("MIL-0001")),
        Refusal::MissionNotRunning {
            state: MissionState::Draft,
            ..
        }
    ));
    let board = board.declare(&Declaration::Validate).unwrap().1;
    assert_eq!(state(&board), MissionState::Ready);
    let board = board.declare(&started("MIL-0001")).unwrap().1;
    assert_eq!(state(&board), MissionState::Running);
    let board = run(after_milestones());
    assert_eq!(state(&board), MissionState::Review);
    let board = board.declare(&Declaration::Valid).unwrap().1;
    assert_eq!(state(&board), MissionState::Done);
}

#[test]
fn a_mission_is_validated_once() {
    assert_eq!(
        refusal(&planned(), Declaration::Validate),
        Refusal::MissionOutOfOrder {
            mission: mission(),
            got: MissionStep::Validated,
            state: MissionState::Ready,
        }
    );
}

#[test]
fn the_mission_state_is_a_fold_of_its_own_events() {
    let start = MissionSnapshot::new(draft().mission().mission.clone());
    let events = [
        MissionEvent::Validated { mission: mission() },
        MissionEvent::Started { mission: mission() },
        MissionEvent::ReviewRequested { mission: mission() },
        MissionEvent::Verdict {
            mission: mission(),
            verdict: Verdict::NotValid,
            fixes: Vec::new(),
            findings: Vec::new(),
        },
        MissionEvent::ReviewRequested { mission: mission() },
        MissionEvent::Verdict {
            mission: mission(),
            verdict: Verdict::Valid,
            fixes: Vec::new(),
            findings: Vec::new(),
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
    assert_eq!(incremental.state, MissionState::Done);
    assert_eq!(incremental.round, 1);
    assert_eq!(
        start
            .apply(&MissionEvent::Validated {
                mission: MissionId::new(2)
            })
            .unwrap_err(),
        Refusal::OtherMission {
            expected: mission(),
            got: MissionId::new(2),
        }
    );
}

#[test]
fn every_mission_state_has_a_name() {
    for (state, text) in [
        (MissionState::Draft, "draft"),
        (MissionState::Ready, "ready"),
        (MissionState::Running, "running"),
        (MissionState::Review, "review"),
        (MissionState::Done, "done"),
        (MissionState::Problem, "problem"),
    ] {
        assert_eq!(state.to_string(), text);
    }
}

#[test]
fn a_mission_snapshot_round_trips_through_its_format() {
    let board = run(with(after_milestones(), [not_valid(1, &["FIX-0001"])]));
    let snapshot = board.mission().clone();
    let text = serde_json::to_string(&snapshot).unwrap();
    assert!(text.contains("\"MIS-0001\""), "{text}");
    assert!(text.contains("\"running\""), "{text}");
    let read: MissionSnapshot = serde_json::from_str(&text).unwrap();
    assert_eq!(read, snapshot);
}

#[test]
fn a_board_is_rebuilt_from_the_snapshots_of_its_entities() {
    let board = run(with(after_milestones(), [not_valid(1, &["FIX-0001"])]));
    let rebuilt = Board::from_snapshots(
        board.mission().clone(),
        board.milestones().to_vec(),
        board.fixes().to_vec(),
    )
    .unwrap();
    assert_eq!(rebuilt, board);
}

#[test]
fn a_board_refuses_a_plan_with_issues() {
    let mut mission = Mission::new(mission(), "Model");
    mission.milestones = vec![mil("MIL-0001"), mil("MIL-0003")];
    let issues = Board::new(
        mission,
        vec![definition("MIL-0001"), definition("MIL-0003")],
    )
    .unwrap_err();
    assert_eq!(
        issues,
        [PlanIssue::Gap {
            missing: NonZeroU32::new(2).unwrap()
        }]
    );
}

// Groups of events that touch several entities (DEC-0009)

#[test]
fn the_last_milestone_done_and_the_mission_to_review_are_one_group() {
    let mut declarations = full_milestone("MIL-0001");
    declarations.extend(full_milestone("MIL-0002"));
    declarations.extend(full_milestone("MIL-0003"));
    declarations.pop();
    let board = run(declarations);
    let group = board.decide(&done("MIL-0003", 30)).unwrap();
    assert_eq!(
        group.changes(),
        [
            Change::Milestone(MilestoneEvent::Done {
                milestone: mil("MIL-0003"),
                at: at(30),
            }),
            Change::Mission(MissionEvent::ReviewRequested { mission: mission() }),
        ]
    );
    assert_eq!(
        group.entities(),
        [
            EntityId::Milestone(mil("MIL-0003")),
            EntityId::Mission(mission())
        ]
    );
    let after = board.apply(&group).unwrap();
    assert_eq!(state(&after), MissionState::Review);
    assert_eq!(
        milestone_state(&after, "MIL-0003"),
        &MilestoneState::Done { at: at(30) }
    );
}

#[test]
fn a_milestone_done_before_the_last_is_a_group_of_one() {
    let mut declarations = full_milestone("MIL-0001");
    declarations.pop();
    let board = run(declarations);
    assert_eq!(
        group(&board, done("MIL-0001", 10)),
        [Change::Milestone(MilestoneEvent::Done {
            milestone: mil("MIL-0001"),
            at: at(10),
        })]
    );
}

#[test]
fn the_first_milestone_started_moves_the_mission_to_running() {
    assert_eq!(
        group(&planned(), started("MIL-0001")),
        [
            Change::Mission(MissionEvent::Started { mission: mission() }),
            Change::Milestone(MilestoneEvent::Started {
                milestone: mil("MIL-0001")
            }),
        ]
    );
    let board = run(full_milestone("MIL-0001"));
    assert_eq!(
        group(&board, started("MIL-0002")),
        [Change::Milestone(MilestoneEvent::Started {
            milestone: mil("MIL-0002")
        })]
    );
}

#[test]
fn the_last_fix_item_done_and_the_mission_to_review_are_one_group() {
    let board = run(with(
        after_milestones(),
        [not_valid(1, &["FIX-0001"]), item_started("FIX-0001")],
    ));
    assert_eq!(
        group(&board, item_done("FIX-0001")),
        [
            Change::Fix(FixEvent::Done {
                item: fix("FIX-0001"),
                at: at(20),
            }),
            review_requested(),
        ]
    );
}

#[test]
fn a_refused_group_changes_nothing() {
    let board = run(full_milestone("MIL-0001"));
    let before = board.clone();
    // The second change is refused, so the first is not kept either.
    let err = apply_raw(
        &board,
        vec![
            Change::Milestone(MilestoneEvent::Started {
                milestone: mil("MIL-0002"),
            }),
            review_requested(),
        ],
    )
    .unwrap_err();
    assert_eq!(
        err,
        Refusal::UnfinishedMilestone {
            milestone: mil("MIL-0002")
        }
    );
    assert_eq!(board, before);
}

#[test]
fn a_change_names_its_entity() {
    assert_eq!(review_requested().entity(), EntityId::Mission(mission()));
    assert_eq!(
        Change::NewFix(fix_item("FIX-0007", 1)).entity(),
        EntityId::Fix(fix("FIX-0007"))
    );
    assert_eq!(
        Change::Fix(FixEvent::Started {
            item: fix("FIX-0007")
        })
        .entity(),
        EntityId::Fix(fix("FIX-0007"))
    );
}

// Groups read back from the refs: a group must not leave the mission in a state that
// only its missing half could exit (finding 3 of the MIS-0002 review).

#[test]
fn a_group_that_leaves_every_milestone_done_without_review_is_refused() {
    let mut declarations = after_milestones();
    declarations.pop();
    let board = run(declarations);
    let before = board.clone();
    let last_done = Change::Milestone(MilestoneEvent::Done {
        milestone: mil("MIL-0003"),
        at: at(30),
    });
    assert_eq!(
        apply_raw(&board, vec![last_done.clone()]).unwrap_err(),
        Refusal::ReviewNotRequested { mission: mission() }
    );
    assert_eq!(board, before);
    assert_eq!(state(&board), MissionState::Running);
    // With the review request in the same group, the same change is accepted.
    let after = apply_raw(&board, vec![last_done, review_requested()]).unwrap();
    assert_eq!(state(&after), MissionState::Review);
}

#[test]
fn a_group_that_leaves_every_fix_item_done_without_review_is_refused() {
    let board = run(with(
        after_milestones(),
        [not_valid(1, &["FIX-0001"]), item_started("FIX-0001")],
    ));
    let last_done = Change::Fix(FixEvent::Done {
        item: fix("FIX-0001"),
        at: at(20),
    });
    assert_eq!(
        apply_raw(&board, vec![last_done.clone()]).unwrap_err(),
        Refusal::ReviewNotRequested { mission: mission() }
    );
    let after = apply_raw(&board, vec![last_done, review_requested()]).unwrap();
    assert_eq!(state(&after), MissionState::Review);
}

#[test]
fn the_refusal_of_a_missing_review_names_the_mission() {
    let text = Refusal::ReviewNotRequested { mission: mission() }.to_string();
    assert!(text.contains("MIS-0001"), "{text}");
    assert!(text.contains("review"), "{text}");
}

// A fix item is created only with the verdict that opens its round (finding 4).

#[test]
fn a_fix_item_outside_the_opening_verdicts_group_is_refused() {
    let opened = run(with(after_milestones(), [not_valid(1, &["FIX-0001"])]));
    assert_eq!(
        apply_raw(&opened, vec![Change::NewFix(fix_item("FIX-0002", 1))]).unwrap_err(),
        Refusal::FixOutsideVerdict {
            item: fix("FIX-0002")
        }
    );
    let treating = run(with(
        after_milestones(),
        [not_valid(1, &["FIX-0001"]), item_started("FIX-0001")],
    ));
    assert_eq!(
        apply_raw(&treating, vec![Change::NewFix(fix_item("FIX-0002", 1))]).unwrap_err(),
        Refusal::FixOutsideVerdict {
            item: fix("FIX-0002")
        }
    );
    // In the verdict's own group, read back from the refs, items are accepted.
    let in_review = run(after_milestones());
    let after = apply_raw(
        &in_review,
        vec![
            Change::Mission(MissionEvent::Verdict {
                mission: mission(),
                verdict: Verdict::NotValid,
                fixes: vec![fix("FIX-0001"), fix("FIX-0002")],
                findings: Vec::new(),
            }),
            Change::NewFix(fix_item("FIX-0001", 1)),
            Change::NewFix(fix_item("FIX-0002", 1)),
        ],
    )
    .unwrap();
    assert_eq!(after.fixes().len(), 2);
    let text = Refusal::FixOutsideVerdict {
        item: fix("FIX-0002"),
    }
    .to_string();
    assert!(text.contains("FIX-0002"), "{text}");
}

// Snapshots read from storage are checked before a board is built from them
// (finding 7 of the MIS-0002 review).

fn in_round_one() -> Board {
    run(with(after_milestones(), [not_valid(1, &["FIX-0001"])]))
}

fn rebuild(
    mission: MissionSnapshot,
    milestones: Vec<crate::progress::MilestoneSnapshot>,
    fixes: Vec<FixSnapshot>,
) -> Result<Board, BoardError> {
    Board::from_snapshots(mission, milestones, fixes)
}

#[test]
fn a_mission_snapshot_with_round_9_is_refused() {
    let board = in_round_one();
    let mut snapshot = board.mission().clone();
    snapshot.round = 9;
    let issue = SnapshotIssue::RoundOutOfRange {
        mission: mission(),
        round: 9,
    };
    assert_eq!(snapshot.validate(), Err(issue.clone()));
    assert_eq!(
        rebuild(
            snapshot,
            board.milestones().to_vec(),
            board.fixes().to_vec()
        )
        .unwrap_err(),
        BoardError::Snapshot(issue.clone())
    );
    // The format reads it back as it is: only validation refuses it.
    let text = serde_json::to_string(board.mission())
        .unwrap()
        .replace("\"round\":1", "\"round\":9");
    let read: MissionSnapshot = serde_json::from_str(&text).unwrap();
    assert_eq!(read.validate(), Err(issue));
    // Every round the flow can reach is valid.
    for round in 0..=MAX_FIX_ROUNDS {
        let mut snapshot = board.mission().clone();
        snapshot.round = round;
        assert_eq!(snapshot.validate(), Ok(()), "{round}");
    }
}

#[test]
fn a_done_milestone_without_test_hash_is_refused_by_from_snapshots() {
    let board = in_round_one();
    let mut milestones = board.milestones().to_vec();
    if let Some(first) = milestones.first_mut() {
        first.tests = None;
    }
    assert_eq!(
        rebuild(board.mission().clone(), milestones, board.fixes().to_vec()).unwrap_err(),
        BoardError::Snapshot(SnapshotIssue::MissingTestHash {
            milestone: mil("MIL-0001")
        })
    );
}

#[test]
fn a_fix_item_of_another_mission_is_refused_by_from_snapshots() {
    let board = in_round_one();
    let mut fixes = board.fixes().to_vec();
    fixes.push(FixSnapshot::new(FixItem::new(
        fix("FIX-0009"),
        MissionId::new(2),
        1,
        "elsewhere",
    )));
    assert_eq!(
        rebuild(board.mission().clone(), board.milestones().to_vec(), fixes).unwrap_err(),
        BoardError::Snapshot(SnapshotIssue::FixOfOtherMission {
            item: fix("FIX-0009"),
            mission: MissionId::new(2),
            expected: mission(),
        })
    );
}

#[test]
fn a_fix_item_of_a_round_not_opened_is_refused_by_from_snapshots() {
    let board = in_round_one();
    let mut fixes = board.fixes().to_vec();
    fixes.push(FixSnapshot::new(fix_item("FIX-0002", 2)));
    assert_eq!(
        rebuild(board.mission().clone(), board.milestones().to_vec(), fixes).unwrap_err(),
        BoardError::Snapshot(SnapshotIssue::FixRoundNotOpened {
            item: fix("FIX-0002"),
            round: 2,
            opened: 1,
        })
    );
    // Before any round, no fix item belongs.
    let running = run(full_milestone("MIL-0001"));
    assert_eq!(
        rebuild(
            running.mission().clone(),
            running.milestones().to_vec(),
            vec![FixSnapshot::new(fix_item("FIX-0001", 1))]
        )
        .unwrap_err(),
        BoardError::Snapshot(SnapshotIssue::FixRoundNotOpened {
            item: fix("FIX-0001"),
            round: 1,
            opened: 0,
        })
    );
}

#[test]
fn a_plan_issue_is_still_reported_by_from_snapshots() {
    let board = in_round_one();
    let mut milestones = board.milestones().to_vec();
    milestones.pop();
    assert_eq!(
        rebuild(board.mission().clone(), milestones, board.fixes().to_vec()).unwrap_err(),
        BoardError::Plan(vec![PlanIssue::Missing {
            milestone: mil("MIL-0003")
        }])
    );
}

#[test]
fn a_valid_board_is_rebuilt_at_every_step_of_the_flow() {
    let mut declarations = with(
        after_milestones(),
        [
            not_valid(1, &["FIX-0001"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
            Declaration::Valid,
        ],
    );
    let mut board = planned();
    for declaration in declarations.drain(..) {
        board = board.declare(&declaration).unwrap().1;
        let rebuilt = rebuild(
            board.mission().clone(),
            board.milestones().to_vec(),
            board.fixes().to_vec(),
        )
        .unwrap();
        assert_eq!(rebuilt, board);
    }
    assert_eq!(state(&board), MissionState::Done);
}

/// NB-0005: a check over a list of records also reports two records of one identifier.
#[test]
fn a_fix_item_given_twice_is_refused_by_from_snapshots() {
    let board = in_round_one();
    let mut fixes = board.fixes().to_vec();
    fixes.push(FixSnapshot::new(fix_item("FIX-0001", 1)));
    assert_eq!(
        rebuild(board.mission().clone(), board.milestones().to_vec(), fixes).unwrap_err(),
        BoardError::Snapshot(SnapshotIssue::DuplicateFix {
            item: fix("FIX-0001")
        })
    );
}

/// What only whole groups produce is checked too: a board that holds one change of a
/// transition and not the others is refused, whichever entity was written alone.
#[test]
fn a_board_left_half_way_through_a_transition_is_refused_by_from_snapshots() {
    fn alone<S: Snapshot>(snapshot: &mut S, event: &S::Event) {
        *snapshot = snapshot.apply(event).unwrap();
    }
    fn rebuilt(board: &Board) -> Result<Board, BoardError> {
        rebuild(
            board.mission().clone(),
            board.milestones().to_vec(),
            board.fixes().to_vec(),
        )
    }

    // The first milestone started without the mission.
    let mut board = planned();
    alone(
        &mut board.milestones[0],
        &MilestoneEvent::Started {
            milestone: mil("MIL-0001"),
        },
    );
    assert_eq!(
        rebuilt(&board).unwrap_err(),
        BoardError::Flow(FlowIssue::MovedBeforeStart {
            mission: mission(),
            state: MissionState::Ready,
            milestone: mil("MIL-0001"),
        })
    );

    // The last milestone done without the review request.
    let mut declarations = after_milestones();
    declarations.pop();
    let mut board = run(declarations);
    alone(
        &mut board.milestones[2],
        &MilestoneEvent::Done {
            milestone: mil("MIL-0003"),
            at: at(10),
        },
    );
    assert_eq!(
        rebuilt(&board).unwrap_err(),
        BoardError::Flow(FlowIssue::ReviewNotRequested { mission: mission() })
    );

    // The review requested while a milestone is still open.
    let mut board = run(full_milestone("MIL-0001"));
    alone(
        &mut board.mission,
        &MissionEvent::ReviewRequested { mission: mission() },
    );
    assert_eq!(
        rebuilt(&board).unwrap_err(),
        BoardError::Flow(FlowIssue::Unfinished {
            mission: mission(),
            state: MissionState::Review,
            round: 0,
            item: item("MIL-0002"),
        })
    );

    // A not-valid verdict without the items of the round it opens.
    let mut board = run(after_milestones());
    alone(
        &mut board.mission,
        &MissionEvent::Verdict {
            mission: mission(),
            verdict: Verdict::NotValid,
            fixes: Vec::new(),
            findings: Vec::new(),
        },
    );
    assert_eq!(
        rebuilt(&board).unwrap_err(),
        BoardError::Flow(FlowIssue::EmptyRound {
            mission: mission(),
            round: 1,
        })
    );

    // The last item of a round done without the review request.
    let mut board = in_round_one();
    alone(
        &mut board.fixes[0],
        &FixEvent::Started {
            item: fix("FIX-0001"),
        },
    );
    alone(
        &mut board.fixes[0],
        &FixEvent::Done {
            item: fix("FIX-0001"),
            at: at(20),
        },
    );
    assert_eq!(
        rebuilt(&board).unwrap_err(),
        BoardError::Flow(FlowIssue::ReviewNotRequested { mission: mission() })
    );

    // The message names the mission on one line.
    let text = BoardError::Flow(FlowIssue::ReviewNotRequested { mission: mission() }).to_string();
    assert!(text.contains("MIS-0001") && !text.contains('\n'), "{text}");
}

#[test]
fn mission_events_round_trip_through_their_format() {
    for event in [
        MissionEvent::Validated { mission: mission() },
        MissionEvent::Started { mission: mission() },
        MissionEvent::ReviewRequested { mission: mission() },
        MissionEvent::Verdict {
            mission: mission(),
            verdict: Verdict::Valid,
            fixes: Vec::new(),
            findings: Vec::new(),
        },
        MissionEvent::Verdict {
            mission: mission(),
            verdict: Verdict::NotValid,
            fixes: Vec::new(),
            findings: Vec::new(),
        },
    ] {
        let text = serde_json::to_string(&event).unwrap();
        assert!(text.contains("\"MIS-0001\""), "{text}");
        assert_eq!(serde_json::from_str::<MissionEvent>(&text).unwrap(), event);
    }
    let text = serde_json::to_string(&MissionEvent::Verdict {
        mission: mission(),
        verdict: Verdict::NotValid,
        fixes: Vec::new(),
        findings: Vec::new(),
    })
    .unwrap();
    assert!(text.contains("not_valid"), "{text}");
}

/// The key a state is written under in its snapshot.
fn written_as(value: serde_json::Value) -> String {
    match value {
        serde_json::Value::String(name) => name,
        serde_json::Value::Object(map) => map.keys().next().unwrap().clone(),
        other => panic!("a state is written as a name: {other}"),
    }
}

#[test]
fn every_state_has_the_name_its_snapshot_writes() {
    let missions: Vec<String> = MissionState::ALL
        .iter()
        .map(|state| written_as(serde_json::to_value(state).unwrap()))
        .collect();
    assert_eq!(state_names(EntityKind::Mission), missions.as_slice());
    for state in MissionState::ALL {
        assert_eq!(
            state.as_str(),
            written_as(serde_json::to_value(state).unwrap())
        );
    }

    let milestones = [
        MilestoneState::Planned,
        MilestoneState::Started,
        MilestoneState::TestsWritten,
        MilestoneState::ImplementationDone,
        MilestoneState::Done { at: at(1) },
    ];
    let names: Vec<String> = milestones
        .iter()
        .map(|state| written_as(serde_json::to_value(state).unwrap()))
        .collect();
    assert_eq!(state_names(EntityKind::Milestone), names.as_slice());
    for state in &milestones {
        assert_eq!(
            state.name(),
            written_as(serde_json::to_value(state).unwrap())
        );
    }

    let fixes = [
        FixState::Pending,
        FixState::Started,
        FixState::Done { at: at(1) },
    ];
    let names: Vec<String> = fixes
        .iter()
        .map(|state| written_as(serde_json::to_value(state).unwrap()))
        .collect();
    assert_eq!(state_names(EntityKind::Fix), names.as_slice());
    for state in &fixes {
        assert_eq!(
            state.name(),
            written_as(serde_json::to_value(state).unwrap())
        );
    }

    assert_eq!(
        state_names(EntityKind::Decision),
        ["proposed", "draft", "accepted", "rejected", "superseded"]
    );
    assert!(state_names(EntityKind::Drive).is_empty());
}

#[test]
fn a_state_name_is_parsed_against_its_type() {
    assert_eq!(parse_state(EntityKind::Mission, "problem"), Ok("problem"));
    assert_eq!(
        parse_state(EntityKind::Milestone, "tests_written"),
        Ok("tests_written")
    );
    assert_eq!(parse_state(EntityKind::Fix, "pending"), Ok("pending"));
    assert_eq!(
        parse_state(EntityKind::Decision, "proposed"),
        Ok("proposed")
    );
    let err = parse_state(EntityKind::Mission, "pending").unwrap_err();
    assert_eq!(err.input, "pending");
    assert!(err.to_string().contains("draft, ready"), "{err}");
    assert!(parse_state(EntityKind::Drive, "draft").is_err());
    assert!(parse_state(EntityKind::Mission, "Draft").is_err());
    assert!(parse_state(EntityKind::Mission, "").is_err());
}

// MIS-0007: the round a refusal would open, known before its findings have identifiers,
// and the human's decision on a mission in problem.

#[test]
fn the_round_a_refusal_opens_is_known_before_its_findings_have_identifiers() {
    assert_eq!(run(after_milestones()).next_round(), Some(1));
    let board = run(with(after_milestones(), through_round(1, "FIX-0001")));
    assert_eq!(board.next_round(), Some(2));
    // After the last round, a refusal opens none: the mission goes to problem.
    assert_eq!(run(three_rounds()).next_round(), None);
}

fn in_problem() -> Board {
    run(with(three_rounds(), [not_valid(4, &["FIX-0004"])]))
}

fn resolve(resolution: Resolution) -> Declaration {
    Declaration::Resolve { resolution }
}

#[test]
fn a_human_resolves_a_mission_in_problem_as_done_or_abandoned() {
    let problem = in_problem();
    assert_eq!(state(&problem), MissionState::Problem);
    for (resolution, expected) in [
        (Resolution::Done, MissionState::Done),
        (Resolution::Abandoned, MissionState::Abandoned),
    ] {
        let (group, board) = problem.declare(&resolve(resolution)).unwrap();
        assert_eq!(
            group.changes(),
            [Change::Mission(MissionEvent::Resolved {
                mission: mission(),
                resolution,
            })]
        );
        assert_eq!(state(&board), expected);
        assert_eq!(board.mission().round, MAX_FIX_ROUNDS);
        assert_eq!(problem.apply(&group).unwrap(), board);
        // Read back from its snapshots, the board is one whole groups make.
        assert_eq!(
            Board::from_snapshots(
                board.mission().clone(),
                board.milestones().to_vec(),
                board.fixes().to_vec()
            )
            .unwrap(),
            board
        );
        // Nothing follows a resolution.
        assert_eq!(
            refusal(&board, resolve(resolution)),
            Refusal::MissionOutOfOrder {
                mission: mission(),
                got: MissionStep::Resolved,
                state: expected,
            }
        );
        assert_eq!(
            refusal(&board, Declaration::Valid),
            Refusal::MissionOutOfOrder {
                mission: mission(),
                got: MissionStep::Verdict,
                state: expected,
            }
        );
    }
}

#[test]
fn only_a_mission_in_problem_is_resolved() {
    for board in [
        draft(),
        planned(),
        run([started("MIL-0001")]),
        run(after_milestones()),
        run(with(after_milestones(), [Declaration::Valid])),
        run(with(after_milestones(), [not_valid(1, &["FIX-0001"])])),
    ] {
        for resolution in [Resolution::Done, Resolution::Abandoned] {
            assert_eq!(
                refusal(&board, resolve(resolution)),
                Refusal::MissionOutOfOrder {
                    mission: mission(),
                    got: MissionStep::Resolved,
                    state: state(&board),
                }
            );
        }
    }
}

#[test]
fn an_abandoned_mission_and_its_resolution_have_names_and_round_trip() {
    assert_eq!(MissionState::Abandoned.to_string(), "abandoned");
    assert!(MissionState::ALL.contains(&MissionState::Abandoned));
    assert_eq!(
        parse_state(EntityKind::Mission, "abandoned"),
        Ok("abandoned")
    );
    assert_eq!(MissionStep::Resolved.to_string(), "resolution");
    let board = in_problem()
        .declare(&resolve(Resolution::Abandoned))
        .unwrap()
        .1;
    let text = serde_json::to_string(board.mission()).unwrap();
    assert!(text.contains("\"abandoned\""), "{text}");
    assert_eq!(
        serde_json::from_str::<MissionSnapshot>(&text).unwrap(),
        *board.mission()
    );
    for resolution in [Resolution::Done, Resolution::Abandoned] {
        let event = MissionEvent::Resolved {
            mission: mission(),
            resolution,
        };
        let text = serde_json::to_string(&event).unwrap();
        assert!(text.contains(resolution.as_str()), "{text}");
        assert_eq!(serde_json::from_str::<MissionEvent>(&text).unwrap(), event);
        assert_eq!(event.step(), MissionStep::Resolved);
    }
}

// MIS-0034: a mission stopped for a reason only a human can clear is held (DEC-0025).

const REASON: &str = "the reviewer ended without moving the mission";
const NEXT: &str = "minifactory board MIS-0001";

fn hold() -> Declaration {
    Declaration::Hold {
        reason: REASON.to_owned(),
        next: NEXT.to_owned(),
    }
}

fn held_event() -> MissionEvent {
    MissionEvent::Held {
        mission: mission(),
        reason: REASON.to_owned(),
        next: NEXT.to_owned(),
    }
}

/// A board in each state a hold is accepted from, at each round it can have there.
fn holdable() -> Vec<(&'static str, Board)> {
    let fixing = run(with(after_milestones(), [not_valid(1, &["FIX-0001"])]));
    let fixed = run(with(after_milestones(), through_round(1, "FIX-0001")));
    let valid_after_fix = fixed.declare(&Declaration::Valid).unwrap().1;
    vec![
        ("ready", planned()),
        ("running round 0", run([started("MIL-0001")])),
        ("running round 1", fixing),
        ("review round 0", run(after_milestones())),
        ("review round 1", fixed),
        (
            "done round 0",
            run(after_milestones())
                .declare(&Declaration::Valid)
                .unwrap()
                .1,
        ),
        ("done round 1", valid_after_fix),
    ]
}

/// A board in each state a hold is refused from.
fn not_holdable() -> Vec<(MissionState, Board)> {
    let held = planned().declare(&hold()).unwrap().1;
    vec![
        (MissionState::Draft, draft()),
        (MissionState::Problem, in_problem()),
        (
            MissionState::Abandoned,
            in_problem()
                .declare(&resolve(Resolution::Abandoned))
                .unwrap()
                .1,
        ),
        (MissionState::Held, held),
    ]
}

#[test]
fn a_hold_is_accepted_from_ready_running_review_and_done_and_a_release_gives_them_back() {
    for (name, board) in holdable() {
        let before = board.mission().clone();
        let (group, held) = board.declare(&hold()).unwrap();
        assert_eq!(group.changes(), [Change::Mission(held_event())], "{name}");
        assert_eq!(state(&held), MissionState::Held, "{name}");
        assert_eq!(
            held.mission().held,
            Some(Hold {
                from: before.state,
                round: before.round,
                reason: REASON.to_owned(),
                next: NEXT.to_owned(),
            }),
            "{name}"
        );
        let (group, released) = held.declare(&Declaration::Release).unwrap();
        assert_eq!(
            group.changes(),
            [Change::Mission(MissionEvent::Released {
                mission: mission()
            })],
            "{name}"
        );
        assert_eq!(released.mission(), &before, "{name}");
        assert_eq!(released, board, "{name}");
    }
}

#[test]
fn the_fix_round_survives_a_hold_and_its_release() {
    let fixing = run(with(after_milestones(), [not_valid(1, &["FIX-0001"])]));
    let released = fixing
        .declare(&hold())
        .unwrap()
        .1
        .declare(&Declaration::Release)
        .unwrap()
        .1;
    assert_eq!(state(&released), MissionState::Running);
    assert_eq!(released.mission().round, 1);
    // The fixer goes on where it was, in the same round.
    let finished = released
        .declare(&item_started("FIX-0001"))
        .unwrap()
        .1
        .declare(&item_done("FIX-0001"))
        .unwrap()
        .1;
    assert_eq!(state(&finished), MissionState::Review);
    assert_eq!(finished.mission().round, 1);
}

#[test]
fn a_hold_is_refused_from_draft_problem_abandoned_and_held() {
    for (from, board) in not_holdable() {
        assert_eq!(
            refusal(&board, hold()),
            Refusal::MissionOutOfOrder {
                mission: mission(),
                got: MissionStep::Held,
                state: from,
            },
            "{from}"
        );
        // Nothing changes on refusal.
        assert_eq!(state(&board), from);
    }
}

#[test]
fn a_release_is_refused_when_the_mission_is_not_held() {
    let mut boards: Vec<(MissionState, Board)> = holdable()
        .into_iter()
        .map(|(_, board)| (state(&board), board))
        .collect();
    boards.extend(
        not_holdable()
            .into_iter()
            .filter(|(from, _)| *from != MissionState::Held),
    );
    for (from, board) in boards {
        assert_eq!(
            refusal(&board, Declaration::Release),
            Refusal::MissionOutOfOrder {
                mission: mission(),
                got: MissionStep::Released,
                state: from,
            },
            "{from}"
        );
    }
}

/// Every event a mission has but the release, on the snapshot itself.
fn events_but_release() -> Vec<MissionEvent> {
    let id = mission();
    vec![
        MissionEvent::Validated { mission: id },
        MissionEvent::Started { mission: id },
        MissionEvent::ReviewRequested { mission: id },
        MissionEvent::Verdict {
            mission: id,
            verdict: Verdict::Valid,
            fixes: Vec::new(),
            findings: Vec::new(),
        },
        MissionEvent::Verdict {
            mission: id,
            verdict: Verdict::NotValid,
            fixes: Vec::new(),
            findings: Vec::new(),
        },
        MissionEvent::Resolved {
            mission: id,
            resolution: Resolution::Done,
        },
        MissionEvent::Resolved {
            mission: id,
            resolution: Resolution::Abandoned,
        },
        held_event(),
    ]
}

#[test]
fn every_other_event_is_refused_while_held() {
    for (name, board) in holdable() {
        let held = board.declare(&hold()).unwrap().1;
        for event in events_but_release() {
            assert_eq!(
                held.mission().apply(&event).unwrap_err(),
                Refusal::MissionOutOfOrder {
                    mission: mission(),
                    got: event.step(),
                    state: MissionState::Held,
                },
                "{name}: {event:?}"
            );
        }
    }
}

#[test]
fn every_declaration_but_the_release_is_refused_while_held() {
    let declarations = [
        Declaration::Validate,
        started("MIL-0001"),
        started("MIL-0002"),
        tests_written("MIL-0001", "aa"),
        implemented("MIL-0001", "bb"),
        done("MIL-0001", 10),
        item_started("FIX-0001"),
        item_done("FIX-0001"),
        Declaration::Valid,
        not_valid(1, &["FIX-0009"]),
        resolve(Resolution::Done),
        resolve(Resolution::Abandoned),
        hold(),
    ];
    for (name, board) in holdable() {
        let held = board.declare(&hold()).unwrap().1;
        for declaration in &declarations {
            assert!(
                held.declare(declaration).is_err(),
                "{name}: {declaration:?}"
            );
            assert!(held.decide(declaration).is_err(), "{name}: {declaration:?}");
        }
        // Nothing was written: the board is still the held one.
        assert_eq!(state(&held), MissionState::Held, "{name}");
    }
}

#[test]
fn a_hold_group_applies_as_read_back_from_the_refs() {
    for (name, board) in holdable() {
        let group = Group::new(vec![Change::Mission(held_event())]);
        let held = board.apply(&group).unwrap();
        assert_eq!(state(&held), MissionState::Held, "{name}");
        let release = Group::new(vec![Change::Mission(MissionEvent::Released {
            mission: mission(),
        })]);
        assert_eq!(held.apply(&release).unwrap(), board, "{name}");
    }
}

#[test]
fn a_held_mission_has_a_name_and_two_steps_and_round_trips() {
    assert_eq!(MissionState::Held.to_string(), "held");
    assert!(MissionState::ALL.contains(&MissionState::Held));
    assert_eq!(parse_state(EntityKind::Mission, "held"), Ok("held"));
    assert_eq!(MissionStep::Held.to_string(), "hold");
    assert_eq!(MissionStep::Released.to_string(), "release");
    for event in [held_event(), MissionEvent::Released { mission: mission() }] {
        let text = serde_json::to_string(&event).unwrap();
        assert_eq!(serde_json::from_str::<MissionEvent>(&text).unwrap(), event);
    }
    let held = run(with(after_milestones(), [not_valid(1, &["FIX-0001"])]))
        .declare(&hold())
        .unwrap()
        .1;
    let text = serde_json::to_string(held.mission()).unwrap();
    assert!(text.contains("\"held\""), "{text}");
    let read: MissionSnapshot = serde_json::from_str(&text).unwrap();
    assert_eq!(&read, held.mission());
    assert_eq!(read.validate(), Ok(()));
}

#[test]
fn a_snapshot_written_before_holds_existed_reads_back_with_no_hold() {
    let board = run(after_milestones());
    let text = serde_json::to_string(board.mission()).unwrap();
    // A snapshot with no hold does not write the field, as one written before did not.
    assert!(!text.contains("held"), "{text}");
    let old = r#"{"mission":{"id":"MIS-0001","title":"Model","decided":[],"drives":[],"milestones":["MIL-0001","MIL-0002","MIL-0003"],"body":""},"state":"review","round":0}"#;
    let read: MissionSnapshot = serde_json::from_str(old).unwrap();
    assert_eq!(read.state, MissionState::Review);
    assert_eq!(read.round, 0);
    assert_eq!(read.held, None);
    assert_eq!(read.validate(), Ok(()));
    // And it can still be held, then released.
    let held = read.apply(&held_event()).unwrap();
    assert_eq!(
        held.apply(&MissionEvent::Released { mission: mission() })
            .unwrap(),
        read
    );
}

#[test]
fn a_held_board_is_read_back_from_its_snapshots_whatever_it_was_held_in() {
    for (name, board) in holdable() {
        let held = board.declare(&hold()).unwrap().1;
        let rebuilt = rebuild(
            held.mission().clone(),
            held.milestones().to_vec(),
            held.fixes().to_vec(),
        );
        assert_eq!(rebuilt, Ok(held), "{name}");
    }
}

#[test]
fn hold_is_named_at_the_crate_root() {
    let hold: crate::Hold = crate::Hold {
        from: MissionState::Review,
        round: 0,
        reason: "why".to_owned(),
        next: "minifactory board".to_owned(),
    };
    assert_eq!(hold, super::Hold { ..hold.clone() });
}

// MIS-0044: a mission title is one line (NB-0068), and a hold goes with the held state
// (NB-0126).

#[test]
fn a_mission_title_with_a_control_character_fails_validate() {
    for control in ["\t", "\n", "\r", "\u{85}"] {
        let snapshot = MissionSnapshot::new(Mission::new(mission(), format!("Two{control}lines")));
        assert_eq!(
            snapshot.validate(),
            Err(SnapshotIssue::ControlCharacter {
                entity: EntityId::Mission(mission()),
                field: "title"
            }),
            "{control:?}"
        );
        let text = snapshot.validate().unwrap_err().to_string();
        assert!(!text.contains("Two"), "{text}");
        assert_eq!(text.lines().count(), 1);
    }
    assert_eq!(
        MissionSnapshot::new(Mission::new(mission(), "Two lines")).validate(),
        Ok(())
    );
}

fn a_hold(from: MissionState) -> crate::Hold {
    crate::Hold {
        from,
        round: 0,
        reason: "why".to_owned(),
        next: "minifactory board".to_owned(),
    }
}

#[test]
fn a_hold_that_does_not_match_the_state_fails_validate() {
    let mismatch = Err(SnapshotIssue::HoldMismatch { mission: mission() });
    let base = || MissionSnapshot::new(Mission::new(mission(), "Held"));
    let mut held_without_hold = base();
    held_without_hold.state = MissionState::Held;
    assert_eq!(held_without_hold.validate(), mismatch);
    let mut hold_while_running = base();
    hold_while_running.state = MissionState::Running;
    hold_while_running.held = Some(a_hold(MissionState::Running));
    assert_eq!(hold_while_running.validate(), mismatch);
    let mut held_from_held = base();
    held_from_held.state = MissionState::Held;
    held_from_held.held = Some(a_hold(MissionState::Held));
    assert_eq!(held_from_held.validate(), mismatch);
    let text = SnapshotIssue::HoldMismatch { mission: mission() }.to_string();
    assert!(text.contains("MIS-0001"), "{text}");
    assert_eq!(text.lines().count(), 1);
}

#[test]
fn a_mission_held_by_its_event_from_running_passes_validate() {
    let mut running = MissionSnapshot::new(Mission::new(mission(), "Held"));
    running.state = MissionState::Running;
    let held = running
        .apply(&MissionEvent::Held {
            mission: mission(),
            reason: "why".to_owned(),
            next: "minifactory board".to_owned(),
        })
        .unwrap();
    assert_eq!(held.state, MissionState::Held);
    assert_eq!(held.validate(), Ok(()));
    let released = held
        .apply(&MissionEvent::Released { mission: mission() })
        .unwrap();
    assert_eq!(released.validate(), Ok(()));
}

// DEC-0031 and DEC-0032: the verdict records its fix items or its findings.

fn verdict_not_valid(fixes: &[&str], findings: Vec<Finding>) -> Change {
    Change::Mission(MissionEvent::Verdict {
        mission: mission(),
        verdict: Verdict::NotValid,
        fixes: fixes.iter().map(|id| fix(id)).collect(),
        findings,
    })
}

#[test]
fn a_round_opening_group_lists_its_items_in_finding_order() {
    let board = run(after_milestones());
    let (group, after) = board
        .declare(&not_valid(1, &["FIX-0002", "FIX-0001"]))
        .unwrap();
    assert_eq!(
        &group.changes()[..1],
        [verdict_not_valid(&["FIX-0002", "FIX-0001"], Vec::new())]
    );
    assert_eq!(
        after.mission().round_fixes,
        [fix("FIX-0002"), fix("FIX-0001")]
    );
    // Every other event keeps the list, through review and the hold.
    let done = run(with(
        after_milestones(),
        [
            not_valid(1, &["FIX-0001"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
            Declaration::Valid,
        ],
    ));
    assert_eq!(done.mission().round_fixes, [fix("FIX-0001")]);
}

#[test]
fn the_verdict_after_the_last_round_keeps_the_findings_and_opens_nothing() {
    let board = run(three_rounds());
    let kept = vec![
        Finding {
            title: "first".to_owned(),
            body: "first\n\nmore".to_owned(),
        },
        Finding {
            title: "second".to_owned(),
            body: "second".to_owned(),
        },
    ];
    let declaration = Declaration::NotValid {
        findings: kept.clone(),
        fixes: Vec::new(),
    };
    assert_eq!(
        group(&board, declaration.clone()),
        [verdict_not_valid(&[], kept)]
    );
    let after = board.declare(&declaration).unwrap().1;
    assert_eq!(state(&after), MissionState::Problem);
    // The round's list is the third round's, untouched.
    assert_eq!(after.mission().round_fixes, [fix("FIX-0003")]);
    // Rounds 1 to 3 carry no findings.
    for change in group(&run(after_milestones()), not_valid(1, &["FIX-0001"])) {
        if let Change::Mission(MissionEvent::Verdict { findings, .. }) = change {
            assert!(findings.is_empty());
        }
    }
}

#[test]
fn the_declaration_needs_as_many_items_as_findings_when_a_round_opens() {
    let board = run(after_milestones());
    let two = vec![finding("a"), finding("b")];
    assert_eq!(
        refusal(
            &board,
            Declaration::NotValid {
                findings: two.clone(),
                fixes: vec![fix("FIX-0001")],
            }
        ),
        Refusal::FixesForFindings {
            findings: 2,
            fixes: 1
        }
    );
    let last = run(three_rounds());
    assert_eq!(
        refusal(
            &last,
            Declaration::NotValid {
                findings: two,
                fixes: vec![fix("FIX-0004")],
            }
        ),
        Refusal::FixesForFindings {
            findings: 2,
            fixes: 1
        }
    );
}

#[test]
fn a_group_whose_verdict_and_new_items_differ_is_refused_and_changes_nothing() {
    let in_review = run(after_milestones());
    let before = in_review.clone();
    let valid = |fixes: &[&str]| {
        Change::Mission(MissionEvent::Verdict {
            mission: mission(),
            verdict: Verdict::Valid,
            fixes: fixes.iter().map(|id| fix(id)).collect(),
            findings: Vec::new(),
        })
    };
    let cases = [
        // Listed, not created.
        (
            vec![
                verdict_not_valid(&["FIX-0001", "FIX-0002"], Vec::new()),
                Change::NewFix(fix_item("FIX-0001", 1)),
            ],
            Refusal::FixNotCreated {
                item: fix("FIX-0002"),
            },
        ),
        // Created, not listed.
        (
            vec![
                verdict_not_valid(&["FIX-0001"], Vec::new()),
                Change::NewFix(fix_item("FIX-0001", 1)),
                Change::NewFix(fix_item("FIX-0002", 1)),
            ],
            Refusal::FixNotListed {
                item: fix("FIX-0002"),
            },
        ),
        // Listed twice.
        (
            vec![
                verdict_not_valid(&["FIX-0001", "FIX-0001"], Vec::new()),
                Change::NewFix(fix_item("FIX-0001", 1)),
            ],
            Refusal::FixListedTwice {
                item: fix("FIX-0001"),
            },
        ),
        // A valid verdict lists nothing.
        (
            vec![valid(&["FIX-0001"])],
            Refusal::FixNotCreated {
                item: fix("FIX-0001"),
            },
        ),
        // Findings only where the mission goes to problem.
        (
            vec![Change::Mission(MissionEvent::Verdict {
                mission: mission(),
                verdict: Verdict::Valid,
                fixes: Vec::new(),
                findings: vec![finding("a")],
            })],
            Refusal::FindingsOutsideProblem,
        ),
        (
            vec![
                verdict_not_valid(&["FIX-0001"], vec![finding("a")]),
                Change::NewFix(fix_item("FIX-0001", 1)),
            ],
            Refusal::FindingsOutsideProblem,
        ),
    ];
    for (changes, expected) in cases {
        assert_eq!(apply_raw(&in_review, changes).unwrap_err(), expected);
        assert_eq!(in_review, before);
    }
}

#[test]
fn a_verdict_stored_before_reads_back_with_empty_lists_and_writes_the_same_text() {
    let text = r#"{"verdict":{"mission":"MIS-0001","verdict":"not_valid"}}"#;
    let event: MissionEvent = serde_json::from_str(text).unwrap();
    assert_eq!(
        event,
        MissionEvent::Verdict {
            mission: mission(),
            verdict: Verdict::NotValid,
            fixes: Vec::new(),
            findings: Vec::new(),
        }
    );
    assert_eq!(serde_json::to_string(&event).unwrap(), text);
    // A snapshot written before `round_fixes` does the same.
    let snapshot = planned().mission().clone();
    let text = serde_json::to_string(&snapshot).unwrap();
    assert!(!text.contains("round_fixes"), "{text}");
    let read: MissionSnapshot = serde_json::from_str(&text).unwrap();
    assert!(read.round_fixes.is_empty());
    assert_eq!(serde_json::to_string(&read).unwrap(), text);
}

/// A round of two items, FIX-0002 missing from what was read.
fn round_of_two_without_the_second() -> (MissionSnapshot, Vec<MilestoneSnapshot>, Vec<FixSnapshot>)
{
    let board = run(with(
        after_milestones(),
        [not_valid(1, &["FIX-0001", "FIX-0002"])],
    ));
    (
        board.mission().clone(),
        board.milestones().to_vec(),
        board.fixes().iter().take(1).cloned().collect(),
    )
}

fn missing(board: Result<Board, BoardError>, round: u8) {
    assert_eq!(
        board.unwrap_err(),
        BoardError::Flow(FlowIssue::MissingFix {
            mission: mission(),
            round,
            item: fix("FIX-0002")
        })
    );
}

#[test]
fn a_listed_item_that_is_gone_is_named_whatever_the_state_of_the_round() {
    let whole = run(with(
        after_milestones(),
        [not_valid(1, &["FIX-0001", "FIX-0002"])],
    ));
    // Running with FIX-0001 pending.
    let (mission_snapshot, milestones, fixes) = round_of_two_without_the_second();
    missing(rebuild(mission_snapshot, milestones, fixes), 1);
    // Running with FIX-0001 done.
    let one_done = run(with(
        after_milestones(),
        [
            not_valid(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
        ],
    ));
    missing(
        rebuild(
            one_done.mission().clone(),
            one_done.milestones().to_vec(),
            one_done.fixes().iter().take(1).cloned().collect(),
        ),
        1,
    );
    // In review, and held from review.
    let reviewed = run(with(
        after_milestones(),
        [
            not_valid(1, &["FIX-0001", "FIX-0002"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
            item_started("FIX-0002"),
            item_done("FIX-0002"),
        ],
    ));
    assert_eq!(state(&reviewed), MissionState::Review);
    let held = reviewed
        .declare(&Declaration::Hold {
            reason: "r".to_owned(),
            next: "n".to_owned(),
        })
        .unwrap()
        .1;
    for board in [reviewed.clone(), held] {
        missing(
            rebuild(
                board.mission().clone(),
                board.milestones().to_vec(),
                board.fixes().iter().take(1).cloned().collect(),
            ),
            1,
        );
    }
    // And the other states a round can be read in.
    let done = reviewed.declare(&Declaration::Valid).unwrap().1;
    missing(
        rebuild(
            done.mission().clone(),
            done.milestones().to_vec(),
            done.fixes().iter().take(1).cloned().collect(),
        ),
        1,
    );
    // The whole round reads.
    assert!(
        rebuild(
            whole.mission().clone(),
            whole.milestones().to_vec(),
            whole.fixes().to_vec()
        )
        .is_ok()
    );
}

#[test]
fn a_listed_item_of_another_round_is_missing_and_one_beyond_the_round_is_refused() {
    let second = run(with(
        with(after_milestones(), through_round(1, "FIX-0001")),
        [not_valid(2, &["FIX-0002"])],
    ));
    let mut fixes = second.fixes().to_vec();
    fixes[1].item.round = 1;
    missing(
        rebuild(
            second.mission().clone(),
            second.milestones().to_vec(),
            fixes,
        ),
        2,
    );
    // FIX-0002 read with round 2 on a round-1 board: refused by the snapshot check.
    let first = run(with(
        after_milestones(),
        [not_valid(1, &["FIX-0001", "FIX-0002"])],
    ));
    let mut fixes = first.fixes().to_vec();
    fixes[1].item.round = 2;
    assert!(matches!(
        rebuild(first.mission().clone(), first.milestones().to_vec(), fixes),
        Err(BoardError::Snapshot(
            SnapshotIssue::FixRoundNotOpened { .. }
        ))
    ));
}

#[test]
fn an_unreadable_listed_item_is_not_missing_and_an_empty_list_checks_nothing() {
    let (mission_snapshot, milestones, fixes) = round_of_two_without_the_second();
    let read = Board::from_read(
        mission_snapshot.clone(),
        milestones.clone(),
        fixes.clone(),
        &[fix("FIX-0002")],
    )
    .unwrap();
    assert_eq!(read.fixes().len(), 1);
    // A round opened before verdicts listed their items.
    let mut old = mission_snapshot;
    old.round_fixes.clear();
    assert!(rebuild(old, milestones, fixes).is_ok());
}

// MIS-0061 milestone 4: a human abandons a mission that is not closed.

fn abandon() -> Declaration {
    Declaration::Abandon
}

/// A board in each state an abandonment is accepted from.
fn abandonable() -> Vec<(&'static str, Board)> {
    let held = planned().declare(&hold()).unwrap().1;
    vec![
        ("draft", draft()),
        ("ready", planned()),
        ("running round 0", run([started("MIL-0001")])),
        (
            "running round 1",
            run(with(after_milestones(), [not_valid(1, &["FIX-0001"])])),
        ),
        ("review", run(after_milestones())),
        ("held", held),
        ("problem", in_problem()),
    ]
}

/// A board in each state an abandonment is refused from.
fn not_abandonable() -> Vec<(&'static str, Board)> {
    let abandoned = planned().declare(&abandon()).unwrap().1;
    vec![
        (
            "done",
            run(after_milestones())
                .declare(&Declaration::Valid)
                .unwrap()
                .1,
        ),
        ("abandoned", abandoned),
    ]
}

#[test]
fn an_abandonment_is_accepted_from_draft_ready_running_review_held_and_problem() {
    for (name, board) in abandonable() {
        let round = board.mission().round;
        let (group, abandoned) = board.declare(&abandon()).unwrap();
        assert_eq!(state(&abandoned), MissionState::Abandoned, "{name}");
        assert_eq!(abandoned.mission().round, round, "{name}");
        assert_eq!(abandoned.mission().held, None, "{name}");
        // The group applies as read back from the refs, and the board reads back from its
        // snapshots, whatever its milestones had reached.
        assert_eq!(board.apply(&group).unwrap(), abandoned, "{name}");
        let rebuilt = rebuild(
            abandoned.mission().clone(),
            abandoned.milestones().to_vec(),
            abandoned.fixes().to_vec(),
        );
        assert_eq!(rebuilt, Ok(abandoned), "{name}");
    }
}

#[test]
fn an_abandonment_is_refused_from_done_and_abandoned_and_changes_nothing() {
    for (name, board) in not_abandonable() {
        let before = board.clone();
        assert!(board.declare(&abandon()).is_err(), "{name}");
        assert!(board.decide(&abandon()).is_err(), "{name}");
        assert_eq!(board, before, "{name}");
        let event = MissionEvent::Abandoned { mission: mission() };
        assert_eq!(
            board.mission().apply(&event),
            Err(Refusal::MissionOutOfOrder {
                mission: mission(),
                got: MissionStep::Abandoned,
                state: board.mission().state,
            }),
            "{name}"
        );
    }
}

#[test]
fn an_abandoned_mission_takes_no_other_step() {
    let abandoned = planned().declare(&abandon()).unwrap().1;
    for declaration in [
        Declaration::Validate,
        Declaration::Valid,
        hold(),
        Declaration::Release,
        resolve(Resolution::Done),
        resolve(Resolution::Abandoned),
    ] {
        assert!(abandoned.declare(&declaration).is_err(), "{declaration:?}");
    }
}

#[test]
fn a_resolution_keeps_its_rules_beside_the_abandonment() {
    // Still only from problem.
    for (name, board) in abandonable() {
        if name == "problem" {
            continue;
        }
        for resolution in [Resolution::Done, Resolution::Abandoned] {
            assert!(
                board.declare(&resolve(resolution)).is_err(),
                "{name}: {resolution}"
            );
        }
    }
    let abandoned = in_problem()
        .declare(&resolve(Resolution::Abandoned))
        .unwrap()
        .1;
    assert_eq!(state(&abandoned), MissionState::Abandoned);
}

#[test]
fn the_abandonment_has_a_name_and_round_trips() {
    assert_eq!(MissionStep::Abandoned.to_string(), "abandonment");
    let event = MissionEvent::Abandoned { mission: mission() };
    let text = serde_json::to_string(&event).unwrap();
    assert_eq!(serde_json::from_str::<MissionEvent>(&text).unwrap(), event);
}

// MIS-0064: a conflict at the merge of a done mission opens a merge round (DEC-0042).

fn conflict(id: &str) -> Declaration {
    Declaration::Conflict {
        base: "abc1234".to_owned(),
        paths: vec!["src/lib.rs".to_owned(), "src/main.rs".to_owned()],
        fix: fix(id),
        title: "Merge main into minifactory/MIS-0001".to_owned(),
        body: "body\n".to_owned(),
    }
}

/// A conflict, the merge round worked, and the reviewer's verdict on it.
fn merge_round(id: &str, verdict: Declaration) -> Vec<Declaration> {
    vec![conflict(id), item_started(id), item_done(id), verdict]
}

fn done_board() -> Board {
    run(with(after_milestones(), [Declaration::Valid]))
}

#[test]
fn a_conflict_moves_a_done_mission_to_running_and_opens_a_merge_round() {
    let done = done_board();
    assert_eq!(state(&done), MissionState::Done);
    let (group, board) = done.declare(&conflict("FIX-0001")).unwrap();
    assert_eq!(
        group.changes(),
        [
            Change::Mission(MissionEvent::Conflicted {
                mission: mission(),
                base: "abc1234".to_owned(),
                paths: vec!["src/lib.rs".to_owned(), "src/main.rs".to_owned()],
                fix: fix("FIX-0001"),
            }),
            Change::NewFix(
                FixItem::merge(
                    fix("FIX-0001"),
                    mission(),
                    1,
                    "Merge main into minifactory/MIS-0001"
                )
                .with_body("body\n")
            ),
        ]
    );
    assert_eq!(state(&board), MissionState::Running);
    assert_eq!(board.mission().merge_rounds, 1);
    assert_eq!(board.mission().merge_fix, Some(fix("FIX-0001")));
    // Apart from the fix rounds.
    assert_eq!(board.mission().round, 0);
    assert_eq!(done.apply(&group).unwrap(), board);
    assert_eq!(board.fix(fix("FIX-0001")).unwrap().item.merge_round, 1);
    // Read back from its snapshots, the board is one whole groups make.
    Board::from_snapshots(
        board.mission().clone(),
        board.milestones().to_vec(),
        board.fixes().to_vec(),
    )
    .unwrap();
}

#[test]
fn a_conflict_is_refused_on_a_mission_in_any_other_state() {
    let boards: Vec<(&str, Board)> = vec![
        ("draft", draft()),
        ("ready", planned()),
        ("running", run([started("MIL-0001")])),
        ("review", run(after_milestones())),
        (
            "fixing",
            run(with(after_milestones(), [not_valid(1, &["FIX-0001"])])),
        ),
        ("problem", in_problem()),
        (
            "abandoned",
            run(with(after_milestones(), [Declaration::Abandon])),
        ),
        ("held", run(with(after_milestones(), [hold()]))),
        (
            "merging",
            run(with(done_board_declarations(), [conflict("FIX-0001")])),
        ),
    ];
    for (name, board) in &boards {
        let err = board.decide(&conflict("FIX-0009")).unwrap_err();
        assert!(
            matches!(
                err,
                Refusal::MissionOutOfOrder {
                    got: MissionStep::Conflicted,
                    ..
                }
            ),
            "{name}: {err}"
        );
    }
}

fn done_board_declarations() -> Vec<Declaration> {
    with(after_milestones(), [Declaration::Valid])
}

#[test]
fn a_merge_round_goes_to_review_when_its_item_is_done_and_a_valid_verdict_makes_it_done() {
    let board = run(with(done_board_declarations(), [conflict("FIX-0001")]));
    let board = board.declare(&item_started("FIX-0001")).unwrap().1;
    let (group, board) = board.declare(&item_done("FIX-0001")).unwrap();
    assert_eq!(group.changes().last(), Some(&review_requested()));
    assert_eq!(state(&board), MissionState::Review);
    // The round is closed: the item is no longer the open one.
    assert_eq!(board.mission().merge_fix, None);
    assert_eq!(board.mission().merge_rounds, 1);
    let board = board.declare(&Declaration::Valid).unwrap().1;
    assert_eq!(state(&board), MissionState::Done);
    assert_eq!(board.mission().round, 0);
    assert_eq!(board.mission().merge_rounds, 1);
}

#[test]
fn nothing_leads_from_a_conflict_to_done_without_a_verdict() {
    let merging = run(with(done_board_declarations(), [conflict("FIX-0001")]));
    for declaration in [
        Declaration::Valid,
        resolve(Resolution::Done),
        Declaration::Release,
    ] {
        assert!(merging.decide(&declaration).is_err(), "{declaration:?}");
    }
    // Item done, review requested: still not done.
    let reviewing = run(with(
        done_board_declarations(),
        [
            conflict("FIX-0001"),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
        ],
    ));
    assert_eq!(state(&reviewing), MissionState::Review);
    for declaration in [resolve(Resolution::Done), conflict("FIX-0002")] {
        assert!(reviewing.decide(&declaration).is_err(), "{declaration:?}");
    }
}

#[test]
fn a_not_valid_verdict_on_a_merge_round_opens_an_ordinary_fix_round() {
    let board = run(with(
        done_board_declarations(),
        merge_round("FIX-0001", not_valid(1, &["FIX-0002"])),
    ));
    assert_eq!(state(&board), MissionState::Running);
    assert_eq!(board.mission().round, 1);
    assert_eq!(board.mission().merge_rounds, 1);
    assert_eq!(board.mission().merge_fix, None);
    assert_eq!(board.mission().round_fixes, [fix("FIX-0002")]);
    assert_eq!(board.fix(fix("FIX-0002")).unwrap().item.round, 1);
    assert_eq!(board.fix(fix("FIX-0002")).unwrap().item.merge_round, 0);
    // The fix round closes as always, and the mission is done again.
    let board = run(with(
        done_board_declarations(),
        merge_round("FIX-0001", not_valid(1, &["FIX-0002"]))
            .into_iter()
            .chain([
                item_started("FIX-0002"),
                item_done("FIX-0002"),
                Declaration::Valid,
            ]),
    ));
    assert_eq!(state(&board), MissionState::Done);
}

#[test]
fn a_not_valid_verdict_on_a_merge_round_after_the_last_fix_round_sends_it_to_problem() {
    let mut declarations = three_rounds();
    declarations.push(Declaration::Valid);
    let done = run(declarations.clone());
    assert_eq!(state(&done), MissionState::Done);
    declarations.extend(merge_round("FIX-0009", not_valid(4, &["FIX-0010"])));
    let board = run(declarations);
    assert_eq!(state(&board), MissionState::Problem);
    assert_eq!(board.mission().round, MAX_FIX_ROUNDS);
    assert_eq!(board.mission().merge_rounds, 1);
}

#[test]
fn two_merge_rounds_then_a_fix_round_in_one_history_are_counted_apart() {
    let mut declarations = done_board_declarations();
    declarations.extend(merge_round("FIX-0001", Declaration::Valid));
    declarations.extend(merge_round("FIX-0002", not_valid(1, &["FIX-0003"])));
    let board = run(declarations.clone());
    assert_eq!(board.mission().round, 1);
    assert_eq!(board.mission().merge_rounds, 2);
    declarations.extend([
        item_started("FIX-0003"),
        item_done("FIX-0003"),
        Declaration::Valid,
    ]);
    let board = run(declarations);
    assert_eq!(state(&board), MissionState::Done);
    assert_eq!(board.mission().round, 1);
    assert_eq!(board.mission().merge_rounds, 2);
    assert_eq!(board.fix(fix("FIX-0001")).unwrap().item.merge_round, 1);
    assert_eq!(board.fix(fix("FIX-0002")).unwrap().item.merge_round, 2);
    // A third conflict is refused: a human resolves it.
    assert_eq!(
        board.decide(&conflict("FIX-0004")).unwrap_err(),
        Refusal::MergeRoundsExhausted {
            mission: mission(),
            max: MAX_MERGE_ROUNDS,
        }
    );
    Board::from_snapshots(
        board.mission().clone(),
        board.milestones().to_vec(),
        board.fixes().to_vec(),
    )
    .unwrap();
}

#[test]
fn a_merge_round_refuses_milestones_and_a_finding() {
    let board = run(with(done_board_declarations(), [conflict("FIX-0001")]));
    assert_eq!(
        refusal(&board, started("MIL-0001")),
        Refusal::MilestonePhaseOver
    );
    // Only the item of the round is worked.
    assert!(matches!(
        refusal(&board, item_started("FIX-0009")),
        Refusal::UnknownItem { .. }
    ));
    let finding = Change::NewFix(fix_item("FIX-0009", 1));
    assert_eq!(
        apply_raw(&board, vec![finding]).unwrap_err(),
        Refusal::NoRoundOpen
    );
}

#[test]
fn the_item_of_a_merge_round_comes_with_its_conflict_and_only_there() {
    let done = done_board_declarations();
    let done = run(done);
    let event = |fix_id: &str| {
        Change::Mission(MissionEvent::Conflicted {
            mission: mission(),
            base: "abc".to_owned(),
            paths: Vec::new(),
            fix: fix(fix_id),
        })
    };
    let merge_item = |id: &str, merge_round: u8| {
        Change::NewFix(FixItem::merge(fix(id), mission(), merge_round, "merge"))
    };
    // The conflict without its item, and the item without its conflict.
    assert_eq!(
        apply_raw(&done, vec![event("FIX-0001")]).unwrap_err(),
        Refusal::FixNotCreated {
            item: fix("FIX-0001")
        }
    );
    assert!(apply_raw(&done, vec![merge_item("FIX-0001", 1)]).is_err());
    // An item that is not the one the conflict names, or not the round's number.
    assert!(apply_raw(&done, vec![event("FIX-0001"), merge_item("FIX-0002", 1)]).is_err());
    assert!(apply_raw(&done, vec![event("FIX-0001"), merge_item("FIX-0001", 2)]).is_err());
    // A second item in the same group is not listed by the conflict.
    assert!(
        apply_raw(
            &done,
            vec![
                event("FIX-0001"),
                merge_item("FIX-0001", 1),
                merge_item("FIX-0002", 1)
            ]
        )
        .is_err()
    );
    assert!(apply_raw(&done, vec![event("FIX-0001"), merge_item("FIX-0001", 1)]).is_ok());
}

#[test]
fn a_mission_held_in_a_merge_round_returns_to_it_on_release() {
    let merging = run(with(done_board_declarations(), [conflict("FIX-0001")]));
    let held = merging.declare(&hold()).unwrap().1;
    assert_eq!(state(&held), MissionState::Held);
    Board::from_snapshots(
        held.mission().clone(),
        held.milestones().to_vec(),
        held.fixes().to_vec(),
    )
    .unwrap();
    let released = held.declare(&Declaration::Release).unwrap().1;
    assert_eq!(state(&released), MissionState::Running);
    assert_eq!(released.mission().merge_fix, Some(fix("FIX-0001")));
    // The merge round is worked as before.
    let released = released.declare(&item_started("FIX-0001")).unwrap().1;
    assert_eq!(
        state(&released.declare(&item_done("FIX-0001")).unwrap().1),
        MissionState::Review
    );
}

#[test]
fn a_held_done_mission_keeps_its_merge_rounds_and_conflicts_again_after_release() {
    let board = run(with(
        done_board_declarations(),
        merge_round("FIX-0001", Declaration::Valid),
    ));
    let held = board.declare(&hold()).unwrap().1;
    assert_eq!(held.mission().merge_rounds, 1);
    let released = held.declare(&Declaration::Release).unwrap().1;
    assert_eq!(state(&released), MissionState::Done);
    assert_eq!(released.mission().merge_rounds, 1);
    assert!(released.decide(&conflict("FIX-0002")).is_ok());
}

#[test]
fn a_snapshot_stored_before_merge_rounds_reads_back_with_none() {
    let snapshot = planned().mission().clone();
    let text = serde_json::to_string(&snapshot).unwrap();
    assert!(!text.contains("merge_rounds"), "{text}");
    assert!(!text.contains("merge_fix"), "{text}");
    let read: MissionSnapshot = serde_json::from_str(&text).unwrap();
    assert_eq!(read.merge_rounds, 0);
    assert_eq!(read.merge_fix, None);
    assert_eq!(serde_json::to_string(&read).unwrap(), text);
    // With a merge round, the fields are written and read back.
    let merging = run(with(done_board_declarations(), [conflict("FIX-0001")]));
    let text = serde_json::to_string(merging.mission()).unwrap();
    let read: MissionSnapshot = serde_json::from_str(&text).unwrap();
    assert_eq!(&read, merging.mission());
    assert_eq!(read.merge_rounds, 1);
    // An item stored before merge rounds has none.
    let item = fix_item("FIX-0001", 1);
    let text = serde_json::to_string(&item).unwrap();
    assert!(!text.contains("merge_round"), "{text}");
    let read: FixItem = serde_json::from_str(&text).unwrap();
    assert_eq!(read.merge_round, 0);
}

#[test]
fn a_board_read_back_with_a_merge_round_out_of_line_is_refused() {
    let merging = run(with(done_board_declarations(), [conflict("FIX-0001")]));
    let parts = |board: &Board| {
        (
            board.mission().clone(),
            board.milestones().to_vec(),
            board.fixes().to_vec(),
        )
    };
    // The item of the open merge round is missing.
    let (mission_snapshot, milestones, _) = parts(&merging);
    assert!(matches!(
        Board::from_snapshots(mission_snapshot, milestones, Vec::new()),
        Err(BoardError::Flow(FlowIssue::MissingFix { .. }))
    ));
    // An item of a merge round the mission did not open.
    let (mut mission_snapshot, milestones, fixes) = parts(&merging);
    mission_snapshot.merge_rounds = 0;
    mission_snapshot.merge_fix = None;
    assert!(Board::from_snapshots(mission_snapshot, milestones, fixes).is_err());
    // A merge item open while the mission is done.
    let (mut mission_snapshot, milestones, fixes) = parts(&merging);
    mission_snapshot.state = MissionState::Done;
    assert!(matches!(
        Board::from_snapshots(mission_snapshot, milestones, fixes),
        Err(BoardError::Snapshot(SnapshotIssue::MergeMismatch { .. }))
    ));
    // A merge round past the last.
    let (mut mission_snapshot, milestones, fixes) = parts(&merging);
    mission_snapshot.merge_rounds = MAX_MERGE_ROUNDS + 1;
    assert!(matches!(
        Board::from_snapshots(mission_snapshot, milestones, fixes),
        Err(BoardError::Snapshot(
            SnapshotIssue::MergeRoundsOutOfRange { .. }
        ))
    ));
    // A merge item that is also in a fix round, or past the last merge round.
    for (round, merge_round) in [(1, 1), (0, MAX_MERGE_ROUNDS + 1)] {
        let (mission_snapshot, milestones, mut fixes) = parts(&merging);
        fixes[0].item.round = round;
        fixes[0].item.merge_round = merge_round;
        assert!(Board::from_snapshots(mission_snapshot, milestones, fixes).is_err());
    }
}

#[test]
fn an_unfinished_merge_item_after_the_review_is_not_a_board_whole_groups_make() {
    let reviewing = run(with(
        done_board_declarations(),
        [
            conflict("FIX-0001"),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
        ],
    ));
    let mut fixes = reviewing.fixes().to_vec();
    fixes[0].state = FixState::Pending;
    assert!(matches!(
        Board::from_snapshots(
            reviewing.mission().clone(),
            reviewing.milestones().to_vec(),
            fixes
        ),
        Err(BoardError::Flow(FlowIssue::Unfinished { .. }))
    ));
}

#[test]
fn a_note_has_the_states_open_and_archived() {
    assert_eq!(state_names(EntityKind::Note), ["open", "archived"]);
    for name in ["open", "archived"] {
        assert_eq!(parse_state(EntityKind::Note, name), Ok(name));
    }
    assert!(parse_state(EntityKind::Note, "fixed").is_err());
}

#[test]
fn a_trap_has_the_states_active_and_obsolete() {
    assert_eq!(state_names(EntityKind::Trap), ["active", "obsolete"]);
    for name in ["active", "obsolete"] {
        assert_eq!(parse_state(EntityKind::Trap, name), Ok(name));
    }
    assert!(parse_state(EntityKind::Trap, "open").is_err());
}

#[test]
fn a_ticket_has_the_states_of_its_one_status_line() {
    let names = [
        "triage",
        "backlog",
        "shaping",
        "planned",
        "in_progress",
        "done",
        "wont_do",
    ];
    assert_eq!(state_names(EntityKind::Ticket), names);
    for name in names {
        assert_eq!(parse_state(EntityKind::Ticket, name), Ok(name));
    }
    assert!(parse_state(EntityKind::Ticket, "open").is_err());
}

#[test]
fn a_delivery_and_an_initiative_have_the_states_of_dec_0063() {
    let delivery = ["draft", "planned", "active", "review", "done", "abandoned"];
    assert_eq!(state_names(EntityKind::Delivery), delivery);
    for name in delivery {
        assert_eq!(parse_state(EntityKind::Delivery, name), Ok(name));
    }
    assert!(parse_state(EntityKind::Delivery, "open").is_err());
    let initiative = [
        "draft", "planned", "active", "review", "achieved", "dropped",
    ];
    assert_eq!(state_names(EntityKind::Initiative), initiative);
    for name in initiative {
        assert_eq!(parse_state(EntityKind::Initiative, name), Ok(name));
    }
    // Every other kind keeps its names.
    assert_eq!(state_names(EntityKind::Decision).len(), 5);
    assert_eq!(state_names(EntityKind::Ticket).len(), 7);
}

fn snapshot_after(events: &[MissionEvent]) -> Result<MissionSnapshot, Refusal> {
    events.iter().try_fold(
        MissionSnapshot::new(Mission::new(mission(), "m")),
        |snapshot, event| snapshot.apply(event),
    )
}

fn event_path() -> Vec<MissionEvent> {
    let id = mission();
    vec![
        MissionEvent::Validated { mission: id },
        MissionEvent::Started { mission: id },
        MissionEvent::ReviewRequested { mission: id },
    ]
}

fn change_id() -> crate::change::ChangeId {
    crate::change::ChangeId::new("42").unwrap()
}

#[test]
fn an_opened_change_puts_the_mission_in_checks_and_passing_checks_in_review() {
    let id = mission();
    let mut events = event_path();
    events.push(MissionEvent::ChangeOpened {
        mission: id,
        change: change_id(),
    });
    assert_eq!(snapshot_after(&events).unwrap().state, MissionState::Checks);
    events.push(MissionEvent::ChecksPassed {
        mission: id,
        route: None,
    });
    assert_eq!(snapshot_after(&events).unwrap().state, MissionState::Review);
}

#[test]
fn a_recorded_run_keeps_the_mission_in_checks_and_is_refused_anywhere_else() {
    use crate::change::{CheckJob, CheckRun, Head, RunState};
    let id = mission();
    let run = CheckRun {
        run: 3,
        head: Head("abc".to_owned()),
        jobs: vec![CheckJob {
            name: "check".to_owned(),
            state: RunState::Failed,
        }],
    };
    assert_eq!(run.state(), RunState::Failed);
    let recorded = MissionEvent::ChecksRecorded {
        mission: id,
        run: run.clone(),
    };
    let mut events = event_path();
    assert!(
        snapshot_after(&[events.clone(), vec![recorded.clone()]].concat()).is_err(),
        "a mission in review has no run to record"
    );
    events.push(MissionEvent::ChangeOpened {
        mission: id,
        change: change_id(),
    });
    events.push(recorded);
    assert_eq!(snapshot_after(&events).unwrap().state, MissionState::Checks);
    let empty = CheckRun {
        jobs: Vec::new(),
        ..run
    };
    assert_eq!(
        empty.state(),
        RunState::Pending,
        "a run with no job has not passed"
    );
}

#[test]
fn a_valid_review_may_go_through_a_human_who_approves() {
    let id = mission();
    let mut events = event_path();
    events.push(MissionEvent::HumanRequested { mission: id });
    assert_eq!(snapshot_after(&events).unwrap().state, MissionState::Human);
    events.push(MissionEvent::HumanApproved { mission: id });
    assert_eq!(snapshot_after(&events).unwrap().state, MissionState::Done);
}

#[test]
fn checks_and_human_accept_neither_a_verdict_nor_each_others_events() {
    let id = mission();
    let verdict = MissionEvent::Verdict {
        mission: id,
        verdict: Verdict::Valid,
        fixes: Vec::new(),
        findings: Vec::new(),
    };
    let mut checks = event_path();
    checks.push(MissionEvent::ChangeOpened {
        mission: id,
        change: change_id(),
    });
    let mut human = event_path();
    human.push(MissionEvent::HumanRequested { mission: id });
    for (path, refused) in [
        (&checks, verdict.clone()),
        (&checks, MissionEvent::HumanApproved { mission: id }),
        (&human, verdict),
        (
            &human,
            MissionEvent::ChecksPassed {
                mission: id,
                route: None,
            },
        ),
    ] {
        let mut events = path.clone();
        events.push(refused);
        assert!(snapshot_after(&events).is_err());
    }
}

#[test]
fn only_a_human_approves_and_a_mission_in_checks_or_human_can_be_held_or_abandoned() {
    let id = mission();
    for tail in [
        MissionEvent::ChangeOpened {
            mission: id,
            change: change_id(),
        },
        MissionEvent::HumanRequested { mission: id },
    ] {
        for event in [
            MissionEvent::Held {
                mission: id,
                reason: "r".to_owned(),
                next: "n".to_owned(),
            },
            MissionEvent::Abandoned { mission: id },
        ] {
            let mut events = event_path();
            events.push(tail.clone());
            events.push(event);
            assert!(snapshot_after(&events).is_ok());
        }
    }
}

fn change_opened() -> Change {
    Change::Mission(MissionEvent::ChangeOpened {
        mission: mission(),
        change: change_id(),
    })
}

fn failure(name: &str) -> Finding {
    Finding {
        title: format!("Check failed: {name}"),
        body: "the end of the log".to_owned(),
    }
}

fn checks_failed(failures: &[&str], fixes: &[&str]) -> Declaration {
    Declaration::ChecksFailed {
        failures: failures.iter().map(|name| failure(name)).collect(),
        fixes: fixes.iter().map(|id| fix(id)).collect(),
    }
}

/// A mission whose change is open, with its checks running.
fn in_checks() -> Board {
    let board = run(after_milestones());
    apply_raw(&board, vec![change_opened()]).unwrap()
}

/// Finishes the open round's one item, which sends the mission back to its checks.
fn round_done(board: &Board, id: &str) -> Board {
    [item_started(id), item_done(id)]
        .into_iter()
        .fold(board.clone(), |board, step| board.declare(&step).unwrap().1)
}

#[test]
fn a_failed_run_opens_a_round_with_an_item_per_failure_and_the_new_head_goes_back_to_checks() {
    let board = in_checks();
    let (made, board) = board
        .declare(&checks_failed(
            &["build", "test"],
            &["FIX-0001", "FIX-0002"],
        ))
        .unwrap();
    assert_eq!(state(&board), MissionState::Running);
    assert_eq!(board.mission().round, 1);
    assert_eq!(
        board.mission().round_fixes,
        [fix("FIX-0001"), fix("FIX-0002")]
    );
    assert_eq!(
        board.fix(fix("FIX-0001")).unwrap().item.title,
        "Check failed: build"
    );
    assert_eq!(
        board.fix(fix("FIX-0002")).unwrap().item.body,
        "the end of the log"
    );
    assert!(matches!(
        made.changes(),
        [
            Change::Mission(MissionEvent::ChecksFailed { .. }),
            Change::NewFix(_),
            Change::NewFix(_)
        ]
    ));
    let board = round_done(&board, "FIX-0001");
    assert_eq!(state(&board), MissionState::Running, "one item is left");
    let board = round_done(&board, "FIX-0002");
    assert_eq!(
        state(&board),
        MissionState::Checks,
        "a round's head is checked before it is reviewed"
    );
}

#[test]
fn a_mission_with_no_change_goes_from_its_round_to_review() {
    let board = run(with(
        after_milestones(),
        [
            not_valid(1, &["FIX-0001"]),
            item_started("FIX-0001"),
            item_done("FIX-0001"),
        ],
    ));
    assert_eq!(state(&board), MissionState::Review);
}

#[test]
fn the_third_failure_opens_the_last_round_and_the_fourth_sends_the_mission_to_problem() {
    let mut board = in_checks();
    for (round, id) in [(1, "FIX-0001"), (2, "FIX-0002"), (3, "FIX-0003")] {
        board = board.declare(&checks_failed(&["test"], &[id])).unwrap().1;
        assert_eq!(board.mission().round, round);
        board = round_done(&board, id);
        assert_eq!(state(&board), MissionState::Checks);
    }
    let (made, board) = board.declare(&checks_failed(&["test"], &[])).unwrap();
    assert_eq!(state(&board), MissionState::Problem);
    assert_eq!(board.mission().round, MAX_FIX_ROUNDS);
    assert!(matches!(
        made.changes(),
        [Change::Mission(MissionEvent::ChecksFailed { fixes, findings, .. })]
            if fixes.is_empty() && findings.len() == 1
    ));
}

#[test]
fn a_failure_needs_a_fix_item_each_before_the_last_round_and_none_after() {
    let board = in_checks();
    assert_eq!(
        refusal(&board, checks_failed(&["build", "test"], &["FIX-0001"])),
        Refusal::FixesForFindings {
            findings: 2,
            fixes: 1
        }
    );
    assert_eq!(
        refusal(&board, checks_failed(&[], &[])),
        Refusal::EmptyRound,
        "a round with nothing to fix is no round"
    );
    let mut board = board;
    for id in ["FIX-0001", "FIX-0002", "FIX-0003"] {
        board = board.declare(&checks_failed(&["test"], &[id])).unwrap().1;
        board = round_done(&board, id);
    }
    assert_eq!(
        refusal(&board, checks_failed(&["test"], &["FIX-0004"])),
        Refusal::FixesForFindings {
            findings: 1,
            fixes: 1
        }
    );
}

#[test]
fn a_failure_is_only_for_a_mission_in_checks_and_keeps_findings_to_problem() {
    for board in [run(after_milestones()), planned()] {
        assert!(matches!(
            refusal(&board, checks_failed(&["test"], &["FIX-0001"])),
            Refusal::MissionOutOfOrder { .. }
        ));
    }
    let raw = Change::Mission(MissionEvent::ChecksFailed {
        mission: mission(),
        fixes: Vec::new(),
        findings: vec![failure("test")],
    });
    assert_eq!(
        apply_raw(&in_checks(), vec![raw]).unwrap_err(),
        Refusal::FindingsOutsideProblem,
        "findings are for the failure after the last round"
    );
}

#[test]
fn a_fixed_round_of_a_mission_with_a_change_is_checked_again_after_a_review_round_too() {
    let board = in_checks();
    let board = apply_raw(
        &board,
        vec![Change::Mission(MissionEvent::ChecksPassed {
            mission: mission(),
            route: None,
        })],
    )
    .unwrap();
    let board = board.declare(&not_valid(1, &["FIX-0001"])).unwrap().1;
    let board = round_done(&board, "FIX-0001");
    assert_eq!(state(&board), MissionState::Checks);
}

// MIS-0192 milestone 1: contradicting an assumption sends the mission back with a fix item.

fn contradict(id: &str) -> Declaration {
    Declaration::Contradict {
        question: QuestionId::new(4),
        fix: fix(id),
        title: "QST-0004 was contradicted".to_owned(),
        body: "body\n".to_owned(),
    }
}

#[test]
fn a_contradiction_sends_a_reviewed_or_done_mission_back_to_running_in_a_new_round() {
    for (name, board) in [("review", run(after_milestones())), ("done", done_board())] {
        let (group, after) = board.declare(&contradict("FIX-0001")).unwrap();
        assert_eq!(
            group.changes(),
            [
                Change::Mission(MissionEvent::Contradicted {
                    mission: mission(),
                    question: QuestionId::new(4),
                    fix: fix("FIX-0001"),
                }),
                Change::NewFix(
                    FixItem::new(fix("FIX-0001"), mission(), 1, "QST-0004 was contradicted")
                        .with_body("body\n")
                ),
            ],
            "{name}"
        );
        assert_eq!(state(&after), MissionState::Running, "{name}");
        assert_eq!(after.mission().round, 1, "{name}");
        assert_eq!(after.mission().round_fixes, vec![fix("FIX-0001")], "{name}");
        assert_eq!(board.apply(&group).unwrap(), after, "{name}");
        Board::from_snapshots(
            after.mission().clone(),
            after.milestones().to_vec(),
            after.fixes().to_vec(),
        )
        .unwrap();
        // The round is worked like any round of fix, then reviewed.
        let finished = after
            .declare(&item_started("FIX-0001"))
            .and_then(|(_, board)| board.declare(&item_done("FIX-0001")))
            .unwrap()
            .1;
        assert_eq!(state(&finished), MissionState::Review, "{name}");
    }
}

#[test]
fn a_contradiction_is_refused_on_a_mission_that_has_not_reached_review() {
    let boards: Vec<(&str, Board)> = vec![
        ("draft", draft()),
        ("ready", planned()),
        ("running", run([started("MIL-0001")])),
        (
            "fixing",
            run(with(after_milestones(), [not_valid(1, &["FIX-0001"])])),
        ),
        ("problem", in_problem()),
        (
            "abandoned",
            run(with(after_milestones(), [Declaration::Abandon])),
        ),
        ("held", run(with(after_milestones(), [hold()]))),
    ];
    for (name, board) in &boards {
        let err = board.decide(&contradict("FIX-0009")).unwrap_err();
        assert!(
            matches!(
                err,
                Refusal::MissionOutOfOrder {
                    got: MissionStep::Contradiction,
                    ..
                }
            ),
            "{name}: {err}"
        );
    }
}

#[test]
fn a_contradiction_after_the_last_round_of_fix_is_refused() {
    let board = run(with(three_rounds(), [Declaration::Valid]));
    assert_eq!(state(&board), MissionState::Done);
    assert_eq!(
        refusal(&board, contradict("FIX-0009")),
        Refusal::FixRoundsExhausted {
            max: MAX_FIX_ROUNDS
        }
    );
}

#[test]
fn a_contradiction_event_has_a_name_and_round_trips() {
    assert_eq!(MissionStep::Contradiction.to_string(), "contradiction");
    let event = MissionEvent::Contradicted {
        mission: mission(),
        question: QuestionId::new(4),
        fix: fix("FIX-0001"),
    };
    let text = serde_json::to_string(&event).unwrap();
    assert_eq!(serde_json::from_str::<MissionEvent>(&text).unwrap(), event);
}

// MIS-0158: the human gate after a valid review, and the merge that closes a done mission.

/// The mission of every test, but one that asks for a human, with its checks passed.
fn gated_in_review() -> Board {
    let mut gated = Mission::new(mission(), "Model");
    gated.human_gate = true;
    gated.milestones = vec![mil("MIL-0001"), mil("MIL-0002"), mil("MIL-0003")];
    let board = Board::new(
        gated,
        vec![
            definition("MIL-0001"),
            definition("MIL-0002"),
            definition("MIL-0003"),
        ],
    )
    .unwrap();
    let board = [Declaration::Validate]
        .into_iter()
        .chain(after_milestones())
        .fold(board, |board, step| board.declare(&step).unwrap().1);
    apply_raw(
        &board,
        vec![
            change_opened(),
            Change::Mission(MissionEvent::ChecksPassed {
                mission: mission(),
                route: None,
            }),
        ],
    )
    .unwrap()
}

fn merged() -> Change {
    Change::Mission(MissionEvent::Merged { mission: mission() })
}

#[test]
fn a_valid_review_of_a_mission_that_asks_for_a_human_waits_at_human() {
    let board = gated_in_review();
    assert_eq!(state(&board), MissionState::Review);
    let board = board.declare(&Declaration::Valid).unwrap().1;
    assert_eq!(state(&board), MissionState::Human);
    // The gate is passed by the human's approval, not by a second verdict.
    assert!(
        board
            .decide(&Declaration::Valid)
            .is_err_and(|refused| matches!(refused, Refusal::MissionOutOfOrder { .. }))
    );
    let board = apply_raw(
        &board,
        vec![Change::Mission(MissionEvent::HumanApproved {
            mission: mission(),
        })],
    )
    .unwrap();
    assert_eq!(state(&board), MissionState::Done);
}

#[test]
fn a_request_for_changes_at_the_human_gate_opens_the_next_round() {
    let board = gated_in_review().declare(&Declaration::Valid).unwrap().1;
    let board = board.declare(&not_valid(1, &["FIX-0001"])).unwrap().1;
    assert_eq!(state(&board), MissionState::Running);
    assert_eq!(board.mission().round, 1);
}

#[test]
fn a_mission_with_no_human_gate_goes_from_a_valid_review_to_done() {
    let board = apply_raw(&run(after_milestones()), vec![change_opened()]).unwrap();
    let board = apply_raw(
        &board,
        vec![Change::Mission(MissionEvent::ChecksPassed {
            mission: mission(),
            route: None,
        })],
    )
    .unwrap();
    let board = board.declare(&Declaration::Valid).unwrap().1;
    assert_eq!(state(&board), MissionState::Done);
}

#[test]
fn a_merge_is_only_of_a_done_mission_and_leaves_it_done() {
    let board = apply_raw(&run(after_milestones()), vec![change_opened()]).unwrap();
    assert!(matches!(
        apply_raw(&board, vec![merged()]).unwrap_err(),
        Refusal::MissionOutOfOrder { .. }
    ));
    let board = apply_raw(
        &board,
        vec![Change::Mission(MissionEvent::ChecksPassed {
            mission: mission(),
            route: None,
        })],
    )
    .unwrap();
    let board = board.declare(&Declaration::Valid).unwrap().1;
    let board = apply_raw(&board, vec![merged()]).unwrap();
    assert_eq!(state(&board), MissionState::Done);
}

fn reviewed_under(human_gate: bool, route: Option<ReviewRoute>) -> Board {
    let mut of = Mission::new(mission(), "Model");
    of.human_gate = human_gate;
    of.milestones = vec![mil("MIL-0001"), mil("MIL-0002"), mil("MIL-0003")];
    let board = Board::new(
        of,
        vec![
            definition("MIL-0001"),
            definition("MIL-0002"),
            definition("MIL-0003"),
        ],
    )
    .unwrap();
    let board = [Declaration::Validate]
        .into_iter()
        .chain(after_milestones())
        .fold(board, |board, step| board.declare(&step).unwrap().1);
    let board = apply_raw(
        &board,
        vec![
            change_opened(),
            Change::Mission(MissionEvent::ChecksPassed {
                mission: mission(),
                route,
            }),
        ],
    )
    .unwrap();
    board.declare(&Declaration::Valid).unwrap().1
}

#[test]
fn the_route_settled_with_the_checks_decides_where_a_valid_review_goes() {
    use crate::Gate;
    assert_eq!(
        state(&reviewed_under(false, Some(ReviewRoute::Merge))),
        MissionState::Done
    );
    assert_eq!(
        state(&reviewed_under(
            false,
            Some(ReviewRoute::Human(Gate::MergeOnValidReview))
        )),
        MissionState::Human
    );
    // A route that lets a mission through wins over its own request for a human.
    assert_eq!(
        state(&reviewed_under(true, Some(ReviewRoute::Merge))),
        MissionState::Done
    );
    // With no route the mission's own request decides, as before routes existed.
    assert_eq!(state(&reviewed_under(true, None)), MissionState::Human);
    assert_eq!(state(&reviewed_under(false, None)), MissionState::Done);
}

#[test]
fn a_round_that_asks_for_a_review_again_forgets_the_route_of_the_last_checks() {
    use crate::Gate;
    let mut snapshot = MissionSnapshot::new(Mission::new(mission(), "Model"));
    snapshot.state = MissionState::Running;
    snapshot.route = Some(ReviewRoute::Human(Gate::MergeOnValidReview));
    let after = snapshot
        .apply(&MissionEvent::ReviewRequested { mission: mission() })
        .unwrap();
    assert_eq!(after.state, MissionState::Review);
    assert_eq!(after.route, None);
}
