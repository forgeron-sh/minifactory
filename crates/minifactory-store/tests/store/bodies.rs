//! MIS-0006 milestone 1: the body of a mission, a milestone, a fix item and a decision is
//! written at creation and read back by every reader.

use minifactory_model::{
    Decision, DecisionId, FixId, FixItem, FixSnapshot, MilestoneId, MilestoneSnapshot, MissionId,
    MissionSnapshot,
};
use minifactory_store::Record;

use crate::common::*;

const BODY: &str = "## Objective\n\nShow what waits.\n\n- [ ] one line\n- [ ] another\n";

fn body_of(n: u32) -> String {
    format!("{BODY}\nentity {n}\n")
}

/// MIS-0001 with two milestones, every one with its body, written through the store, and
/// a round of fix opened with one finding, which has its body too.
fn board_with_bodies(store: &minifactory_store::Store) {
    assert_eq!(store.allocate::<MissionId>(HUMAN_ACTOR).unwrap(), mis(1));
    store
        .append::<MissionSnapshot>(
            mis(1),
            None,
            &Record::Created(mission(&[1, 2]).with_body(body_of(0))),
            HUMAN_ACTOR,
        )
        .unwrap();
    for n in [1, 2] {
        assert_eq!(store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(n));
        store
            .append::<MilestoneSnapshot>(
                mil(n),
                None,
                &Record::Created(milestone(n).with_body(body_of(n))),
                HUMAN_ACTOR,
            )
            .unwrap();
    }
    let mut declarations = before_the_last_done();
    declarations.push(last_done());
    let read = declare(store, declarations);
    let id = store.allocate::<FixId>(HUMAN_ACTOR).unwrap();
    let findings: Vec<FixItem> = vec![fix_item(id.number(), 1).with_body(body_of(9))];
    let group = read.board().decide(&not_valid(findings)).unwrap();
    store.write_group(&read, &group, HUMAN_ACTOR).unwrap();
}

#[test]
fn a_body_reads_back_through_read_replay_and_history() {
    let repo = Repo::new();
    let store = repo.store();
    board_with_bodies(&store);

    let read = store.read::<MissionSnapshot>(mis(1)).unwrap().unwrap();
    assert_eq!(read.snapshot.mission.body, body_of(0));
    let replayed = store.replay::<MissionSnapshot>(mis(1)).unwrap().unwrap();
    assert_eq!(replayed, read.snapshot);
    match store.history::<MissionSnapshot>(mis(1)).unwrap().first() {
        Some(Record::Created(definition)) => assert_eq!(definition.body, body_of(0)),
        other => panic!("the history starts with {other:?}"),
    }
    assert_eq!(store.verify::<MissionSnapshot>(mis(1)).unwrap(), None);

    for n in [1, 2] {
        let read = store.read::<MilestoneSnapshot>(mil(n)).unwrap().unwrap();
        assert_eq!(read.snapshot.milestone.body, body_of(n));
        let replayed = store.replay::<MilestoneSnapshot>(mil(n)).unwrap().unwrap();
        assert_eq!(replayed, read.snapshot);
        match store.history::<MilestoneSnapshot>(mil(n)).unwrap().first() {
            Some(Record::Created(definition)) => assert_eq!(definition.body, body_of(n)),
            other => panic!("the history starts with {other:?}"),
        }
        assert_eq!(store.verify::<MilestoneSnapshot>(mil(n)).unwrap(), None);
    }

    let read = store.read::<FixSnapshot>(fix(1)).unwrap().unwrap();
    assert_eq!(read.snapshot.item.body, body_of(9));
    let replayed = store.replay::<FixSnapshot>(fix(1)).unwrap().unwrap();
    assert_eq!(replayed, read.snapshot);
    match store.history::<FixSnapshot>(fix(1)).unwrap().first() {
        Some(Record::Created(definition)) => assert_eq!(definition.body, body_of(9)),
        other => panic!("the history starts with {other:?}"),
    }
    assert_eq!(store.verify::<FixSnapshot>(fix(1)).unwrap(), None);
}

#[test]
fn a_decisions_body_survives_its_creation_as_proposed() {
    let repo = Repo::new();
    let store = repo.store();
    let id = store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    // The definition says accepted: the store creates it proposed, and keeps the body.
    let mut definition = Decision::new(id, "One ref per entity").with_body(BODY);
    definition.status = minifactory_model::DecisionStatus::Accepted;
    store
        .append::<Decision>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Decision>(id).unwrap().unwrap();
    assert_eq!(read.snapshot.body, BODY);
    assert_eq!(
        read.snapshot.status,
        minifactory_model::DecisionStatus::Proposed
    );
    let replayed = store.replay::<Decision>(id).unwrap().unwrap();
    assert_eq!(replayed, read.snapshot);
    assert_eq!(store.verify::<Decision>(id).unwrap(), None);
    match store.history::<Decision>(id).unwrap().first() {
        Some(Record::Created(definition)) => assert_eq!(definition.body, BODY),
        other => panic!("the history starts with {other:?}"),
    }
}

#[test]
fn a_body_survives_a_read_through_read_board() {
    let repo = Repo::new();
    let store = repo.store();
    board_with_bodies(&store);
    let read = store.read_board(mis(1)).unwrap();
    let board = read.board();
    assert_eq!(board.mission().mission.body, body_of(0));
    let bodies: Vec<&str> = board
        .milestones()
        .iter()
        .map(|m| m.milestone.body.as_str())
        .collect();
    assert_eq!(bodies, [body_of(1), body_of(2)]);
    let bodies: Vec<&str> = board.fixes().iter().map(|f| f.item.body.as_str()).collect();
    assert_eq!(bodies, [body_of(9)]);
}
