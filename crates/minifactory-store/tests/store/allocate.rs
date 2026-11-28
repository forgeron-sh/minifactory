//! Milestone 4: counters and allocation.

use std::collections::BTreeSet;
use std::sync::{Arc, Barrier};
use std::thread;

use minifactory_model::{
    DecisionId, DriveId, EntityKind, FixId, MilestoneId, MilestoneSnapshot, MissionId,
    MissionSnapshot,
};
use minifactory_store::layout::{counter_ref, ref_of};
use minifactory_store::{Record, Store, StoreError};

use crate::common::*;

#[test]
fn the_first_allocation_of_each_type_is_number_one() {
    let repo = Repo::new();
    let store = repo.store();
    assert_eq!(store.allocate::<MissionId>(HUMAN_ACTOR).unwrap(), mis(1));
    assert_eq!(store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(1));
    assert_eq!(store.allocate::<FixId>(HUMAN_ACTOR).unwrap(), fix(1));
    assert_eq!(
        store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap(),
        DecisionId::new(1)
    );
    assert_eq!(
        store.allocate::<DriveId>(HUMAN_ACTOR).unwrap(),
        DriveId::new(1)
    );
    // Each type has its own counter.
    assert_eq!(store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(2));
    assert_eq!(store.allocate::<MissionId>(HUMAN_ACTOR).unwrap(), mis(2));
}

#[test]
fn a_counter_is_a_ref_whose_commits_record_each_number() {
    let repo = Repo::new();
    let store = repo.store();
    for _ in 0..3 {
        store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap();
    }
    let counter = counter_ref(EntityKind::Milestone);
    assert_eq!(counter, "refs/minifactory/counters/milestones");
    assert_eq!(repo.git(&["show", &format!("{counter}:last")]), "MIL-0003");
    assert_eq!(repo.git(&["rev-list", "--count", &counter]), "3");
    // Allocating creates no entity, and touches nothing else.
    assert_eq!(store.list::<MilestoneId>().unwrap(), []);
    let refs: Vec<String> = repo
        .minifactory_refs()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(refs, [counter]);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn a_deleted_entitys_number_is_never_handed_out_again() {
    let repo = Repo::new();
    let store = repo.store();
    let mut ids = Vec::new();
    for _ in 0..3 {
        let id = store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap();
        store
            .append::<MilestoneSnapshot>(
                id,
                None,
                &Record::Created(milestone(id.number())),
                HUMAN_ACTOR,
            )
            .unwrap();
        ids.push(id);
    }
    assert_eq!(ids, [mil(1), mil(2), mil(3)]);
    // The newest entity, holder of the highest number, is gone.
    repo.git(&["update-ref", "-d", &ref_of(mil(3))]);
    assert_eq!(store.list::<MilestoneId>().unwrap(), [mil(1), mil(2)]);
    assert_eq!(store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(4));
    // And an older one.
    repo.git(&["update-ref", "-d", &ref_of(mil(1))]);
    assert_eq!(store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(5));
}

#[test]
fn concurrent_allocations_give_distinct_identifiers() {
    const THREADS: usize = 8;
    const EACH: usize = 10;
    let repo = Repo::new();
    let barrier = Arc::new(Barrier::new(THREADS));
    let handles: Vec<_> = (0..THREADS)
        .map(|_| {
            let path = repo.path.clone();
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                let store = Store::open(&path).unwrap();
                barrier.wait();
                (0..EACH)
                    .map(|_| store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap())
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let all: Vec<MilestoneId> = handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    let distinct: BTreeSet<MilestoneId> = all.iter().copied().collect();
    assert_eq!(distinct.len(), THREADS * EACH, "{all:?}");
    // No number was skipped either: every winner took the next one.
    let expected: BTreeSet<MilestoneId> = (1..=(THREADS * EACH) as u32).map(mil).collect();
    assert_eq!(distinct, expected);
    let counter = counter_ref(EntityKind::Milestone);
    assert_eq!(repo.git(&["show", &format!("{counter}:last")]), "MIL-0080");
    assert_eq!(repo.git(&["rev-list", "--count", &counter]), "80");
}

/// A counter commit holding `last`, written with plumbing commands.
fn counter_holding(repo: &Repo, kind: EntityKind, last: &str) {
    let blob = git_with_input(
        &repo.path,
        &["hash-object", "-w", "--stdin"],
        last.as_bytes(),
    );
    let tree = git_with_input(
        &repo.path,
        &["mktree"],
        format!("100644 blob {blob}\tlast\n").as_bytes(),
    );
    let commit = repo.git(&["commit-tree", &tree, "-m", "counter"]);
    repo.git(&["update-ref", &counter_ref(kind), &commit]);
}

#[test]
fn a_counter_that_does_not_hold_an_identifier_is_reported() {
    let repo = Repo::new();
    counter_holding(&repo, EntityKind::Milestone, "MIS-0004\n");
    let err = repo
        .store()
        .allocate::<MilestoneId>(HUMAN_ACTOR)
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::Corrupt { reference, .. } if *reference == counter_ref(EntityKind::Milestone)),
        "{err}"
    );
}

#[test]
fn a_counter_at_its_last_number_is_exhausted() {
    let repo = Repo::new();
    counter_holding(&repo, EntityKind::Fix, &format!("FIX-{}\n", u32::MAX));
    let before = repo.minifactory_refs();
    let err = repo.store().allocate::<FixId>(HUMAN_ACTOR).unwrap_err();
    assert!(matches!(&err, StoreError::Exhausted(_)), "{err}");
    assert_eq!(repo.minifactory_refs(), before);
}

/// A counter commit holding `last`, written with plumbing after `parent`, as a hand
/// that moved the counter would write it: a fast-forward, whatever it holds.
fn counter_after(repo: &Repo, kind: EntityKind, parent: &str, last: &str) -> String {
    let blob = git_with_input(
        &repo.path,
        &["hash-object", "-w", "--stdin"],
        last.as_bytes(),
    );
    let tree = git_with_input(
        &repo.path,
        &["mktree"],
        format!("100644 blob {blob}\tlast\n").as_bytes(),
    );
    let commit = repo.git(&["commit-tree", &tree, "-p", parent, "-m", "counter"]);
    repo.git(&["update-ref", &counter_ref(kind), &commit]);
    commit
}

#[test]
fn a_counter_moved_back_is_refused_naming_both_values() {
    // Lowered below its parent, then set back to its parent's own value.
    for last in ["MIL-0002\n", "MIL-0005\n"] {
        let repo = Repo::new();
        let store = repo.store();
        for _ in 0..5 {
            store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap();
        }
        let counter = counter_ref(EntityKind::Milestone);
        let parent = repo.ref_target(&counter).unwrap();
        counter_after(&repo, EntityKind::Milestone, &parent, last);
        let before = repo.minifactory_refs();

        let err = store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap_err();
        match &err {
            StoreError::CounterLowered {
                reference,
                last: found,
                parent,
            } => {
                assert_eq!(reference, &counter);
                assert_eq!(found, last.trim_end());
                assert_eq!(parent, "MIL-0005");
            }
            other => panic!("expected a lowered counter, got {other}"),
        }
        let message = err.to_string();
        assert!(message.contains(last.trim_end()), "{message}");
        assert!(message.contains("MIL-0005"), "{message}");
        assert_eq!(repo.minifactory_refs(), before, "nothing moved");
    }
}

fn assert_not_allocated(err: StoreError, reference: &str, last: Option<&str>) {
    match &err {
        StoreError::NotAllocated {
            reference: refused,
            last: found,
        } => {
            assert_eq!(refused, reference);
            assert_eq!(found.as_deref(), last);
        }
        other => panic!("expected an identifier never allocated, got {other}"),
    }
    assert!(!err.to_string().contains('\n'), "{err}");
}

#[test]
fn a_creation_above_the_counter_is_refused() {
    let repo = Repo::new();
    let store = repo.store();
    let objects = repo.git(&["count-objects", "-v"]);

    // No counter at all: nothing of the type was ever allocated.
    let err = store
        .append::<MissionSnapshot>(mis(1), None, &Record::Created(mission(&[1])), HUMAN_ACTOR)
        .unwrap_err();
    assert_not_allocated(err, &ref_of(mis(1)), None);
    assert_eq!(repo.minifactory_refs(), []);
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);

    // A counter that handed out MIL-0001 only.
    assert_eq!(store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(1));
    let before = repo.minifactory_refs();
    let objects = repo.git(&["count-objects", "-v"]);
    let err = store
        .append::<MilestoneSnapshot>(mil(2), None, &Record::Created(milestone(2)), HUMAN_ACTOR)
        .unwrap_err();
    assert_not_allocated(err, &ref_of(mil(2)), Some("MIL-0001"));
    assert_eq!(repo.minifactory_refs(), before);
    assert_eq!(repo.git(&["count-objects", "-v"]), objects);

    // So allocation never hands out a number whose entity exists: the one above the
    // counter is the next it gives, and its creation goes through.
    assert_eq!(store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(2));
    store
        .append::<MilestoneSnapshot>(mil(2), None, &Record::Created(milestone(2)), HUMAN_ACTOR)
        .unwrap();
}

#[test]
fn a_fix_item_above_the_counter_is_refused_in_its_group() {
    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    let mut declarations = before_the_last_done();
    declarations.push(last_done());
    let read = declare(&store, declarations);
    assert_eq!(store.allocate::<FixId>(HUMAN_ACTOR).unwrap(), fix(1));
    let group = read
        .board()
        .decide(&not_valid(vec![fix_item(1, 1), fix_item(2, 1)]))
        .unwrap();
    let before = repo.minifactory_refs();

    let err = store.write_group(&read, &group, HUMAN_ACTOR).unwrap_err();
    assert_not_allocated(err, &ref_of(fix(2)), Some("FIX-0001"));
    assert_eq!(
        repo.minifactory_refs(),
        before,
        "nothing of the group moved"
    );
    assert_eq!(store.read_board(mis(1)).unwrap(), read);
}
