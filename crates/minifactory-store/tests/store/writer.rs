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
        assert_eq!(writer.allocate::<MissionId>().unwrap(), mis(1));
        writer
            .append::<MissionSnapshot>(mis(1), None, &Record::Created(mission(&[1])))
            .unwrap();
        assert_eq!(writer.allocate::<MilestoneId>().unwrap(), mil(1));
        writer
            .append::<MilestoneSnapshot>(mil(1), None, &Record::Created(milestone(1)))
            .unwrap();
        let read = writer.store().read_board(mis(1)).unwrap();
        let group = read.board().decide(&Declaration::Validate).unwrap();
        let read = writer.write_group(&read, &group).unwrap();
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
    store.write_group(&read, &group).unwrap();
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
