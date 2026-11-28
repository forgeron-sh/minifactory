//! MIS-0007: a writer that holds the store-wide lock for a whole command, so a `sync`
//! never pushes what the command has written only in part.

use minifactory_model::{Declaration, MilestoneId, MilestoneSnapshot, MissionId, MissionSnapshot};
use minifactory_store::Record;

use crate::common::*;

#[test]
fn a_writer_holds_the_store_lock_until_it_is_dropped() {
    let repo = Repo::new();
    let store = repo.store();
    let lock = repo.path.join(".git/minifactory.lock");
    {
        let writer = store.writer().unwrap();
        assert!(lock.exists(), "the lock is taken with the writer");
        // Every write goes through the writer without taking the lock a second time.
        assert_eq!(writer.allocate::<MissionId>(HUMAN_ACTOR).unwrap(), mis(1));
        writer
            .append::<MissionSnapshot>(mis(1), None, &Record::Created(mission(&[1])), HUMAN_ACTOR)
            .unwrap();
        assert_eq!(writer.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(1));
        writer
            .append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(1)), HUMAN_ACTOR)
            .unwrap();
        let read = writer.store().read_board(mis(1)).unwrap();
        let group = read.board().decide(&Declaration::Validate).unwrap();
        let read = writer.write_group(&read, &group, HUMAN_ACTOR).unwrap();
        assert_eq!(
            read.board().mission().state,
            minifactory_model::MissionState::Ready
        );
        assert!(lock.exists(), "still held after the writes");
    }
    assert!(!lock.exists(), "released when the writer is dropped");
    // The store's own writes, which take the lock themselves, work again.
    let read = store.read_board(mis(1)).unwrap();
    let group = read.board().decide(&steps(1)[0]).unwrap();
    store.write_group(&read, &group, HUMAN_ACTOR).unwrap();
}

#[test]
fn a_second_writer_waits_for_the_first() {
    let repo = Repo::new();
    let store = repo.store();
    let path = repo.path.clone();
    let writer = store.writer().unwrap();
    let started = std::time::Instant::now();
    let waiter = std::thread::spawn(move || {
        let other = minifactory_store::Store::open(&path).unwrap();
        let second = other.writer().map(|_| ());
        (second, started.elapsed())
    });
    std::thread::sleep(std::time::Duration::from_millis(300));
    drop(writer);
    let (second, waited) = waiter.join().unwrap();
    second.unwrap();
    assert!(
        waited >= std::time::Duration::from_millis(300),
        "the second writer took the lock while the first held it: {waited:?}"
    );
}

// MIS-0045 milestone 3 (NB-0036): a `Store` method that takes the lock, called while the
// same `Store` holds it, fails at once instead of waiting for its own writer.

#[test]
fn a_store_method_under_its_own_live_writer_fails_at_once_and_writes_nothing() {
    use crate::drives::drv;
    use minifactory_model::{Declaration, Role};
    use minifactory_store::StoreError;
    use std::time::{Duration, Instant};

    let repo = Repo::new();
    let store = repo.store();
    mission_in(&store);
    let read = store.read_board(mis(1)).unwrap();
    let group = read.board().decide(&Declaration::Validate).unwrap();
    let folder = tempfile::tempdir().unwrap();
    let lock = repo.path.join(".git/minifactory.lock");
    let before = repo.minifactory_refs();

    let writer = store.writer().unwrap();
    type Call<'a> = Box<dyn Fn() -> Result<(), StoreError> + 'a>;
    let calls: Vec<(&str, Call)> = vec![
        ("writer", Box::new(|| store.writer().map(|_| ()))),
        (
            "write_group",
            Box::new(|| store.write_group(&read, &group, HUMAN_ACTOR).map(|_| ())),
        ),
        (
            "save_drive",
            Box::new(|| {
                store
                    .save_drive(drv(1), folder.path(), Role::Coder, None, "x")
                    .map(|_| ())
            }),
        ),
        (
            "clean_drive",
            Box::new(|| {
                store
                    .clean_drive(drv(1), at(5), None, HUMAN_ACTOR)
                    .map(|_| ())
            }),
        ),
        (
            "create_mission_with_drive",
            Box::new(|| {
                store
                    .create_mission_with_drive(&mission(&[1]), &drive(1), HUMAN_ACTOR)
                    .map(|_| ())
            }),
        ),
        ("fetch", Box::new(|| store.fetch("origin").map(|_| ()))),
        ("push", Box::new(|| store.push("origin"))),
        ("sync", Box::new(|| store.sync("origin").map(|_| ()))),
    ];
    for (call, run) in calls {
        let started = Instant::now();
        let result = run();
        let took = started.elapsed();
        match result {
            Err(StoreError::Locked { file }) => {
                assert!(file.ends_with("minifactory.lock"), "{call}: {file:?}");
            }
            other => panic!("{call}: expected Locked, got {other:?}"),
        }
        assert!(took < Duration::from_secs(2), "{call} waited {took:?}");
    }
    assert!(lock.exists(), "the writer still holds the lock");
    drop(writer);
    assert_eq!(repo.minifactory_refs(), before, "nothing was written");
    // The lock is taken again normally once the writer is gone.
    store.writer().unwrap();
}
