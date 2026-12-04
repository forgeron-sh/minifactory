//! MIS-0060 milestone 1: a session's log is kept on a ref of its own (DEC-0039).

use minifactory_model::{Role, SessionId};
use minifactory_store::layout::{log_file, log_ref};
use minifactory_store::{Store, StoreError};

use crate::common::*;

fn ses(n: u32) -> SessionId {
    SessionId::new(n)
}

#[test]
fn a_log_is_written_on_its_own_ref_and_read_back() {
    let repo = Repo::new();
    let store = repo.store();
    let bytes = b"first line\nsecond \xff line\n";
    let head = store.write_log(ses(7), bytes, Role::Coder).unwrap();
    let reference = log_ref(ses(7));
    assert_eq!(reference, "refs/minifactory/logs/SES-0007");
    assert_eq!(repo.ref_target(&reference), Some(head.to_string()));
    assert_eq!(store.read_log(ses(7)).unwrap().as_deref(), Some(&bytes[..]));
    // One commit, no parent, one file named after the session.
    assert_eq!(repo.git(&["rev-list", "--count", &reference]), "1");
    assert_eq!(
        repo.git(&["ls-tree", "--name-only", &reference]),
        log_file(ses(7))
    );
    assert_eq!(log_file(ses(7)), "SES-0007.log");
    // Another session has no log, and the two do not touch.
    assert_eq!(store.read_log(ses(8)).unwrap(), None);
    store.write_log(ses(8), b"other", Role::Coder).unwrap();
    assert_eq!(store.read_log(ses(7)).unwrap().as_deref(), Some(&bytes[..]));
}

#[test]
fn an_empty_log_is_a_log() {
    let repo = Repo::new();
    let store = repo.store();
    store.write_log(ses(1), b"", Role::Coder).unwrap();
    assert_eq!(store.read_log(ses(1)).unwrap(), Some(Vec::new()));
}

#[test]
fn a_log_is_never_rewritten() {
    let repo = Repo::new();
    let store = repo.store();
    let head = store.write_log(ses(1), b"one", Role::Coder).unwrap();
    let err = store.write_log(ses(1), b"two", Role::Coder).unwrap_err();
    assert!(
        matches!(&err, StoreError::Conflict { reference, expected: None, actual: Some(actual) }
            if reference == &log_ref(ses(1)) && *actual == head),
        "{err}"
    );
    assert_eq!(
        store.read_log(ses(1)).unwrap().as_deref(),
        Some(&b"one"[..])
    );
    assert_eq!(repo.ref_target(&log_ref(ses(1))), Some(head.to_string()));
}

#[test]
fn a_session_without_a_log_ref_reads_none() {
    let repo = Repo::new();
    assert_eq!(repo.store().read_log(ses(3)).unwrap(), None);
    assert_eq!(repo.minifactory_refs(), []);
}

#[test]
fn the_commit_names_the_role_that_wrote_it_in_its_last_paragraph() {
    for role in [Role::Coder, Role::Reviewer, HUMAN_ACTOR] {
        let repo = Repo::new();
        repo.store().write_log(ses(1), b"x", role).unwrap();
        let message = repo.git(&["log", "-1", "--format=%B", &log_ref(ses(1))]);
        let last = message.trim_end().rsplit("\n\n").next().unwrap();
        assert!(
            last.lines()
                .any(|line| line == format!("Written-by: {role}")),
            "{role}: {message:?}"
        );
    }
}

#[test]
fn a_stale_store_lock_stops_a_log_write_and_names_its_file() {
    let repo = Repo::new();
    let file = repo.path.join(".git/minifactory.lock");
    std::fs::write(&file, b"").unwrap();
    let err = Store::open(&repo.path)
        .unwrap()
        .with_lock_wait(SHORT_LOCK_WAIT)
        .write_log(ses(1), b"x", Role::Coder)
        .unwrap_err();
    assert!(matches!(err, StoreError::Locked { .. }), "{err}");
    assert_eq!(repo.ref_target(&log_ref(ses(1))), None);
}

/// A log is sent by `push` and kept by `fetch` in another clone, which reports it as
/// neither misnamed nor refused, and reads it back (DEC-0039).
#[test]
fn a_log_travels_with_a_push_and_a_fetch() {
    let pair = Pair::new();
    let writer = Store::open(&pair.clone).unwrap();
    writer.write_log(ses(4), b"line\n", Role::Coder).unwrap();
    writer.push("origin").unwrap();
    assert_eq!(
        refs_of(&pair.authority)
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        [log_ref(ses(4)).as_str()]
    );

    let other = pair.second_clone();
    let reader = Store::open(&other).unwrap();
    assert_eq!(reader.read_log(ses(4)).unwrap(), None);
    let fetched = reader.fetch("origin").unwrap();
    assert!(fetched.refused.is_empty(), "{:?}", fetched.refused);
    assert!(fetched.diverged.is_empty());
    assert_eq!(fetched.forwarded, [log_ref(ses(4))]);
    assert_eq!(
        reader.read_log(ses(4)).unwrap().as_deref(),
        Some(&b"line\n"[..])
    );
    // A second sync moves nothing.
    assert!(reader.fetch("origin").unwrap().forwarded.is_empty());
}

/// Anything else under `refs/minifactory/logs/` is a misnamed ref, kept out.
#[test]
fn a_misnamed_log_ref_is_refused_by_a_fetch() {
    let pair = Pair::new();
    let writer = Store::open(&pair.clone).unwrap();
    let head = writer.write_log(ses(4), b"x", Role::Coder).unwrap();
    writer.push("origin").unwrap();
    for bad in ["refs/minifactory/logs/SES-4", "refs/minifactory/logs/other"] {
        git(&pair.authority, &["update-ref", bad, &head.to_string()]);
    }
    let other = pair.second_clone();
    let reader = Store::open(&other).unwrap();
    let fetched = reader.fetch("origin").unwrap();
    let mut refused: Vec<_> = fetched
        .refused
        .iter()
        .map(|s| s.reference.as_str())
        .collect();
    refused.sort_unstable();
    assert_eq!(
        refused,
        ["refs/minifactory/logs/SES-4", "refs/minifactory/logs/other"]
    );
    assert_eq!(fetched.forwarded, [log_ref(ses(4))]);
}

/// `push_session` sends the session's ref and its log, and no other ref, so a ref that
/// diverged on the authority stops neither.
#[test]
fn push_session_sends_the_session_and_its_log_only() {
    use minifactory_model::{Session, Timestamp};
    use minifactory_store::Record;
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let definition = Session::start(
        id,
        mis(1),
        Role::Coder,
        "host",
        Timestamp::from_unix_seconds(10),
        300,
    )
    .unwrap();
    store
        .append::<Session>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    // Without a log yet, only the session goes.
    store.push_session("origin", id).unwrap();
    let names = |path: &std::path::Path| {
        refs_of(path)
            .into_iter()
            .map(|(name, _)| name)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(&pair.authority),
        ["refs/minifactory/sessions/SES-0001"]
    );
    store.write_log(id, b"x", Role::Coder).unwrap();
    // An unrelated ref the authority holds elsewhere.
    mission_in(&store);
    git(
        &pair.authority,
        &[
            "update-ref",
            "refs/minifactory/missions/MIS-0001",
            &git(
                &pair.clone,
                &["rev-parse", "refs/minifactory/sessions/SES-0001"],
            ),
        ],
    );
    store.push_session("origin", id).unwrap();
    assert_eq!(
        names(&pair.authority),
        [
            "refs/minifactory/logs/SES-0001",
            "refs/minifactory/missions/MIS-0001",
            "refs/minifactory/sessions/SES-0001"
        ]
    );
}

// MIS-0066 (DEC-0044): the end of a session and its log are one write.

mod end_with_log {
    use std::path::Path;

    use minifactory_model::{Ending, Role, Session, SessionEvent, SessionId};
    use minifactory_store::layout::{log_ref, ref_of};
    use minifactory_store::{Head, LogKept, Record, Store, StoreError};

    use crate::common::*;

    fn ses(n: u32) -> SessionId {
        SessionId::new(n)
    }

    /// SES-0001 created, and its head.
    fn started(store: &Store) -> Head {
        let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
        assert_eq!(id, ses(1));
        let session = Session::start(id, mis(1), Role::Coder, "host", at(10), 300).unwrap();
        store
            .append::<Session>(id, None, &Record::Created(session), HUMAN_ACTOR)
            .unwrap()
    }

    fn ended() -> SessionEvent {
        SessionEvent::Ended {
            at: at(20),
            how: Ending::Exited { code: 0 },
        }
    }

    fn end(store: &Store, head: Head, file: &Path) -> Result<(Head, LogKept), StoreError> {
        store.end_session_with_log(ses(1), head, ended(), file, HUMAN_ACTOR, Role::Coder)
    }

    fn file_with(repo: &Repo, bytes: &[u8]) -> std::path::PathBuf {
        let file = repo.path.join("session.log");
        std::fs::write(&file, bytes).unwrap();
        file
    }

    #[test]
    fn both_refs_are_there_after_the_call() {
        let repo = Repo::new();
        let store = repo.store();
        let head = started(&store);
        let bytes = b"out\n\xff";
        let file = file_with(&repo, bytes);
        let (new, kept) = end(&store, head, &file).unwrap();
        assert_eq!(kept, LogKept::Kept);
        assert_eq!(repo.ref_target(&ref_of(ses(1))), Some(new.to_string()));
        assert_eq!(store.read_log(ses(1)).unwrap().as_deref(), Some(&bytes[..]));
        assert_eq!(repo.git(&["rev-list", "--count", &log_ref(ses(1))]), "1");
        // The end is on the session, and the lock is free again.
        assert!(!repo.path.join(".git/minifactory.lock").exists());
        let session = store.read::<Session>(ses(1)).unwrap().unwrap().snapshot;
        assert!(session.end.is_some());
    }

    #[test]
    fn the_log_commit_names_the_role_that_wrote_it() {
        let repo = Repo::new();
        let store = repo.store();
        let head = started(&store);
        let file = file_with(&repo, b"x");
        end(&store, head, &file).unwrap();
        let message = repo.git(&["log", "-1", "--format=%B", &log_ref(ses(1))]);
        assert!(message.contains("Written-by: coder"), "{message:?}");
        let message = repo.git(&["log", "-1", "--format=%B", &ref_of(ses(1))]);
        assert!(message.contains("Written-by: human"), "{message:?}");
    }

    /// Neither ref moves when one cannot: the log ref already exists, the session ref is
    /// not at the head given, or a lock is held on one of the two refs.
    #[test]
    fn a_ref_that_cannot_move_leaves_both_unchanged() {
        let planted = |repo: &Repo| {
            let tree = repo.git(&["hash-object", "-w", "-t", "tree", "/dev/null"]);
            let commit = repo.git(&["commit-tree", &tree, "-m", "planted"]);
            repo.git(&["update-ref", &log_ref(ses(1)), &commit]);
            commit
        };

        // The log ref exists.
        let repo = Repo::new();
        let store = repo.store();
        let head = started(&store);
        let commit = planted(&repo);
        let file = file_with(&repo, b"x");
        let err = end(&store, head, &file).unwrap_err();
        assert!(
            matches!(&err, StoreError::Conflict { reference, .. } if reference == &log_ref(ses(1))),
            "{err}"
        );
        assert_eq!(repo.ref_target(&ref_of(ses(1))), Some(head.to_string()));
        assert_eq!(repo.ref_target(&log_ref(ses(1))), Some(commit));

        // The session moved on since the head was read.
        let repo = Repo::new();
        let store = repo.store();
        let head = started(&store);
        let beat = Record::Event(SessionEvent::Heartbeat { at: at(15) });
        let moved = store
            .append::<Session>(ses(1), Some(head), &beat, HUMAN_ACTOR)
            .unwrap();
        let file = file_with(&repo, b"x");
        let err = end(&store, head, &file).unwrap_err();
        assert!(
            matches!(&err, StoreError::Conflict { reference, .. } if reference == &ref_of(ses(1))),
            "{err}"
        );
        assert_eq!(repo.ref_target(&ref_of(ses(1))), Some(moved.to_string()));
        assert_eq!(repo.ref_target(&log_ref(ses(1))), None);

        // A lock held on the log ref: the transaction cannot take both.
        let repo = Repo::new();
        let store = repo.store().with_lock_wait(SHORT_LOCK_WAIT);
        let head = started(&store);
        let lock = repo.path.join(format!(".git/{}.lock", log_ref(ses(1))));
        std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
        std::fs::write(&lock, b"").unwrap();
        let file = file_with(&repo, b"x");
        let err = end(&store, head, &file).unwrap_err();
        assert!(matches!(err, StoreError::Locked { .. }), "{err}");
        assert_eq!(repo.ref_target(&ref_of(ses(1))), Some(head.to_string()));
        assert_eq!(repo.ref_target(&log_ref(ses(1))), None);

        // A lock held on the session ref.
        let repo = Repo::new();
        let store = repo.store().with_lock_wait(SHORT_LOCK_WAIT);
        let head = started(&store);
        let lock = repo.path.join(format!(".git/{}.lock", ref_of(ses(1))));
        std::fs::write(&lock, b"").unwrap();
        let file = file_with(&repo, b"x");
        let err = end(&store, head, &file).unwrap_err();
        assert!(matches!(err, StoreError::Locked { .. }), "{err}");
        assert_eq!(repo.ref_target(&ref_of(ses(1))), Some(head.to_string()));
        assert_eq!(repo.ref_target(&log_ref(ses(1))), None);
    }

    #[test]
    fn a_store_lock_held_by_another_writer_stops_the_whole_call() {
        let repo = Repo::new();
        let store = repo.store().with_lock_wait(SHORT_LOCK_WAIT);
        let head = started(&store);
        std::fs::write(repo.path.join(".git/minifactory.lock"), b"").unwrap();
        let file = file_with(&repo, b"x");
        let err = end(&store, head, &file).unwrap_err();
        assert!(matches!(err, StoreError::Locked { .. }), "{err}");
        assert_eq!(repo.ref_target(&ref_of(ses(1))), Some(head.to_string()));
        assert_eq!(repo.ref_target(&log_ref(ses(1))), None);
    }

    #[test]
    fn a_log_that_cannot_be_read_gives_the_end_alone() {
        let repo = Repo::new();
        // A directory where the file should be: it exists and cannot be read as a file.
        let store = repo.store();
        let head = started(&store);
        let dir = repo.path.join("a-directory");
        std::fs::create_dir(&dir).unwrap();
        let (new, kept) = end(&store, head, &dir).unwrap();
        assert!(
            matches!(&kept, LogKept::Unreadable { file, .. } if file == &dir),
            "{kept:?}"
        );
        assert_eq!(repo.ref_target(&ref_of(ses(1))), Some(new.to_string()));
        assert_eq!(repo.ref_target(&log_ref(ses(1))), None);
        assert!(
            store
                .read::<Session>(ses(1))
                .unwrap()
                .unwrap()
                .snapshot
                .end
                .is_some()
        );
    }

    #[test]
    fn a_missing_or_empty_log_gives_the_end_alone_and_no_fault() {
        for empty in [false, true] {
            let repo = Repo::new();
            let store = repo.store();
            let head = started(&store);
            let file = repo.path.join("session.log");
            if empty {
                std::fs::write(&file, b"").unwrap();
            }
            let (new, kept) = end(&store, head, &file).unwrap();
            assert_eq!(kept, LogKept::Nothing);
            assert_eq!(repo.ref_target(&ref_of(ses(1))), Some(new.to_string()));
            assert_eq!(repo.ref_target(&log_ref(ses(1))), None);
        }
    }

    /// A session ended before this change, with no log, reads as it did.
    #[test]
    fn a_session_ended_without_a_log_reads_as_before() {
        let repo = Repo::new();
        let store = repo.store();
        let head = started(&store);
        store
            .append::<Session>(ses(1), Some(head), &Record::Event(ended()), HUMAN_ACTOR)
            .unwrap();
        assert!(
            store
                .read::<Session>(ses(1))
                .unwrap()
                .unwrap()
                .snapshot
                .end
                .is_some()
        );
        assert_eq!(store.read_log(ses(1)).unwrap(), None);
    }

    /// An event that is not an end is refused like any append, and nothing moves.
    #[test]
    fn a_refused_event_writes_neither_ref() {
        let repo = Repo::new();
        let store = repo.store();
        let head = started(&store);
        let file = file_with(&repo, b"x");
        let heartbeat = SessionEvent::Heartbeat { at: at(5) };
        let err = store
            .end_session_with_log(ses(1), head, heartbeat, &file, HUMAN_ACTOR, Role::Coder)
            .unwrap_err();
        assert!(matches!(err, StoreError::WrongRecord { .. }), "{err}");
        assert_eq!(repo.ref_target(&ref_of(ses(1))), Some(head.to_string()));
        assert_eq!(repo.ref_target(&log_ref(ses(1))), None);
    }
}
