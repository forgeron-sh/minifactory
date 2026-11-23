//! Milestone 3: appending with compare-and-swap.

use std::sync::{Arc, Barrier};
use std::thread;

use minifactory_model::{
    Decision, DecisionEvent, DecisionId, Drive, DriveId, FixSnapshot, MilestoneEvent,
    MilestoneSnapshot, MissionSnapshot, Refusal, Step,
};
use minifactory_store::layout::ref_of;
use minifactory_store::{Head, Record, RecordOf, Store, StoreError, Stored};

use crate::common::*;

/// Writes `records` through `append`, one after the other, and returns the last head.
fn append_all<S: Stored>(store: &Store, id: S::Id, records: &[RecordOf<S>]) -> Head {
    let mut head = None;
    for record in records {
        head = Some(store.append::<S>(id, head, record).unwrap());
    }
    head.unwrap()
}

/// The snapshot the model folds from `records`.
fn folded<S: Stored>(records: &[RecordOf<S>]) -> S {
    let mut records = records.iter();
    let Some(Record::Created(definition)) = records.next() else {
        panic!("a history starts with its creation")
    };
    records.fold(
        S::create(definition.clone()),
        |snapshot, record| match record {
            Record::Event(event) => snapshot.apply(event).unwrap(),
            Record::Created(_) => panic!("created twice"),
        },
    )
}

#[test]
fn an_entity_is_created_then_appended_to() {
    let repo = Repo::new();
    let store = repo.store();
    let created = store
        .append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(1)))
        .unwrap();
    assert_eq!(
        repo.ref_target("refs/minifactory/milestones/MIL-0001"),
        Some(created.to_string())
    );
    let entry = store.read::<MilestoneSnapshot>(mil(1)).unwrap().unwrap();
    assert_eq!(entry.head, created);
    assert_eq!(entry.snapshot, MilestoneSnapshot::new(milestone(1)));

    let started = store
        .append::<MilestoneSnapshot>(
            mil(1),
            Some(created),
            &Record::Event(MilestoneEvent::Started { milestone: mil(1) }),
        )
        .unwrap();
    assert_ne!(started, created);
    // The new commit's parent is the head the caller read.
    assert_eq!(
        repo.git(&["rev-parse", &format!("{started}^")]),
        created.to_string()
    );
    assert_eq!(
        store.history::<MilestoneSnapshot>(mil(1)).unwrap(),
        [
            Record::Created(milestone(1)),
            Record::Event(MilestoneEvent::Started { milestone: mil(1) })
        ]
    );
    // The commit holds the two files and nothing else, and the working tree is untouched.
    assert_eq!(
        repo.git(&["ls-tree", "--name-only", &started.to_string()]),
        "event.json\nstate.json"
    );
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn the_latest_state_equals_the_replay_for_every_entity_type_written_by_append() {
    let repo = Repo::new();
    let store = repo.store();
    fn check<S>(store: &Store, id: S::Id, records: &[RecordOf<S>])
    where
        S: Stored + PartialEq + std::fmt::Debug,
        RecordOf<S>: PartialEq + std::fmt::Debug,
    {
        let head = append_all::<S>(store, id, records);
        let entry = store.read::<S>(id).unwrap().unwrap();
        assert_eq!(entry.head, head);
        assert_eq!(entry.snapshot, folded::<S>(records), "{}", ref_of(id));
        assert_eq!(store.replay::<S>(id).unwrap().unwrap(), entry.snapshot);
        assert_eq!(store.history::<S>(id).unwrap(), records);
    }
    check::<MissionSnapshot>(&store, mis(1), &mission_history());
    check::<MilestoneSnapshot>(&store, mil(1), &milestone_history(1));
    check::<FixSnapshot>(&store, fix(1), &fix_history(1));
    check::<Decision>(&store, DecisionId::new(1), &decision_history(1));
    check::<Drive>(&store, DriveId::new(1), &drive_history(1));
}

#[test]
fn an_event_the_model_refuses_is_not_written() {
    let repo = Repo::new();
    let store = repo.store();
    let head = append_all::<MilestoneSnapshot>(&store, mil(1), &milestone_history(1)[..2]);
    let refs = repo.minifactory_refs();
    let objects = repo.git(&["count-objects", "-v"]);
    // "Done" right after "started" skips two steps.
    let err = store
        .append::<MilestoneSnapshot>(
            mil(1),
            Some(head),
            &Record::Event(MilestoneEvent::Done {
                milestone: mil(1),
                at: at(10),
            }),
        )
        .unwrap_err();
    assert!(
        matches!(
            &err,
            StoreError::Refused(Refusal::OutOfOrder {
                got: Step::MilestoneDone,
                expected: Step::TestsWritten,
                ..
            })
        ),
        "{err}"
    );
    assert_eq!(repo.minifactory_refs(), refs);
    // Not even an unreferenced object is left behind.
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);

    // The same for a creation the model cannot validate: a fix item of round 0.
    let err = store
        .append::<FixSnapshot>(fix(1), None, &Record::Created(fix_item(1, 0)))
        .unwrap_err();
    assert!(matches!(&err, StoreError::Invalid { .. }), "{err}");
    assert_eq!(repo.ref_target(&ref_of(fix(1))), None);
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);

    // And for a decision that cannot be superseded before it is accepted.
    let err = store
        .append::<Decision>(DecisionId::new(1), None, &Record::Created(decision(1)))
        .and_then(|head| {
            store.append::<Decision>(
                DecisionId::new(1),
                Some(head),
                &Record::Event(DecisionEvent::Superseded {
                    decision: DecisionId::new(1),
                }),
            )
        })
        .unwrap_err();
    assert!(
        matches!(
            &err,
            StoreError::Refused(Refusal::DecisionOutOfOrder { .. })
        ),
        "{err}"
    );
}

#[test]
fn a_stale_head_is_a_conflict_carrying_the_new_head() {
    let repo = Repo::new();
    let store = repo.store();
    let created = append_all::<MilestoneSnapshot>(&store, mil(1), &milestone_history(1)[..1]);
    let started = store
        .append::<MilestoneSnapshot>(
            mil(1),
            Some(created),
            &Record::Event(MilestoneEvent::Started { milestone: mil(1) }),
        )
        .unwrap();
    // Appending after `created` again: the event would apply to that snapshot, but the
    // ref has moved.
    let err = store
        .append::<MilestoneSnapshot>(
            mil(1),
            Some(created),
            &Record::Event(MilestoneEvent::Started { milestone: mil(1) }),
        )
        .unwrap_err();
    match err {
        StoreError::Conflict {
            reference,
            expected,
            actual,
        } => {
            assert_eq!(reference, ref_of(mil(1)));
            assert_eq!(expected, Some(created));
            assert_eq!(actual, Some(started));
        }
        other => panic!("expected a conflict, got {other}"),
    }
    assert_eq!(repo.ref_target(&ref_of(mil(1))), Some(started.to_string()));

    // Creating what exists is a conflict as well.
    let err = store
        .append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(1)))
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::Conflict { expected: None, actual: Some(actual), .. } if *actual == started),
        "{err}"
    );
}

#[test]
fn a_record_that_does_not_fit_the_head_is_refused() {
    let repo = Repo::new();
    let store = repo.store();
    // An event needs the head it applies to.
    let err = store
        .append::<MilestoneSnapshot>(
            mil(1),
            None,
            &Record::Event(MilestoneEvent::Started { milestone: mil(1) }),
        )
        .unwrap_err();
    assert!(matches!(&err, StoreError::WrongRecord { .. }), "{err}");
    // A creation names the entity of the ref.
    let err = store
        .append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(2)))
        .unwrap_err();
    assert!(matches!(&err, StoreError::WrongRecord { .. }), "{err}");
    let head = store
        .append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(1)))
        .unwrap();
    // A creation does not follow a head.
    let err = store
        .append::<MilestoneSnapshot>(mil(1), Some(head), &Record::Created(milestone(1)))
        .unwrap_err();
    assert!(matches!(&err, StoreError::WrongRecord { .. }), "{err}");
    assert_eq!(repo.ref_target(&ref_of(mil(1))), Some(head.to_string()));
    assert_eq!(repo.ref_target(&ref_of(mil(2))), None);
}

const RACERS: usize = 8;

/// Runs `RACERS` threads that each open the repository and call `race` at the same
/// moment, and returns their results in thread order.
fn race<T: Send + 'static>(
    repo: &Repo,
    race: impl Fn(&Store, usize) -> T + Send + Sync + 'static,
) -> Vec<T> {
    let barrier = Arc::new(Barrier::new(RACERS));
    let race = Arc::new(race);
    let handles: Vec<_> = (0..RACERS)
        .map(|n| {
            let path = repo.path.clone();
            let barrier = Arc::clone(&barrier);
            let race = Arc::clone(&race);
            thread::spawn(move || {
                let store = Store::open(&path).unwrap();
                barrier.wait();
                race(&store, n)
            })
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

#[test]
fn of_racing_appends_to_one_entity_exactly_one_wins() {
    for _ in 0..10 {
        let repo = Repo::new();
        let store = repo.store();
        let created = append_all::<MilestoneSnapshot>(&store, mil(1), &milestone_history(1)[..1]);
        let results = race(&repo, move |store, _| {
            store.append::<MilestoneSnapshot>(
                mil(1),
                Some(created),
                &Record::Event(MilestoneEvent::Started { milestone: mil(1) }),
            )
        });
        let winners: Vec<Head> = results
            .iter()
            .filter_map(|r| r.as_ref().ok().copied())
            .collect();
        assert_eq!(winners.len(), 1, "{results:?}");
        let winner = winners[0];
        for result in &results {
            match result {
                Ok(head) => assert_eq!(*head, winner),
                Err(StoreError::Conflict {
                    reference,
                    expected,
                    actual,
                }) => {
                    assert_eq!(reference, &ref_of(mil(1)));
                    assert_eq!(*expected, Some(created));
                    assert_eq!(*actual, Some(winner));
                }
                Err(other) => panic!("expected a conflict, got {other}"),
            }
        }
        // The ref holds one valid history: the creation and one start.
        assert_eq!(repo.ref_target(&ref_of(mil(1))), Some(winner.to_string()));
        assert_eq!(store.history::<MilestoneSnapshot>(mil(1)).unwrap().len(), 2);
        assert_eq!(
            store.replay::<MilestoneSnapshot>(mil(1)).unwrap().unwrap(),
            store
                .read::<MilestoneSnapshot>(mil(1))
                .unwrap()
                .unwrap()
                .snapshot
        );
    }
}

#[test]
fn of_racing_creations_of_one_entity_exactly_one_wins() {
    for _ in 0..10 {
        let repo = Repo::new();
        // Titles differ, so each racer writes a different commit.
        let results = race(&repo, |store, n| {
            let mut definition = milestone(1);
            definition.title = format!("written by racer {n}");
            store.append::<MilestoneSnapshot>(mil(1), None, &Record::Created(definition))
        });
        let winners: Vec<Head> = results
            .iter()
            .filter_map(|r| r.as_ref().ok().copied())
            .collect();
        assert_eq!(winners.len(), 1, "{results:?}");
        for result in &results {
            match result {
                Ok(_) => {}
                Err(StoreError::Conflict {
                    expected: None,
                    actual,
                    ..
                }) => assert_eq!(*actual, Some(winners[0])),
                Err(other) => panic!("expected a conflict, got {other}"),
            }
        }
        let store = repo.store();
        assert_eq!(store.history::<MilestoneSnapshot>(mil(1)).unwrap().len(), 1);
    }
}

/// The ref-writing calls of gix and git. Only the store's one transaction may use them.
const REF_WRITES: [&str; 5] = [
    "edit_reference",
    "edit_references",
    ".transaction()",
    "update-ref",
    "set_target_id",
];

#[test]
fn nothing_writes_a_ref_but_the_one_transaction() {
    // Every source of the library, listed at run time so a new module is not missed.
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources = Vec::new();
    let mut dirs = vec![src];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                sources.push(path);
            }
        }
    }
    assert!(sources.len() >= 2, "{sources:?}");
    let mut writes = Vec::new();
    for path in &sources {
        let text = std::fs::read_to_string(path).unwrap();
        for (number, line) in text.lines().enumerate() {
            if REF_WRITES.iter().any(|call| line.contains(call)) {
                writes.push(format!(
                    "{}:{}",
                    path.file_name().unwrap().to_string_lossy(),
                    number + 1
                ));
            }
        }
    }
    assert_eq!(writes.len(), 1, "{writes:?}");
    assert!(writes[0].starts_with("write.rs:"), "{writes:?}");
}

/// Racers writing the same creation in the same second would write byte-identical
/// commits if nothing set them apart, and a ref that must not exist would then accept
/// the second as already written.
#[test]
fn of_racing_identical_creations_exactly_one_wins() {
    for _ in 0..10 {
        let repo = Repo::new();
        let results = race(&repo, |store, _| {
            store.append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(1)))
        });
        let winners: Vec<Head> = results
            .iter()
            .filter_map(|r| r.as_ref().ok().copied())
            .collect();
        assert_eq!(winners.len(), 1, "{results:?}");
        for result in &results {
            match result {
                Ok(_) => {}
                Err(StoreError::Conflict {
                    expected: None,
                    actual,
                    ..
                }) => assert_eq!(*actual, Some(winners[0])),
                Err(other) => panic!("expected a conflict, got {other}"),
            }
        }
    }
}
