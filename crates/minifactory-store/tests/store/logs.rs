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
