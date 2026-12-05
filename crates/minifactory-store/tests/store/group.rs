//! Milestone 5: a group of events over several refs, written all or none.

use std::sync::{Arc, Barrier};
use std::thread;

use minifactory_model::{
    Change, Declaration, EntityId, FixEvent, FixId, FixItem, Group, MilestoneEvent,
    MilestoneSnapshot, MissionEvent, MissionSnapshot, MissionState, Refusal,
};
use minifactory_store::layout::{entity_ref, ref_of};
use minifactory_store::{Record, Store, StoreError};

use crate::common::*;

#[test]
fn a_declaration_touching_two_entities_moves_both_refs() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    let read = declare(&store, vec![Declaration::Validate]);
    let before = repo.minifactory_refs();
    let group = read
        .board()
        .decide(&Declaration::Milestone(MilestoneEvent::Started {
            milestone: mil(1),
        }))
        .unwrap();
    assert_eq!(
        group.entities(),
        [EntityId::Mission(mis(1)), EntityId::Milestone(mil(1))]
    );
    let after = store.write_group(&read, &group, HUMAN_ACTOR).unwrap();
    for id in group.entities() {
        let head = after.head(id).unwrap();
        assert_ne!(Some(head), read.head(id), "{id}");
        assert_eq!(repo.ref_target(&entity_ref(id)), Some(head.to_string()));
    }
    // Only those two refs moved.
    let moved: Vec<String> = repo
        .minifactory_refs()
        .into_iter()
        .filter(|entry| !before.contains(entry))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        moved,
        [ref_of(mil(1)), ref_of(mis(1))],
        "listed in ref name order"
    );
    // The board written is the board read back, and each ref is a valid history.
    assert_eq!(store.read_board(mis(1)).unwrap(), after);
    assert_eq!(after.board().mission().state, MissionState::Running);
    assert_eq!(
        store.replay::<MissionSnapshot>(mis(1)).unwrap().unwrap(),
        after.board().mission().clone()
    );
}

#[test]
fn the_last_milestone_done_and_the_review_request_are_written_together() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    let read = declare(&store, before_the_last_done());
    let group = read.board().decide(&last_done()).unwrap();
    assert_eq!(
        group.changes(),
        [
            Change::Milestone(MilestoneEvent::Done {
                milestone: mil(2),
                at: at(30)
            }),
            Change::Mission(MissionEvent::ReviewRequested { mission: mis(1) }),
        ]
    );
    let after = store.write_group(&read, &group, HUMAN_ACTOR).unwrap();
    assert_eq!(after.board().mission().state, MissionState::Review);
    assert_eq!(
        store.history::<MissionSnapshot>(mis(1)).unwrap().last(),
        Some(&Record::Event(MissionEvent::ReviewRequested {
            mission: mis(1)
        }))
    );
    assert!(
        store
            .read::<MilestoneSnapshot>(mil(2))
            .unwrap()
            .unwrap()
            .snapshot
            .state
            .is_done()
    );
}

#[test]
fn a_group_with_one_conflicting_ref_leaves_all_refs_as_they_were() {
    // The conflicting ref is the mission in one case, the milestone in the other, so
    // the refused ref comes both before and after the one that would have moved.
    for conflicting in [EntityId::Mission(mis(1)), EntityId::Milestone(mil(2))] {
        let repo = Repo::new();
        let store = repo.store();
        mission_in(&store);
        let read = declare(&store, before_the_last_done());
        let group = read.board().decide(&last_done()).unwrap();

        // Another writer moves one of the two refs after the board was read. The store
        // writes flow events only as groups, so this writer is not the store.
        let parent = read.head(conflicting).unwrap().to_string();
        match conflicting {
            EntityId::Mission(id) => repo.write_foreign::<MissionSnapshot>(
                id,
                &parent,
                read.board().mission(),
                &MissionEvent::ReviewRequested { mission: id },
            ),
            EntityId::Milestone(id) => repo.write_foreign::<MilestoneSnapshot>(
                id,
                &parent,
                read.board().milestone(id).unwrap(),
                &MilestoneEvent::Done {
                    milestone: id,
                    at: at(31),
                },
            ),
            EntityId::Fix(_)
            | EntityId::Decision(_)
            | EntityId::Drive(_)
            | EntityId::Session(_)
            | EntityId::Question(_)
            | EntityId::Debt(_)
            | EntityId::Defect(_)
            | EntityId::Risk(_)
            | EntityId::Note(_)
            | EntityId::Trap(_)
            | EntityId::Alert(_)
            | EntityId::Delivery(_)
            | EntityId::StrategicInitiative(_)
            | EntityId::Ticket(_)
            | EntityId::Initiative(_) => unreachable!(),
        };
        let before = repo.minifactory_refs();

        let err = store.write_group(&read, &group, HUMAN_ACTOR).unwrap_err();
        match &err {
            StoreError::Conflict {
                reference,
                expected,
                actual,
            } => {
                assert_eq!(reference, &entity_ref(conflicting));
                assert_eq!(*expected, read.head(conflicting));
                assert_eq!(
                    actual.map(|head| head.to_string()),
                    repo.ref_target(&entity_ref(conflicting))
                );
            }
            other => panic!("expected a conflict, got {other}"),
        }
        assert_eq!(repo.minifactory_refs(), before, "{conflicting}");
    }
}

#[test]
fn a_group_the_model_refuses_is_not_written() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    let read = declare(&store, before_the_last_done());
    let before = repo.minifactory_refs();
    // Half of the transition: the last milestone done without the review request.
    let half = Group::new(vec![Change::Milestone(MilestoneEvent::Done {
        milestone: mil(2),
        at: at(30),
    })]);
    let err = store.write_group(&read, &half, HUMAN_ACTOR).unwrap_err();
    assert!(
        matches!(
            &err,
            StoreError::Refused(Refusal::ReviewNotRequested { .. })
        ),
        "{err}"
    );
    assert_eq!(repo.minifactory_refs(), before);
}

#[test]
fn a_verdict_and_its_fix_items_are_written_together() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    let mut declarations = before_the_last_done();
    declarations.push(last_done());
    let read = declare(&store, declarations);
    let findings: Vec<FixItem> = (0..2)
        .map(|_| {
            let id = store.allocate::<FixId>(HUMAN_ACTOR).unwrap();
            fix_item(id.number(), 1)
        })
        .collect();
    let group = read.board().decide(&not_valid(findings)).unwrap();
    let after = store.write_group(&read, &group, HUMAN_ACTOR).unwrap();
    assert_eq!(after.board().mission().round, 1);
    assert_eq!(store.list::<FixId>().unwrap(), [fix(1), fix(2)]);
    assert_eq!(store.read_board(mis(1)).unwrap(), after);

    // The round goes on through groups, and its last item sends the mission to review.
    let after = declare(
        &store,
        vec![
            Declaration::Fix(FixEvent::Started { item: fix(1) }),
            Declaration::Fix(FixEvent::Done {
                item: fix(1),
                at: at(40),
            }),
            Declaration::Fix(FixEvent::Started { item: fix(2) }),
            Declaration::Fix(FixEvent::Done {
                item: fix(2),
                at: at(41),
            }),
        ],
    );
    assert_eq!(after.board().mission().state, MissionState::Review);
}

#[test]
fn a_fix_item_created_by_another_writer_meanwhile_is_a_conflict() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    let mut declarations = before_the_last_done();
    declarations.push(last_done());
    let read = declare(&store, declarations);
    allocated_up_to(&store, fix(1));
    let group = read
        .board()
        .decide(&not_valid(vec![fix_item(1, 1)]))
        .unwrap();
    // Written by another writer: the store creates fix items only with their verdict.
    repo.write_history::<minifactory_model::FixSnapshot>(
        &ref_of(fix(1)),
        &[Record::Created(fix_item(1, 1))],
    );
    let before = repo.minifactory_refs();
    let err = store.write_group(&read, &group, HUMAN_ACTOR).unwrap_err();
    assert!(
        matches!(&err, StoreError::Conflict { reference, expected: None, .. } if *reference == ref_of(fix(1))),
        "{err}"
    );
    assert_eq!(repo.minifactory_refs(), before);
}

#[test]
fn of_racing_groups_from_one_board_exactly_one_is_written() {
    const RACERS: usize = 6;
    for _ in 0..5 {
        let repo = Repo::new();
        let store = repo.store();
        mission_in(&store);
        let read = Arc::new(declare(&store, before_the_last_done()));
        let barrier = Arc::new(Barrier::new(RACERS));
        let handles: Vec<_> = (0..RACERS)
            .map(|n| {
                let path = repo.path.clone();
                let read = Arc::clone(&read);
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    let store = Store::open(&path).unwrap();
                    let done = Declaration::Milestone(MilestoneEvent::Done {
                        milestone: mil(2),
                        at: at(30 + n as u64),
                    });
                    let group = read.board().decide(&done).unwrap();
                    barrier.wait();
                    store
                        .write_group(&read, &group, HUMAN_ACTOR)
                        .map(|after| after.head(EntityId::Mission(mis(1))))
                })
            })
            .collect();
        let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        let winners: Vec<_> = results.iter().filter(|r| r.is_ok()).collect();
        assert_eq!(winners.len(), 1, "{results:?}");
        for result in &results {
            assert!(
                matches!(result, Ok(_) | Err(StoreError::Conflict { .. })),
                "{result:?}"
            );
        }
        // One milestone done and one review request: one valid history per ref.
        let mission = store.history::<MissionSnapshot>(mis(1)).unwrap();
        let requests = mission
            .iter()
            .filter(|r| matches!(r, Record::Event(MissionEvent::ReviewRequested { .. })))
            .count();
        assert_eq!(requests, 1);
        assert_eq!(
            store.replay::<MilestoneSnapshot>(mil(2)).unwrap().unwrap(),
            store
                .read::<MilestoneSnapshot>(mil(2))
                .unwrap()
                .unwrap()
                .snapshot
        );
        assert_eq!(
            store.read_board(mis(1)).unwrap().board().mission().state,
            MissionState::Review
        );
    }
}

#[test]
fn a_group_whose_verdict_and_new_items_differ_is_refused_with_nothing_written() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    let mut declarations = before_the_last_done();
    declarations.push(last_done());
    let read = declare(&store, declarations);
    let verdict = |fixes: Vec<FixId>| {
        Change::Mission(MissionEvent::Verdict {
            mission: mis(1),
            verdict: minifactory_model::Verdict::NotValid,
            fixes,
            findings: Vec::new(),
        })
    };
    let cases = [
        (
            vec![
                verdict(vec![fix(1), fix(2)]),
                Change::NewFix(fix_item(1, 1)),
            ],
            Refusal::FixNotCreated { item: fix(2) },
        ),
        (
            vec![
                verdict(vec![fix(1)]),
                Change::NewFix(fix_item(1, 1)),
                Change::NewFix(fix_item(2, 1)),
            ],
            Refusal::FixNotListed { item: fix(2) },
        ),
        (
            vec![
                verdict(vec![fix(1), fix(1)]),
                Change::NewFix(fix_item(1, 1)),
            ],
            Refusal::FixListedTwice { item: fix(1) },
        ),
    ];
    let refs = repo.minifactory_refs();
    let objects = repo.git(&["count-objects", "-v"]);
    for (changes, expected) in cases {
        let err = store
            .write_group(&read, &Group::new(changes), HUMAN_ACTOR)
            .unwrap_err();
        assert!(
            matches!(&err, StoreError::Refused(refusal) if *refusal == expected),
            "{err}"
        );
        assert_eq!(repo.minifactory_refs(), refs);
        assert_eq!(repo.git(&["count-objects", "-v"]), objects);
    }
}
