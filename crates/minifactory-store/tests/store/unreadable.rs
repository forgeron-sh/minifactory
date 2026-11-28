//! NB-0023: a fix item whose latest commit cannot be read drops out of its board, so a
//! write that advances the mission must refuse rather than let the board read as
//! complete.

use minifactory_model::{
    BoardError, Declaration, FixEvent, FixId, FixItem, FixSnapshot, FlowIssue, MissionState,
    Snapshot,
};
use minifactory_store::layout::{counter_ref, ref_of};
use minifactory_store::{Record, StoreError};

use crate::common::*;

/// MIS-0001 in round 1, with FIX-0001 and FIX-0002 pending.
fn round_of_two(repo: &Repo) -> minifactory_store::Store {
    let store = repo.store();
    mission_in(&store);
    let mut declarations = before_the_last_done();
    declarations.push(last_done());
    declare(&store, declarations);
    for n in [1, 2] {
        assert_eq!(store.allocate::<FixId>(HUMAN_ACTOR).unwrap(), fix(n));
    }
    declare(
        &store,
        vec![not_valid(vec![fix_item(1, 1), fix_item(2, 1)])],
    );
    store
}

/// Puts a commit that holds no snapshot on top of `reference`, as a botched hand edit
/// would: the ref keeps its name and its history, but its latest commit cannot be read.
fn break_latest(repo: &Repo, reference: &str) {
    let head = repo.ref_target(reference).unwrap();
    repo.write_commit(reference, Some(&head), "{}", "not a snapshot");
}

fn item_done(n: u32) -> Vec<Declaration> {
    vec![
        Declaration::Fix(FixEvent::Started { item: fix(n) }),
        Declaration::Fix(FixEvent::Done {
            item: fix(n),
            at: at(40),
        }),
    ]
}

#[test]
fn the_last_fix_done_is_refused_while_an_item_of_the_board_cannot_be_read() {
    let repo = Repo::new();
    let store = round_of_two(&repo);
    break_latest(&repo, &ref_of(fix(2)));
    // The board reads without FIX-0002, so FIX-0001 looks like the round's last item.
    let read = store.read_board(mis(1)).unwrap();
    assert_eq!(read.board().fixes().len(), 1);
    let read = store
        .write_group(
            &read,
            &read.board().decide(&item_done(1)[0]).unwrap(),
            HUMAN_ACTOR,
        )
        .unwrap();
    let before = repo.minifactory_refs();
    let group = read.board().decide(&item_done(1)[1]).unwrap();
    let err = store.write_group(&read, &group, HUMAN_ACTOR).unwrap_err();
    match &err {
        StoreError::UnreadableItem { reference, mission } => {
            assert_eq!(reference, &ref_of(fix(2)));
            assert_eq!(*mission, mis(1));
        }
        other => panic!("expected an unreadable item, got {other}"),
    }
    let line = err.to_string();
    assert!(
        line.contains("FIX-0002") && line.contains("MIS-0001"),
        "{line}"
    );
    assert_eq!(repo.minifactory_refs(), before, "nothing moved");
    assert_eq!(
        store.read_board(mis(1)).unwrap().board().mission().state,
        MissionState::Running
    );
    // The same refusal through a writer.
    let writer = store.writer().unwrap();
    assert!(matches!(
        writer.write_group(&read, &group, HUMAN_ACTOR),
        Err(StoreError::UnreadableItem { .. })
    ));
}

#[test]
fn a_valid_verdict_is_refused_while_an_item_of_the_board_cannot_be_read() {
    let repo = Repo::new();
    let store = round_of_two(&repo);
    let mut declarations = item_done(1);
    declarations.extend(item_done(2));
    let read = declare(&store, declarations);
    assert_eq!(read.board().mission().state, MissionState::Review);
    break_latest(&repo, &ref_of(fix(2)));
    let read = store.read_board(mis(1)).unwrap();
    let before = repo.minifactory_refs();
    let group = read.board().decide(&Declaration::Valid).unwrap();
    assert!(matches!(
        store.write_group(&read, &group, HUMAN_ACTOR),
        Err(StoreError::UnreadableItem { .. })
    ));
    assert_eq!(repo.minifactory_refs(), before);
    // So is a refusal, which would open the next round past the unread item.
    let group = read
        .board()
        .decide(&not_valid(vec![FixItem::new(fix(3), mis(1), 2, "next")]))
        .unwrap();
    store.allocate::<FixId>(HUMAN_ACTOR).unwrap();
    assert!(matches!(
        store.write_group(&read, &group, HUMAN_ACTOR),
        Err(StoreError::UnreadableItem { .. })
    ));
}

#[test]
fn an_unreadable_fix_ref_that_names_no_mission_blocks_too_but_another_missions_does_not() {
    let repo = Repo::new();
    let store = round_of_two(&repo);
    let mut declarations = item_done(1);
    declarations.extend(item_done(2));
    declare(&store, declarations);

    // An item of MIS-0002 whose latest commit cannot be read: its history names its
    // mission, so it is not one of MIS-0001's items.
    let other = FixItem::new(fix(7), mis(2), 1, "elsewhere");
    let snapshot = repo.write_history::<FixSnapshot>(&ref_of(fix(7)), &[Record::Created(other)]);
    assert_eq!(snapshot.validate(), Ok(()));
    break_latest(&repo, &ref_of(fix(7)));
    let read = store.read_board(mis(1)).unwrap();
    let group = read.board().decide(&Declaration::Valid).unwrap();
    let before = repo.minifactory_refs();

    // A fix ref at a commit that names no entity at all, such as a counter: it could be
    // any mission's item, so it blocks.
    let counter = repo
        .ref_target(&counter_ref(minifactory_model::EntityKind::Fix))
        .unwrap();
    repo.git(&["update-ref", &ref_of(fix(6)), &counter]);
    let err = store.write_group(&read, &group, HUMAN_ACTOR).unwrap_err();
    assert!(
        matches!(&err, StoreError::UnreadableItem { reference, .. } if *reference == ref_of(fix(6))),
        "{err}"
    );
    assert_eq!(repo.minifactory_refs().len(), before.len() + 1);

    repo.git(&["update-ref", "-d", &ref_of(fix(6))]);
    let read = store.write_group(&read, &group, HUMAN_ACTOR).unwrap();
    assert_eq!(read.board().mission().state, MissionState::Done);
}

#[test]
fn steps_that_do_not_advance_the_mission_are_not_blocked() {
    let repo = Repo::new();
    let store = round_of_two(&repo);
    break_latest(&repo, &ref_of(fix(2)));
    // Starting an item, or the item's own steps short of the round's close, are not
    // what NB-0023 is about: they never make the board read as complete.
    let read = store.read_board(mis(1)).unwrap();
    let group = read.board().decide(&item_done(1)[0]).unwrap();
    store.write_group(&read, &group, HUMAN_ACTOR).unwrap();
}

#[test]
fn a_listed_item_whose_ref_is_deleted_stops_the_board_naming_it() {
    let repo = Repo::new();
    let store = round_of_two(&repo);
    assert_eq!(store.read_board(mis(1)).unwrap().board().fixes().len(), 2);
    repo.git(&["update-ref", "-d", &ref_of(fix(2))]);
    let err = store.read_board(mis(1)).unwrap_err();
    assert!(
        matches!(
            &err,
            StoreError::Board(BoardError::Flow(FlowIssue::MissingFix { item, round: 1, .. }))
                if *item == fix(2)
        ),
        "{err}"
    );
    assert!(err.to_string().contains("FIX-0002"), "{err}");
}

#[test]
fn a_listed_item_whose_ref_cannot_be_read_still_lets_the_board_read() {
    let repo = Repo::new();
    let store = round_of_two(&repo);
    break_latest(&repo, &ref_of(fix(2)));
    let read = store.read_board(mis(1)).unwrap();
    assert_eq!(read.board().fixes().len(), 1);
}

/// A round whose verdict lists nothing, as one stored before DEC-0031 did: with one of
/// its two fix refs deleted, the board reads and holds the other item.
#[test]
fn a_round_opened_before_the_verdict_listed_its_items_reads_with_one_ref_deleted() {
    let repo = Repo::new();
    let mut history = mission_history();
    history.pop();
    history.push(Record::Event(minifactory_model::MissionEvent::Verdict {
        mission: mis(1),
        verdict: minifactory_model::Verdict::NotValid,
        fixes: Vec::new(),
        findings: Vec::new(),
    }));
    repo.write_history::<minifactory_model::MissionSnapshot>(&ref_of(mis(1)), &history);
    for n in [1, 2] {
        repo.write_history::<minifactory_model::MilestoneSnapshot>(
            &ref_of(mil(n)),
            &milestone_history(n),
        );
        repo.write_history::<FixSnapshot>(&ref_of(fix(n)), &[Record::Created(fix_item(n, 1))]);
    }
    let store = repo.store();
    assert_eq!(store.read_board(mis(1)).unwrap().board().fixes().len(), 2);
    repo.git(&["update-ref", "-d", &ref_of(fix(2))]);
    let read = store.read_board(mis(1)).unwrap();
    assert_eq!(read.board().fixes().len(), 1);
    assert_eq!(read.board().fixes()[0].item.id, fix(1));
}
