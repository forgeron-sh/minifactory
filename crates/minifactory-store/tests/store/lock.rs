//! MIS-0005 milestone 1: one store-wide lock around everything that can send half a
//! group, and locks left by a crashed writer reported with the file to remove.

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;

use minifactory_model::{
    Decision, DecisionId, Declaration, FixId, FixItem, Milestone, MilestoneEvent, MilestoneId,
    MilestoneSnapshot, Mission, MissionId, MissionSnapshot,
};
use minifactory_store::layout::{entity_ref, ref_of};
use minifactory_store::{Record, Store, StoreError};

use crate::common::*;

/// The refs one write moved, each with the head it moved to.
type Step = Vec<(String, String)>;

const MISSIONS: u32 = 12;
const FIXES: u32 = 20;

/// Writes `MISSIONS` missions in the clone at `path`, each through its whole flow up to
/// a not-valid verdict that opens a round of `FIXES` items, and returns every write in
/// order. Most writes are groups over several refs: the start, the last milestone done
/// with the review request, and the verdict with its items.
fn write_missions(path: &Path) -> Vec<Step> {
    let store = Store::open(path).unwrap();
    let mut steps = Vec::new();
    for _ in 0..MISSIONS {
        let mission_id = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
        let milestone_id = store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap();
        let mut definition = Mission::new(mission_id, "Racing");
        definition.milestones = vec![milestone_id];
        let head = store
            .append::<MissionSnapshot>(mission_id, None, &Record::Created(definition), HUMAN_ACTOR)
            .unwrap();
        steps.push(vec![(ref_of(mission_id), head.to_string())]);
        let milestone = Milestone::new(
            milestone_id,
            mission_id,
            NonZeroU32::new(1).unwrap(),
            "the only milestone",
        );
        let head = store
            .append::<MilestoneSnapshot>(
                milestone_id,
                None,
                &Record::Created(milestone),
                HUMAN_ACTOR,
            )
            .unwrap();
        steps.push(vec![(ref_of(milestone_id), head.to_string())]);

        let mut declarations = vec![Declaration::Validate];
        declarations.extend(
            [
                MilestoneEvent::Started {
                    milestone: milestone_id,
                },
                MilestoneEvent::TestsWritten {
                    milestone: milestone_id,
                    tests: hash("aa"),
                },
                MilestoneEvent::ImplementationDone {
                    milestone: milestone_id,
                    tree: hash("bb"),
                },
                MilestoneEvent::Done {
                    milestone: milestone_id,
                    at: at(10),
                },
            ]
            .map(Declaration::Milestone),
        );
        let findings = (0..FIXES)
            .map(|n| {
                let id = store.allocate::<FixId>(HUMAN_ACTOR).unwrap();
                FixItem::new(id, mission_id, 1, format!("finding {n}"))
            })
            .collect();
        declarations.push(not_valid(findings));

        let mut read = store.read_board(mission_id).unwrap();
        for declaration in declarations {
            let group = read.board().decide(&declaration).unwrap();
            read = store.write_group(&read, &group, HUMAN_ACTOR).unwrap();
            steps.push(
                group
                    .entities()
                    .into_iter()
                    .map(|id| (entity_ref(id), read.head(id).unwrap().to_string()))
                    .collect(),
            );
        }
    }
    steps
}

/// Every ref of the repository at `path` under `refs/minifactory/`, with its target.
fn listing(path: &Path) -> BTreeMap<String, String> {
    refs_of(path).into_iter().collect()
}

/// The first group that `refs` holds part of: some of its refs at its heads or later,
/// and some still before it.
fn half_group(steps: &[Step], refs: &BTreeMap<String, String>) -> Option<String> {
    // Each ref's history is linear and written by one writer, so the step that wrote a
    // head tells how far that ref has come.
    let mut written_at = BTreeMap::new();
    for (index, step) in steps.iter().enumerate() {
        for (_, head) in step {
            written_at.insert(head.clone(), index);
        }
    }
    for (index, step) in steps.iter().enumerate().filter(|(_, s)| s.len() > 1) {
        let reached = step
            .iter()
            .filter(|(reference, _)| {
                refs.get(reference)
                    .and_then(|head| written_at.get(head))
                    .is_some_and(|at| *at >= index)
            })
            .count();
        if reached != 0 && reached != step.len() {
            return Some(format!(
                "group {index} has {reached} of its {} refs: {step:?}",
                step.len()
            ));
        }
    }
    None
}

/// Group writes in one clone while another `Store` on the same clone pushes and syncs
/// it to the authority as fast as it can. Every state the authority was left in after a
/// push must hold each group whole or not at all.
#[test]
fn a_push_during_group_writes_never_sends_part_of_a_group() {
    for _ in 0..10 {
        let pair = Pair::new();
        let done = Arc::new(AtomicBool::new(false));
        let barrier = Arc::new(Barrier::new(2));

        let writer = {
            let path = pair.clone.clone();
            let done = Arc::clone(&done);
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                let steps = write_missions(&path);
                done.store(true, Ordering::SeqCst);
                steps
            })
        };
        let pusher = {
            let path = pair.clone.clone();
            let authority = pair.authority.clone();
            let done = Arc::clone(&done);
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                let store = Store::open(&path).unwrap();
                let mut seen = Vec::new();
                barrier.wait();
                let mut round = 0_u32;
                while !done.load(Ordering::SeqCst) {
                    // Mostly pushes, the fastest way to send local refs, and a sync now
                    // and then, which sends them too.
                    if round % 4 != 3 {
                        store.push("origin").unwrap();
                    } else {
                        store.sync("origin").unwrap();
                    }
                    round += 1;
                    seen.push(listing(&authority));
                }
                store.push("origin").unwrap();
                seen.push(listing(&authority));
                seen
            })
        };
        let steps = writer.join().unwrap();
        let seen = pusher.join().unwrap();

        assert!(
            seen.len() >= 3,
            "the pushes raced the writes: {}",
            seen.len()
        );
        for refs in &seen {
            assert_eq!(half_group(&steps, refs), None);
        }
        // The last push sent everything, and no lock was left behind.
        assert_eq!(seen.last(), Some(&listing(&pair.clone)));
        assert!(!pair.clone.join(".git/minifactory.lock").exists());
    }
}

/// The store-wide lock, as a writer that crashed while holding it would leave it.
fn leave_store_lock(git_dir: &Path) -> PathBuf {
    let file = git_dir.join("minifactory.lock");
    std::fs::write(&file, b"").unwrap();
    file
}

fn assert_locked(result: Result<(), StoreError>, file: &Path) {
    let err = result.unwrap_err();
    match &err {
        StoreError::Locked { file: named } => {
            assert_eq!(
                std::fs::canonicalize(named).unwrap(),
                std::fs::canonicalize(file).unwrap()
            );
        }
        other => panic!("expected a lock naming {}, got {other}", file.display()),
    }
    let message = err.to_string();
    assert!(
        message.contains(&file.file_name().unwrap().to_string_lossy().to_string()),
        "{message}"
    );
    assert!(!message.contains('\n'), "{message}");
}

/// One call of the store, run in a thread of its own.
type Call = Box<dyn FnOnce(&Store) -> Result<(), StoreError> + Send>;

/// A group write, a push and a sync all take the store-wide lock, so a lock left behind
/// stops each of them, and each names the file to remove.
#[test]
fn a_stale_store_lock_is_reported_with_its_file() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    mission_in(&store);
    let read = store.read_board(mis(1)).unwrap();
    let group = read.board().decide(&Declaration::Validate).unwrap();
    let file = leave_store_lock(&pair.clone.join(".git"));
    let before = refs_of(&pair.clone);

    // In parallel, since each one waits for the lock before it gives up.
    let calls: Vec<Call> = vec![
        Box::new(move |store| store.write_group(&read, &group, HUMAN_ACTOR).map(|_| ())),
        Box::new(|store| store.push("origin")),
        Box::new(|store| store.sync("origin").map(|_| ())),
    ];
    let handles: Vec<_> = calls
        .into_iter()
        .map(|call| {
            let path = pair.clone.clone();
            thread::spawn(move || {
                call(&Store::open(&path).unwrap().with_lock_wait(SHORT_LOCK_WAIT))
            })
        })
        .collect();
    for handle in handles {
        assert_locked(handle.join().unwrap(), &file);
    }
    assert_eq!(refs_of(&pair.clone), before);
    assert_eq!(refs_of(&pair.authority), []);
    assert!(
        file.exists(),
        "the store never removes a lock it does not hold"
    );
}

/// A ref's own lock, left by a writer that crashed between preparing and committing its
/// transaction.
#[test]
fn a_stale_ref_lock_is_reported_with_its_file() {
    let repo = Repo::new();
    let store = repo.store().with_lock_wait(SHORT_LOCK_WAIT);
    let id = store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    let file = repo.path.join(".git").join(format!("{}.lock", ref_of(id)));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, b"").unwrap();
    let before = repo.minifactory_refs();

    let written = store.append::<Decision>(
        id,
        None,
        &Record::Created(decision(id.number())),
        HUMAN_ACTOR,
    );
    assert_locked(written.map(|_| ()), &file);
    assert_eq!(repo.minifactory_refs(), before);
}

// MIS-0095 milestone 1: the lock hook, which lets the binary hold its signals while the
// store lock is held (DEC-0053).

/// Each call of the process-wide hook: the lock file, whether the lock was taken or
/// given back, and whether the file existed at that moment.
static CALLS: std::sync::Mutex<Vec<(PathBuf, bool, bool)>> = std::sync::Mutex::new(Vec::new());

fn record(file: &Path, held: bool) {
    CALLS
        .lock()
        .unwrap()
        .push((file.to_path_buf(), held, file.exists()));
}

/// The calls made for the repository at `path`, in order. Tests share the hook, so each
/// keeps the calls of its own repository.
fn calls_for(path: &Path) -> Vec<(bool, bool)> {
    let own = path.join(".git").canonicalize().unwrap();
    CALLS
        .lock()
        .unwrap()
        .iter()
        .filter(|(file, _, _)| {
            file.parent()
                .and_then(|dir| dir.canonicalize().ok())
                .is_some_and(|dir| dir == own)
        })
        .map(|(_, held, exists)| (*held, *exists))
        .collect()
}

#[test]
fn a_writer_tells_the_hook_when_it_holds_the_lock_and_when_the_file_is_gone() {
    minifactory_store::set_lock_hook(record);
    let repo = Repo::new();
    let store = repo.store();
    assert_eq!(calls_for(&repo.path), []);
    let writer = store.writer().unwrap();
    assert_eq!(calls_for(&repo.path), [(true, true)]);
    drop(writer);
    assert_eq!(calls_for(&repo.path), [(true, true), (false, false)]);
}

#[test]
fn a_sync_tells_the_hook_when_it_holds_the_lock_and_when_the_file_is_gone() {
    minifactory_store::set_lock_hook(record);
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    store.sync("origin").unwrap();
    let calls = calls_for(&pair.clone);
    assert!(!calls.is_empty());
    assert_eq!(calls.len() % 2, 0, "{calls:?}");
    for call in calls.chunks(2) {
        assert_eq!(call, [(true, true), (false, false)], "{calls:?}");
    }
    assert!(!pair.clone.join(".git/minifactory.lock").exists());
}

#[test]
fn a_store_that_waits_for_the_lock_does_not_tell_the_hook() {
    minifactory_store::set_lock_hook(record);
    let repo = Repo::new();
    let store = repo.store().with_lock_wait(SHORT_LOCK_WAIT);
    let file = repo.path.join(".git/minifactory.lock");
    std::fs::write(&file, b"").unwrap();
    assert!(store.writer().is_err());
    assert_eq!(calls_for(&repo.path), []);
    assert!(file.exists());
}

#[test]
fn a_store_from_either_constructor_waits_ten_seconds_by_default() {
    let repo = Repo::new();
    let ten = std::time::Duration::from_secs(10);
    assert_eq!(Store::open(&repo.path).unwrap().lock_wait(), ten);
    assert_eq!(Store::discover(&repo.path).unwrap().lock_wait(), ten);
    assert_eq!(
        repo.store().with_lock_wait(SHORT_LOCK_WAIT).lock_wait(),
        SHORT_LOCK_WAIT
    );
}

/// Runs `call` and returns what it returned with how long it took.
fn timed<T>(call: impl FnOnce() -> T) -> (T, std::time::Duration) {
    let start = std::time::Instant::now();
    let result = call();
    (result, start.elapsed())
}

fn assert_waited_the_short_wait(waited: std::time::Duration) {
    assert!(
        waited >= SHORT_LOCK_WAIT && waited < std::time::Duration::from_secs(2),
        "{waited:?}"
    );
}

#[test]
fn a_short_wait_refuses_a_held_store_lock_after_its_length() {
    let repo = Repo::new();
    let store = repo.store().with_lock_wait(SHORT_LOCK_WAIT);
    let file = leave_store_lock(&repo.path.join(".git"));
    let (result, waited) = timed(|| store.writer().map(|_| ()));
    assert_locked(result, &file);
    assert_waited_the_short_wait(waited);
}

#[test]
fn a_short_wait_refuses_a_held_ref_lock_after_its_length() {
    let repo = Repo::new();
    let store = repo.store().with_lock_wait(SHORT_LOCK_WAIT);
    let id = store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    let file = repo.path.join(".git").join(format!("{}.lock", ref_of(id)));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, b"").unwrap();
    let (result, waited) = timed(|| {
        store
            .append::<Decision>(
                id,
                None,
                &Record::Created(decision(id.number())),
                HUMAN_ACTOR,
            )
            .map(|_| ())
    });
    assert_locked(result, &file);
    assert_waited_the_short_wait(waited);
}
