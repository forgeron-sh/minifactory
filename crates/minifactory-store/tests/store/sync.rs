//! Milestone 5: moving refs to and from one authority remote.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Barrier};
use std::thread;

use minifactory_model::{MilestoneEvent, MilestoneId, MilestoneSnapshot, MissionSnapshot};
use minifactory_store::layout::ref_of;
use minifactory_store::{Head, Record, Store, StoreError};
use tempfile::TempDir;

use crate::common::*;

/// A bare authority and two clones. The authority is stock git, as GitHub is: it moves
/// a ref only if it still holds the value the pusher saw, and the pusher refuses to
/// send a ref that does not move forward unless forced.
struct Authority {
    _dir: TempDir,
    path: PathBuf,
    a: PathBuf,
    b: PathBuf,
}

impl Authority {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("authority.git");
        std::fs::create_dir(&path).unwrap();
        git(&path, &["init", "-q", "--bare"]);
        let clone = |name: &str| {
            git(dir.path(), &["clone", "-q", path.to_str().unwrap(), name]);
            dir.path().join(name)
        };
        let a = clone("a");
        let b = clone("b");
        Self {
            _dir: dir,
            path,
            a,
            b,
        }
    }

    fn refs(&self) -> Vec<(String, String)> {
        refs_of(&self.path)
    }
}

fn open(path: &PathBuf) -> Store {
    Store::open(path).unwrap()
}

/// MIS-0001 and MIL-0001 created in `store`, the clone at `path`. They are written with
/// plumbing, as by another writer: transport is under test here, these tests count the
/// refs and numbers their own allocations make, and the store creates only identifiers
/// its counters handed out.
fn created(store: &Store, path: &Path) -> Head {
    write_history_at::<MissionSnapshot>(path, &ref_of(mis(1)), &[Record::Created(mission(&[1]))]);
    write_history_at::<MilestoneSnapshot>(path, &ref_of(mil(1)), &[Record::Created(milestone(1))]);
    store.head(mil(1)).unwrap().unwrap()
}

/// MIL-0001 started after `head` in the clone at `path`. Each clone stands for another
/// machine and only transport is under test here, so the event is written with
/// plumbing: the store writes flow events only as groups, and the group that starts
/// MIL-0001 would move MIS-0001 as well.
fn start(store: &Store, path: &Path, head: Head) -> Result<Head, StoreError> {
    let before = store.read::<MilestoneSnapshot>(mil(1))?.unwrap();
    assert_eq!(before.head, head);
    write_foreign::<MilestoneSnapshot>(
        path,
        mil(1),
        &head.to_string(),
        &before.snapshot,
        &MilestoneEvent::Started { milestone: mil(1) },
    );
    Ok(store.head(mil(1))?.unwrap())
}

#[test]
fn sync_moves_refs_to_and_from_the_authority() {
    let authority = Authority::new();
    let a = open(&authority.a);
    let b = open(&authority.b);
    created(&a, &authority.a);
    assert_eq!(a.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(1));
    a.sync("origin").unwrap();
    assert_eq!(authority.refs(), refs_of(&authority.a));
    assert_eq!(authority.refs().len(), 3);

    b.sync("origin").unwrap();
    assert_eq!(refs_of(&authority.b), authority.refs());
    assert_eq!(
        b.read::<MilestoneSnapshot>(mil(1))
            .unwrap()
            .unwrap()
            .snapshot,
        MilestoneSnapshot::new(milestone(1))
    );
    // The counter came along: B continues the numbering.
    assert_eq!(b.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(2));

    // B's work reaches A through the authority.
    let head = b.head(mil(1)).unwrap().unwrap();
    let started = start(&b, &authority.b, head).unwrap();
    b.sync("origin").unwrap();
    a.sync("origin").unwrap();
    assert_eq!(a.head(mil(1)).unwrap(), Some(started));
    assert_eq!(refs_of(&authority.a), authority.refs());
    // Syncing touches no working tree and no branch.
    for clone in [&authority.a, &authority.b] {
        assert_eq!(git(clone, &["status", "--porcelain"]), "");
        assert_eq!(git(clone, &["for-each-ref", "refs/heads/"]), "");
    }
}

#[test]
fn a_push_over_a_stale_head_is_refused_as_a_whole() {
    let authority = Authority::new();
    let a = open(&authority.a);
    let b = open(&authority.b);
    let head = created(&a, &authority.a);
    a.sync("origin").unwrap();
    b.sync("origin").unwrap();

    // A moves MIL-0001 first.
    start(&a, &authority.a, head).unwrap();
    a.sync("origin").unwrap();
    let after_a = authority.refs();

    // B, still on the old head, moves MIL-0001 too and creates MIL-0002, which alone
    // would be accepted.
    start(&b, &authority.b, head).unwrap();
    write_history_at::<MilestoneSnapshot>(
        &authority.b,
        &ref_of(mil(2)),
        &[Record::Created(milestone(2))],
    );
    let err = b.push("origin").unwrap_err();
    assert!(matches!(&err, StoreError::Rejected { .. }), "{err}");
    assert_eq!(authority.refs(), after_a, "nothing moves on the authority");
    assert!(
        !authority
            .refs()
            .iter()
            .any(|(name, _)| *name == ref_of(mil(2)))
    );

    // A sync fetches first, leaves B's diverged MIL-0001 as it is, and its push is
    // refused as a whole: nothing moves either.
    let local = refs_of(&authority.b);
    let err = b.sync("origin").unwrap_err();
    assert!(matches!(&err, StoreError::Rejected { .. }), "{err}");
    assert_eq!(authority.refs(), after_a);
    assert_eq!(refs_of(&authority.b), local, "B keeps its own head");
    assert_eq!(b.fetch("origin").unwrap().diverged, [ref_of(mil(1))]);
}

/// A forced push, which the store never sends, is not refused by a stock authority:
/// `receive.denyNonFastForwards` covers `refs/heads/` only. DEC-0006 already says
/// misuse is detected afterwards: the other clone's fetch reports the ref as diverged
/// and leaves its own head.
#[test]
fn a_forced_push_is_not_refused_but_the_other_clone_sees_it() {
    let authority = Authority::new();
    let a = open(&authority.a);
    let b = open(&authority.b);
    let head = created(&a, &authority.a);
    a.sync("origin").unwrap();
    b.sync("origin").unwrap();
    let a_head = start(&a, &authority.a, head).unwrap();
    a.sync("origin").unwrap();
    start(&b, &authority.b, head).unwrap();

    git(
        &authority.path,
        &["config", "receive.denyNonFastForwards", "true"],
    );
    git(
        &authority.b,
        &[
            "push",
            "-q",
            "--atomic",
            "--force",
            "origin",
            "refs/minifactory/*:refs/minifactory/*",
        ],
    );
    assert_ne!(
        git(&authority.path, &["rev-parse", &ref_of(mil(1))]),
        a_head.to_string()
    );

    let fetched = a.fetch("origin").unwrap();
    assert_eq!(fetched.diverged, [ref_of(mil(1))]);
    assert_eq!(a.head(mil(1)).unwrap(), Some(a_head));
}

#[test]
fn two_clones_racing_to_push_one_ref_exactly_one_wins() {
    for _ in 0..5 {
        let authority = Authority::new();
        let a = open(&authority.a);
        let b = open(&authority.b);
        let head = created(&a, &authority.a);
        a.sync("origin").unwrap();
        b.sync("origin").unwrap();
        // Each clone moves MIL-0001 from the same head, then both push at once.
        let a_head = start(&a, &authority.a, head).unwrap();
        let b_head = start(&b, &authority.b, head).unwrap();
        assert_ne!(a_head, b_head);
        let results = race_pushes(&authority);
        let winners: Vec<usize> = (0..2).filter(|n| results[*n].is_ok()).collect();
        assert_eq!(winners.len(), 1, "{results:?}");
        for result in &results {
            assert!(
                matches!(result, Ok(()) | Err(StoreError::Rejected { .. })),
                "{result:?}"
            );
        }
        let winner = if winners == [0] { a_head } else { b_head };
        let on_authority = git(&authority.path, &["rev-parse", &ref_of(mil(1))]);
        assert_eq!(on_authority, winner.to_string());
    }
}

#[test]
fn two_clones_allocating_the_same_number_cannot_both_push_it() {
    for _ in 0..5 {
        let authority = Authority::new();
        let a = open(&authority.a);
        let b = open(&authority.b);
        // Both take MIL-0001 locally, in the same second.
        assert_eq!(a.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(1));
        assert_eq!(b.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(1));
        let results = race_pushes(&authority);
        let winners = results.iter().filter(|r| r.is_ok()).count();
        assert_eq!(winners, 1, "{results:?}");
        // The loser cannot sync until it gives its number up: its counter diverged.
        let loser = if results[0].is_ok() { &b } else { &a };
        assert!(loser.sync("origin").is_err());
        assert_eq!(authority.refs().len(), 1);
    }
}

/// Pushes A and B to the authority at the same moment.
fn race_pushes(authority: &Authority) -> Vec<Result<(), StoreError>> {
    let barrier = Arc::new(Barrier::new(2));
    let handles: Vec<_> = [authority.a.clone(), authority.b.clone()]
        .into_iter()
        .map(|path| {
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                let store = Store::open(&path).unwrap();
                barrier.wait();
                store.push("origin")
            })
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

#[test]
fn an_unknown_remote_is_reported_on_one_line() {
    let repo = Repo::new();
    let err = repo.store().sync("nowhere").unwrap_err();
    assert!(matches!(&err, StoreError::Rejected { .. }), "{err}");
    assert!(!err.to_string().contains('\n'), "{err}");
}

/// A remote name is a caller's string: git must never read it as an option, or a name
/// such as `--upload-pack=<command>` runs the command.
#[test]
fn a_remote_named_like_an_option_runs_nothing() {
    let repo = Repo::new();
    let store = repo.store();
    // Something to send, so the push reaches the transport.
    created(&store, &repo.path);
    let dir = tempfile::tempdir().unwrap();
    for (n, option) in ["--upload-pack", "--receive-pack", "--exec"]
        .into_iter()
        .enumerate()
    {
        let marker = dir.path().join(format!("ran-{n}"));
        let remote = format!("{option}=touch {}", marker.display());
        let calls: [(&str, Result<(), StoreError>); 3] = [
            ("fetch", store.fetch(&remote).map(|_| ())),
            ("push", store.push(&remote)),
            ("sync", store.sync(&remote).map(|_| ())),
        ];
        for (call, result) in calls {
            let err = result.unwrap_err();
            assert!(
                matches!(&err, StoreError::Rejected { .. }),
                "{call} {remote}: {err}"
            );
            assert!(!marker.exists(), "{call} {remote} ran the command");
        }
    }
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

/// A clone with no ref under `refs/minifactory/` has nothing to send. Since git 2.49,
/// `git push --atomic --porcelain` with a refspec that matches no local ref fails: it
/// prints "No refs in common", hangs up on receive-pack and exits 1 (MIS-0009). A push
/// or a sync that races ahead of the first write must still succeed and move nothing,
/// whether the authority is empty or already holds refs of another clone.
#[test]
fn a_push_with_nothing_to_send_succeeds_and_moves_nothing() {
    let authority = Authority::new();
    let a = open(&authority.a);
    a.push("origin").unwrap();
    a.sync("origin").unwrap();
    assert_eq!(refs_of(&authority.path), []);
    assert_eq!(refs_of(&authority.a), []);

    let b = open(&authority.b);
    created(&b, &authority.b);
    b.push("origin").unwrap();
    let on_authority = refs_of(&authority.path);
    assert_eq!(on_authority, refs_of(&authority.b));
    a.push("origin").unwrap();
    assert_eq!(refs_of(&authority.path), on_authority);
    assert_eq!(refs_of(&authority.a), []);
}

// MIS-0027 fix round 1: a push holds the store lock only while it reads what to send.

/// Makes the authority of clone `path` answer a push only three seconds after it starts,
/// and touch the returned file when it does start.
fn slow_receive(path: &Path) -> PathBuf {
    let started = path.with_extension("push-started");
    git(
        path,
        &[
            "config",
            "remote.origin.receivepack",
            &format!("touch '{}'; sleep 3; git-receive-pack", started.display()),
        ],
    );
    started
}

/// Pushes clone `path` to its authority on another thread, once its transport started.
fn push_in_background(path: &Path, started: &Path) -> thread::JoinHandle<Result<(), StoreError>> {
    let clone = path.to_path_buf();
    let pushing = thread::spawn(move || Store::open(&clone).unwrap().push("origin"));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !started.exists() && std::time::Instant::now() < deadline {
        thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(started.exists(), "the push never reached the authority");
    pushing
}

#[test]
fn a_write_does_not_wait_for_a_push_in_progress() {
    let authority = Authority::new();
    let a = open(&authority.a);
    created(&a, &authority.a);
    let started = slow_receive(&authority.a);
    let pushing = push_in_background(&authority.a, &started);
    let before = std::time::Instant::now();
    let writer = a.writer().unwrap();
    assert_eq!(writer.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(1));
    drop(writer);
    let waited = before.elapsed();
    assert!(
        !pushing.is_finished(),
        "the push ended first, so the write proves nothing"
    );
    assert!(waited < std::time::Duration::from_secs(1), "{waited:?}");
    pushing.join().unwrap().unwrap();
}

#[test]
fn a_push_sends_the_refs_as_they_were_when_it_began() {
    let authority = Authority::new();
    let a = open(&authority.a);
    created(&a, &authority.a);
    let read = refs_of(&authority.a);
    let started = slow_receive(&authority.a);
    let pushing = push_in_background(&authority.a, &started);
    // A ref written while the push runs: the counter of milestones.
    assert_eq!(a.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(1));
    pushing.join().unwrap().unwrap();
    assert_eq!(authority.refs(), read);
    assert_ne!(refs_of(&authority.a), read);
    // The next push sends it.
    a.push("origin").unwrap();
    assert_eq!(authority.refs(), refs_of(&authority.a));
}

// MIS-0027 fix round 2: a clean while a push is in flight leaves no cleaned content on
// the authority (DEC-0014).

/// MIS-0001, done, owning DRV-0001, saved once, in the clone at `path`; everything on the
/// authority but the content, as after a push that raced the save. Copied from
/// `clean.rs`, for the done mission only.
fn done_drive_with_content_not_pushed(path: &Path) -> minifactory_model::DriveId {
    use minifactory_model::{Drive, MissionEvent, Role, Verdict};
    let store = Store::open(path).unwrap();
    let id = crate::drives::drv(1);
    let mission = mis(1);
    crate::drives::create_drive(&store, Drive::for_mission(id, mission));
    let mut definition = minifactory_model::Mission::new(mission, "mission 1".to_owned());
    definition.drive = Some(id);
    let mut records = vec![Record::Created(definition)];
    records.extend(
        [
            MissionEvent::Validated { mission },
            MissionEvent::Started { mission },
            MissionEvent::ReviewRequested { mission },
            MissionEvent::Verdict {
                mission,
                verdict: Verdict::Valid,
                fixes: Vec::new(),
                findings: Vec::new(),
            },
        ]
        .map(Record::Event),
    );
    write_history_at::<MissionSnapshot>(path, &ref_of(mission), &records);
    let folder = crate::drives::Folder::new();
    crate::drives::fill(&folder.path, &[("findings/one.md", b"# One\n")]);
    store
        .save_drive(id, &folder.path, Role::Coder, None, "first")
        .unwrap();
    let content = minifactory_store::layout::content_ref(id);
    git(
        path,
        &[
            "push",
            "-q",
            "origin",
            "refs/minifactory/*:refs/minifactory/*",
            &format!("^{content}"),
        ],
    );
    id
}

fn target(path: &Path, reference: &str) -> Option<String> {
    let out = git(path, &["for-each-ref", "--format=%(objectname)", reference]);
    (!out.is_empty()).then_some(out)
}

/// Pushes the clone of `pair` on another thread, cleans DRV-0001 with the authority once
/// `marker` exists, and checks the authority after the push returned, whatever it
/// returned: the drive's clean is there, its content is not. Returns what it returned.
fn clean_during_push(
    pair: &Pair,
    id: minifactory_model::DriveId,
    marker: &Path,
) -> Result<(), StoreError> {
    let clone = pair.clone.clone();
    let pushing = thread::spawn(move || Store::open(&clone).unwrap().push("origin"));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !marker.exists() && std::time::Instant::now() < deadline {
        thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(marker.exists(), "the push never reached the authority");
    let a = Store::open(&pair.clone).unwrap();
    a.clean_drive(
        id,
        minifactory_model::Timestamp::from_unix_seconds(500),
        Some("origin"),
        HUMAN_ACTOR,
    )
    .unwrap();
    assert!(!pushing.is_finished(), "the push ended before the clean");
    let pushed = pushing.join().unwrap();
    let content = minifactory_store::layout::content_ref(id);
    assert_eq!(target(&pair.clone, &content), None);
    assert_eq!(
        target(&pair.authority, &ref_of(id)),
        target(&pair.clone, &ref_of(id)),
        "the clean is not on the authority ({pushed:?})"
    );
    assert_eq!(
        target(&pair.authority, &content),
        None,
        "cleaned content on the authority ({pushed:?})"
    );
    pushed
}

fn executable(path: &Path, text: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn a_clean_while_the_authority_receives_a_push_leaves_no_content_there() {
    let pair = Pair::new();
    let id = done_drive_with_content_not_pushed(&pair.clone);
    // The first push to reach the authority waits 3 s once it has its commands.
    let marker = pair.authority.join("first-push");
    executable(
        &pair.authority.join("hooks").join("pre-receive"),
        &format!(
            "#!/bin/sh\ncat >/dev/null\nif [ ! -e '{m}' ]; then touch '{m}'; sleep 3; fi\n",
            m = marker.display()
        ),
    );
    // Whatever the push returned: the authority is what is judged.
    let _pushed = clean_during_push(&pair, id, &marker);
}

#[test]
fn a_clean_before_the_authority_answers_a_push_leaves_no_content_there() {
    let pair = Pair::new();
    let id = done_drive_with_content_not_pushed(&pair.clone);
    // The first push waits 3 s before the authority advertises its refs.
    let marker = pair.authority.join("first-push");
    git(
        &pair.clone,
        &[
            "config",
            "remote.origin.receivepack",
            &format!(
                "if [ ! -e '{m}' ]; then touch '{m}'; sleep 3; fi; git-receive-pack",
                m = marker.display()
            ),
        ],
    );
    // Whatever the push returned: the authority is what is judged.
    let _pushed = clean_during_push(&pair, id, &marker);
}

#[test]
fn a_clean_after_a_push_landed_and_before_it_returns_is_not_undone_nor_repeated() {
    let pair = Pair::new();
    let id = done_drive_with_content_not_pushed(&pair.clone);
    // The first push has landed when its post-receive hook runs, and the pusher waits
    // for that hook: 3 s in which the content is on the authority.
    let marker = pair.authority.join("first-push");
    executable(
        &pair.authority.join("hooks").join("post-receive"),
        &format!(
            "#!/bin/sh\ncat >/dev/null\nif [ ! -e '{m}' ]; then touch '{m}'; sleep 3; fi\n",
            m = marker.display()
        ),
    );
    // The clean deleted the content there itself; the push finds nothing left to do.
    clean_during_push(&pair, id, &marker).unwrap();
}

// MIS-0033 milestone 1: every push removes the cleaned content from the authority,
// whatever put it there.

/// The ref updates of the authority's `pre-receive` hook as one sentence a test can
/// compare: it refuses every push while `<authority>/refuse-all` exists.
fn refusing_authority(path: &Path) -> PathBuf {
    let flag = path.join("refuse-all");
    executable(
        &path.join("hooks").join("pre-receive"),
        &format!(
            "#!/bin/sh\ncat >/dev/null\nif [ -e '{f}' ]; then echo refused by a test >&2; exit 1; fi\n",
            f = flag.display()
        ),
    );
    flag
}

#[test]
fn a_push_deletes_content_put_on_the_authority_behind_the_stores_back() {
    let pair = Pair::new();
    let id = done_drive_with_content_not_pushed(&pair.clone);
    let a = Store::open(&pair.clone).unwrap();
    let content = minifactory_store::layout::content_ref(id);
    let head = a
        .clean_drive(id, at(500), None, HUMAN_ACTOR)
        .unwrap()
        .expect("the drive was saved");
    // A push of the old content that `run` abandoned at its exit, landing late.
    git(
        &pair.clone,
        &["push", "-q", "origin", &format!("{head}:{content}")],
    );
    assert_eq!(target(&pair.authority, &content), Some(head.to_string()));

    a.push("origin").unwrap();

    assert_eq!(target(&pair.authority, &content), None);
    assert_eq!(
        target(&pair.authority, &ref_of(id)),
        target(&pair.clone, &ref_of(id)),
        "the clean's event is on the authority"
    );
}

#[test]
fn a_deletion_that_failed_once_is_done_by_the_next_push_with_nothing_new() {
    let pair = Pair::new();
    let id = done_drive_with_content_not_pushed(&pair.clone);
    let a = Store::open(&pair.clone).unwrap();
    let content = minifactory_store::layout::content_ref(id);
    let head = a
        .clean_drive(id, at(500), None, HUMAN_ACTOR)
        .unwrap()
        .unwrap();
    git(
        &pair.clone,
        &["push", "-q", "origin", &format!("{head}:{content}")],
    );
    // The authority takes the event but refuses the deletion of the content.
    executable(
        &pair.authority.join("hooks").join("update"),
        &format!(
            "#!/bin/sh\nif [ \"$1\" = \"{content}\" ]; then echo refused by a test >&2; exit 1; fi\n"
        ),
    );

    let err = a.push("origin").unwrap_err();
    assert!(matches!(&err, StoreError::Rejected { .. }), "{err}");
    assert_eq!(target(&pair.authority, &content), Some(head.to_string()));
    assert_eq!(
        target(&pair.authority, &ref_of(id)),
        target(&pair.clone, &ref_of(id))
    );

    // The authority takes it now, and there is nothing new to send.
    std::fs::remove_file(pair.authority.join("hooks").join("update")).unwrap();
    a.push("origin").unwrap();
    assert_eq!(target(&pair.authority, &content), None);
}

#[test]
fn a_push_keeps_the_content_of_a_drive_that_is_not_cleaned() {
    let pair = Pair::new();
    let id = done_drive_with_content_not_pushed(&pair.clone);
    let a = Store::open(&pair.clone).unwrap();
    let content = minifactory_store::layout::content_ref(id);
    a.push("origin").unwrap();
    let head = target(&pair.clone, &content).unwrap();
    assert_eq!(target(&pair.authority, &content), Some(head.clone()));

    a.push("origin").unwrap();

    assert_eq!(target(&pair.authority, &content), Some(head));
}

#[test]
fn a_push_and_a_deletion_that_both_fail_report_the_push_first_and_the_deletion_after() {
    let pair = Pair::new();
    let id = done_drive_with_content_not_pushed(&pair.clone);
    let a = Store::open(&pair.clone).unwrap();
    let content = minifactory_store::layout::content_ref(id);
    let head = a
        .clean_drive(id, at(500), None, HUMAN_ACTOR)
        .unwrap()
        .unwrap();
    git(
        &pair.clone,
        &["push", "-q", "origin", &format!("{head}:{content}")],
    );
    let flag = refusing_authority(&pair.authority);
    std::fs::write(&flag, "").unwrap();

    let err = a.push("origin").unwrap_err();

    let StoreError::Rejected { command, reason } = &err else {
        panic!("expected a refusal, got {err:?}");
    };
    assert_eq!(*command, "push");
    // git's stderr carries no ref names, so the order is judged on the sentence: the
    // push's own failure, then the added reason of the deletion.
    let (pushed, deleted) = reason
        .split_once("; the deletion of cleaned content on the authority also failed: ")
        .unwrap_or_else(|| panic!("the deletion's reason is not added: {reason}"));
    assert!(pushed.contains("failed to push"), "{reason}");
    assert!(deleted.contains("failed to push"), "{reason}");
    assert_eq!(target(&pair.authority, &content), Some(head.to_string()));
}

// MIS-0045 milestone 1: a refused push keeps its cause, and an empty push still reaches
// the remote.

/// What a reason must not hold: git's advice, and a line break.
fn one_line_without_advice(reason: &str) {
    assert!(!reason.contains("hint:"), "{reason}");
    assert!(!reason.contains('\n'), "{reason}");
}

#[test]
fn a_push_refused_by_a_hook_keeps_the_hooks_line_and_the_ref() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    created(&store, &pair.clone);
    executable(
        &pair.authority.join("hooks").join("pre-receive"),
        "#!/bin/sh\ncat >/dev/null\necho 'policy: refs are frozen' >&2\nexit 1\n",
    );

    let err = store.push("origin").unwrap_err();

    let StoreError::Rejected { command, reason } = &err else {
        panic!("expected a refusal, got {err:?}");
    };
    assert_eq!(*command, "push");
    assert!(reason.contains("policy: refs are frozen"), "{reason}");
    assert!(reason.contains(&ref_of(mis(1))), "{reason}");
    assert!(reason.contains("remote rejected"), "{reason}");
    one_line_without_advice(reason);
    assert_eq!(refs_of(&pair.authority), []);
}

#[test]
fn a_push_over_a_stale_head_names_the_ref_and_says_rejected() {
    let authority = Authority::new();
    let a = open(&authority.a);
    let b = open(&authority.b);
    let head = created(&a, &authority.a);
    a.sync("origin").unwrap();
    b.sync("origin").unwrap();
    start(&a, &authority.a, head).unwrap();
    a.sync("origin").unwrap();
    start(&b, &authority.b, head).unwrap();

    let err = b.push("origin").unwrap_err();

    let StoreError::Rejected { reason, .. } = &err else {
        panic!("expected a refusal, got {err:?}");
    };
    assert!(reason.contains(&ref_of(mil(1))), "{reason}");
    assert!(reason.contains("rejected"), "{reason}");
    one_line_without_advice(reason);
}

#[test]
fn a_push_with_nothing_to_send_still_reaches_the_remote() {
    let repo = Repo::new();
    let store = repo.store();
    let err = store.push("nowhere").unwrap_err();
    assert!(matches!(&err, StoreError::Rejected { .. }), "{err}");
    one_line_without_advice(&err.to_string());

    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("ran");
    let remote = format!("--upload-pack=touch {}", marker.display());
    let err = store.push(&remote).unwrap_err();
    assert!(matches!(&err, StoreError::Rejected { .. }), "{err}");
    assert!(!marker.exists(), "the push ran the command");
}

// MIS-0045 milestone 2: a push never sends from an unreadable ref.

/// A loose ref under `refs/minifactory/` whose file is not an object id, in the clone at
/// `path`. Git's pattern push turns such a ref into a deletion on the authority.
fn broken_ref(path: &Path, name: &str) {
    let file = path.join(".git").join(name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, "this is not an object id\n").unwrap();
}

/// Where the authority and the clone `pair.clone` stand when MIL-0001 is local and a
/// ref named `name` is broken here: pushed first when `authority_holds_it`, so that the
/// authority holds a ref of that name while the clone cannot read its own.
fn with_a_broken_ref(pair: &Pair, name: &str, authority_holds_it: bool) -> Store {
    let store = open(&pair.clone);
    let head = created(&store, &pair.clone);
    if authority_holds_it {
        git(
            &pair.clone,
            &["push", "-q", "origin", &format!("{head}:{name}")],
        );
    }
    broken_ref(&pair.clone, name);
    store
}

#[test]
fn a_push_from_an_unreadable_ref_fails_before_sending_and_names_it() {
    let name = ref_of(mis(7));
    for authority_holds_it in [true, false] {
        let pair = Pair::new();
        let store = with_a_broken_ref(&pair, &name, authority_holds_it);
        let before = refs_of(&pair.authority);
        assert_eq!(before.len(), usize::from(authority_holds_it));

        let err = store.push("origin").unwrap_err();

        assert!(
            err.to_string().contains(&name),
            "holds={authority_holds_it}: {err}"
        );
        assert_eq!(refs_of(&pair.authority), before, "{authority_holds_it}");
    }
}

#[test]
fn a_sync_from_an_unreadable_ref_fails_before_sending_and_names_it() {
    let name = ref_of(mis(7));
    for authority_holds_it in [true, false] {
        let pair = Pair::new();
        let store = with_a_broken_ref(&pair, &name, authority_holds_it);
        let before = refs_of(&pair.authority);

        let err = store.sync("origin").unwrap_err();

        assert!(
            err.to_string().contains(&name),
            "holds={authority_holds_it}: {err}"
        );
        assert_eq!(refs_of(&pair.authority), before, "{authority_holds_it}");
        // Nothing is half done: `exchange` reports the same failure.
        let err = store.exchange("origin").unwrap_err();
        assert!(err.to_string().contains(&name), "{err}");
    }
}

// MIS-0095 milestone 2 (NB-0152): the content ref of a cleaned drive is not read.

/// DRV-0001 of a done mission, saved, with a broken loose file at its content ref, and
/// cleaned first when `cleaned`. Returns the drive and the content ref's file.
fn drive_with_a_broken_content_ref(
    pair: &Pair,
    cleaned: bool,
) -> (Store, minifactory_model::DriveId) {
    let (id, _, _folder) =
        crate::clean::saved_mission_drive_at(&pair.clone, 1, minifactory_model::MissionState::Done);
    let store = open(&pair.clone);
    if cleaned {
        store.clean_drive(id, at(500), None, HUMAN_ACTOR).unwrap();
    }
    broken_ref(&pair.clone, &minifactory_store::layout::content_ref(id));
    (store, id)
}

#[test]
fn a_broken_content_ref_of_a_cleaned_drive_blocks_neither_push_nor_sync() {
    let reference = |id| minifactory_store::layout::content_ref(id);
    for sync in [false, true] {
        let pair = Pair::new();
        let (store, id) = drive_with_a_broken_content_ref(&pair, true);
        let file = pair.clone.join(".git").join(reference(id));
        let result = if sync {
            store.sync("origin").map(|_| ())
        } else {
            store.push("origin")
        };
        assert!(result.is_ok(), "sync={sync}: {result:?}");
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "this is not an object id\n",
            "sync={sync}: left as it is"
        );
        let held = refs_of(&pair.authority);
        assert!(held.iter().any(|(name, _)| *name == ref_of(id)), "{held:?}");
        assert!(
            !held.iter().any(|(name, _)| *name == reference(id)),
            "sync={sync}: {held:?}"
        );
    }
}

#[test]
fn a_broken_content_ref_of_a_drive_that_is_not_cleaned_still_blocks_both() {
    for sync in [false, true] {
        let pair = Pair::new();
        let (store, id) = drive_with_a_broken_content_ref(&pair, false);
        let name = minifactory_store::layout::content_ref(id);
        let err = if sync {
            store.sync("origin").unwrap_err()
        } else {
            store.push("origin").unwrap_err()
        };
        assert!(err.to_string().contains(&name), "sync={sync}: {err}");
        assert_eq!(refs_of(&pair.authority), [], "sync={sync}");
    }
}

// MIS-0045 milestone 4: what the last fetch recorded of the authority.

fn qst(n: u32) -> minifactory_model::QuestionId {
    minifactory_model::QuestionId::new(n)
}

/// QST-0001, asked and answered `text`, written in the clone at `path` with plumbing.
fn answered_question(path: &Path, text: &str) -> Head {
    use minifactory_model::{Question, QuestionEvent, Role, SessionId};
    let asked = Question::ask(
        qst(1),
        mis(1),
        SessionId::new(2),
        Role::Coder,
        "Keep the old flag?",
        vec!["yes".to_owned(), "no".to_owned()],
        at(1_000_000),
    )
    .unwrap();
    write_history_at::<Question>(
        path,
        &ref_of(qst(1)),
        &[
            Record::Created(asked),
            Record::Event(QuestionEvent::Answered {
                at: at(1_000_100),
                text: text.to_owned(),
            }),
        ],
    );
    Store::open(path).unwrap().head(qst(1)).unwrap().unwrap()
}

#[test]
fn read_tracked_returns_what_the_last_fetch_recorded_of_the_authority() {
    use minifactory_model::Question;
    let authority = Authority::new();
    let a = open(&authority.a);
    let b = open(&authority.b);
    let theirs = answered_question(&authority.a, "yes");
    a.sync("origin").unwrap();
    // Nothing fetched yet: nothing is recorded.
    assert_eq!(b.read_tracked::<Question>("origin", qst(1)).unwrap(), None);

    b.fetch("origin").unwrap();
    let tracked = b
        .read_tracked::<Question>("origin", qst(1))
        .unwrap()
        .expect("the fetch recorded QST-0001");
    assert_eq!(tracked.head, theirs);
    assert_eq!(tracked.snapshot.answer.unwrap().text, "yes");
    // An id the fetch did not record, and a remote it did not fetch from.
    assert_eq!(b.read_tracked::<Question>("origin", qst(2)).unwrap(), None);
    assert_eq!(
        b.read_tracked::<Question>("elsewhere", qst(1)).unwrap(),
        None
    );
}

#[test]
fn read_tracked_is_the_authoritys_while_the_local_ref_diverged() {
    use minifactory_model::Question;
    let authority = Authority::new();
    let a = open(&authority.a);
    let b = open(&authority.b);
    answered_question(&authority.a, "yes");
    a.sync("origin").unwrap();
    answered_question(&authority.b, "no");

    let fetched = b.fetch("origin").unwrap();

    assert_eq!(fetched.diverged, [ref_of(qst(1))]);
    let here = b.read::<Question>(qst(1)).unwrap().unwrap();
    let there = b
        .read_tracked::<Question>("origin", qst(1))
        .unwrap()
        .unwrap();
    assert_eq!(here.snapshot.answer.unwrap().text, "no");
    assert_eq!(there.snapshot.answer.unwrap().text, "yes");
}

// MIS-0048 milestone 1: a push of one entity's ref.

fn ses(n: u32) -> minifactory_model::SessionId {
    minifactory_model::SessionId::new(n)
}

fn dec(n: u32) -> minifactory_model::DecisionId {
    minifactory_model::DecisionId::new(n)
}

/// SES-0001 written in the clone at `path` with plumbing, and its head.
fn session_written(path: &Path) -> Head {
    use minifactory_model::{Role, Session};
    let started = Session::start(ses(1), mis(1), Role::Coder, "laptop", at(1_000_000), 300);
    write_history_at::<Session>(path, &ref_of(ses(1)), &[Record::Created(started.unwrap())]);
    Store::open(path).unwrap().head(ses(1)).unwrap().unwrap()
}

/// DEC-0001, written in the clone at `path` with plumbing.
fn decision_written(path: &Path, n: u32) {
    write_history_at::<minifactory_model::Decision>(path, &ref_of(dec(n)), &decision_history(n));
}

#[test]
fn push_one_sends_the_session_ref_and_no_other() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    let head = session_written(&pair.clone);
    created(&store, &pair.clone);
    decision_written(&pair.clone, 1);

    store.push_one("origin", ses(1)).unwrap();

    assert_eq!(
        refs_of(&pair.authority),
        [(ref_of(ses(1)), head.to_string())],
        "the session ref alone, and not a decision or a mission never pushed"
    );
}

#[test]
fn push_one_succeeds_while_another_ref_diverged() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    decision_written(&pair.clone, 1);
    git(&pair.clone, &["push", "-q", "origin", &ref_of(dec(1))]);
    // The authority's DEC-0001 moves to a history this clone does not hold.
    let other = write_commit_at(
        &pair.authority,
        &ref_of(dec(1)),
        None,
        "{}",
        "{}",
        "written on the authority",
    );
    let head = session_written(&pair.clone);
    assert!(store.push("origin").is_err(), "the full push is refused");

    store.push_one("origin", ses(1)).unwrap();

    let held = refs_of(&pair.authority);
    assert!(held.contains(&(ref_of(dec(1)), other)), "{held:?}");
    assert!(
        held.contains(&(ref_of(ses(1)), head.to_string())),
        "{held:?}"
    );
}

#[test]
fn push_one_moves_the_session_ref_forward_after_a_heartbeat() {
    use minifactory_model::{Session, SessionEvent};
    let pair = Pair::new();
    let store = open(&pair.clone);
    session_written(&pair.clone);
    decision_written(&pair.clone, 1);
    store.push("origin").unwrap();
    write_commit_at(
        &pair.authority,
        &ref_of(dec(1)),
        None,
        "{}",
        "{}",
        "written on the authority",
    );
    let head = store.head(ses(1)).unwrap().unwrap();
    let moved = store
        .append::<Session>(
            ses(1),
            Some(head),
            &Record::Event(SessionEvent::Heartbeat { at: at(1_000_300) }),
            HUMAN_ACTOR,
        )
        .unwrap();

    store.push_one("origin", ses(1)).unwrap();

    assert_eq!(
        target(&pair.authority, &ref_of(ses(1))),
        Some(moved.to_string())
    );
}

#[test]
fn push_one_deletes_nothing_on_the_authority() {
    let pair = Pair::new();
    let other = pair.second_clone();
    decision_written(&other, 9);
    git(&other, &["push", "-q", "origin", &ref_of(dec(9))]);
    let store = open(&pair.clone);
    session_written(&pair.clone);
    let before = refs_of(&pair.authority);
    assert_eq!(before.len(), 1);

    store.push_one("origin", ses(1)).unwrap();

    let held = refs_of(&pair.authority);
    assert_eq!(held.len(), 2, "{held:?}");
    assert!(held.contains(&before[0]), "{held:?}");
}

#[test]
fn push_one_of_a_ref_behind_the_authoritys_is_rejected_and_names_it() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    session_written(&pair.clone);
    // The authority holds a session SES-0001 this clone's does not lead to.
    let other = write_commit_at(
        &pair.authority,
        &ref_of(ses(1)),
        None,
        "{}",
        "{}",
        "written on the authority",
    );
    let before = refs_of(&pair.authority);

    let err = store.push_one("origin", ses(1)).unwrap_err();

    let StoreError::Rejected { command, reason } = &err else {
        panic!("expected a refusal, got {err:?}");
    };
    assert_eq!(*command, "push");
    assert!(reason.contains(&ref_of(ses(1))), "{reason}");
    assert!(reason.contains("rejected"), "{reason}");
    one_line_without_advice(reason);
    assert_eq!(refs_of(&pair.authority), before);
    assert_eq!(target(&pair.authority, &ref_of(ses(1))), Some(other));
}

#[test]
fn push_one_of_a_missing_ref_runs_no_git() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    decision_written(&pair.clone, 1);
    // Were git run against "nowhere", the error would be a refusal, not `Missing`.
    let err = store.push_one("nowhere", ses(1)).unwrap_err();
    assert!(
        matches!(&err, StoreError::Missing { reference } if *reference == ref_of(ses(1))),
        "{err:?}"
    );
    let err = store.push_one("origin", ses(1)).unwrap_err();
    assert!(
        matches!(&err, StoreError::Missing { reference } if *reference == ref_of(ses(1))),
        "{err:?}"
    );
    assert_eq!(refs_of(&pair.authority), []);
}

#[test]
fn push_one_of_an_unreadable_ref_fails_naming_it_and_runs_no_git() {
    let name = ref_of(ses(1));
    for authority_holds_it in [true, false] {
        let pair = Pair::new();
        let store = with_a_broken_ref(&pair, &name, authority_holds_it);
        let before = refs_of(&pair.authority);

        // Git would delete the ref on the authority, or fail on "nowhere" with a refusal.
        for remote in ["origin", "nowhere"] {
            let err = store.push_one(remote, ses(1)).unwrap_err();
            assert!(
                !matches!(&err, StoreError::Rejected { .. }),
                "holds={authority_holds_it} {remote}: git ran: {err}"
            );
            assert!(
                err.to_string().contains(&name),
                "holds={authority_holds_it} {remote}: {err}"
            );
        }
        assert_eq!(refs_of(&pair.authority), before, "{authority_holds_it}");
    }
}

#[test]
fn push_one_to_a_remote_named_like_an_option_runs_nothing() {
    let repo = Repo::new();
    let store = repo.store();
    session_written(&repo.path);
    let dir = tempfile::tempdir().unwrap();
    for (n, option) in ["--upload-pack", "--receive-pack", "--exec"]
        .into_iter()
        .enumerate()
    {
        let marker = dir.path().join(format!("ran-{n}"));
        let remote = format!("{option}=touch {}", marker.display());
        let err = store.push_one(&remote, ses(1)).unwrap_err();
        assert!(
            matches!(&err, StoreError::Rejected { .. }),
            "{remote}: {err}"
        );
        assert!(!marker.exists(), "{remote} ran the command");
    }
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn a_write_does_not_wait_for_a_push_of_one_ref_in_progress() {
    let authority = Authority::new();
    let a = open(&authority.a);
    session_written(&authority.a);
    let started = slow_receive(&authority.a);
    let clone = authority.a.clone();
    let pushing = thread::spawn(move || Store::open(&clone).unwrap().push_one("origin", ses(1)));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !started.exists() && std::time::Instant::now() < deadline {
        thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(started.exists(), "the push never reached the authority");
    let before = std::time::Instant::now();
    let writer = a.writer().unwrap();
    assert_eq!(writer.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(1));
    drop(writer);
    assert!(!pushing.is_finished(), "the push ended first");
    assert!(before.elapsed() < std::time::Duration::from_secs(1));
    pushing.join().unwrap().unwrap();
}

// MIS-0056 milestone 1: a relative authority URL is read against the main root.

/// Serialises the tests that change the process's working directory.
static CWD: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Puts the process's working directory back when dropped, panic included: a test
/// that fails inside a directory it then deletes would break every test after it.
struct Back(PathBuf);

impl Back {
    fn into(dir: &Path) -> Self {
        let before = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir).unwrap();
        Self(before)
    }
}

impl Drop for Back {
    fn drop(&mut self) {
        // A drop cannot fail the test; the next test that needs the directory will.
        if let Err(err) = std::env::set_current_dir(&self.0) {
            eprintln!("cannot go back to {}: {err}", self.0.display());
        }
    }
}

/// Where a store for the relative-URL tests is opened or run from.
#[derive(Clone, Copy, Debug)]
enum Place {
    MainRoot,
    Subdirectory,
    MissionWorktree,
}

/// The authority's remote in clone A set to the literal `../authority.git`, which names
/// the authority only from the main root of A.
fn relative(authority: &Authority) {
    git(
        &authority.a,
        &["remote", "set-url", "origin", "../authority.git"],
    );
}

/// Runs `check` with a store for `place` in clone A, and the process's working
/// directory there for a subdirectory, where git would otherwise read the URL.
fn at_place(authority: &Authority, place: Place, check: impl FnOnce(&Store)) {
    let _serial = CWD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    created(&open(&authority.a), &authority.a);
    git(
        &authority.a,
        &["commit", "-q", "--allow-empty", "-m", "base"],
    );
    relative(authority);
    let store = open(&authority.a);
    match place {
        Place::MainRoot => check(&store),
        Place::Subdirectory => {
            let sub = authority.a.join("sub");
            std::fs::create_dir(&sub).unwrap();
            let _back = Back::into(&sub);
            check(&store);
        }
        Place::MissionWorktree => {
            let added = store.add_mission_worktree(mis(1)).unwrap();
            let _back = Back::into(&added.path);
            check(&open(&added.path));
        }
    }
}

fn relative_url_pushes(place: Place) {
    let authority = Authority::new();
    at_place(&authority, place, |store| {
        store.push("origin").unwrap();
        assert_eq!(
            authority.refs(),
            refs_of(&authority.a),
            "push from {place:?}"
        );
    });
    let authority = Authority::new();
    at_place(&authority, place, |store| {
        store.push_one("origin", mil(1)).unwrap();
        assert!(
            authority
                .refs()
                .iter()
                .any(|(name, _)| name == &ref_of(mil(1))),
            "push_one from {place:?}"
        );
    });
    let authority = Authority::new();
    at_place(&authority, place, |store| {
        store.sync("origin").unwrap();
        assert_eq!(
            authority.refs(),
            refs_of(&authority.a),
            "sync from {place:?}"
        );
    });
}

#[test]
fn a_relative_url_pushes_from_the_main_root() {
    relative_url_pushes(Place::MainRoot);
}

#[test]
fn a_relative_url_pushes_from_a_subdirectory() {
    relative_url_pushes(Place::Subdirectory);
}

#[test]
fn a_relative_url_pushes_from_a_mission_worktree() {
    relative_url_pushes(Place::MissionWorktree);
}

#[test]
fn a_relative_url_fetches_from_each_place() {
    for place in [Place::MainRoot, Place::Subdirectory, Place::MissionWorktree] {
        let authority = Authority::new();
        let b = open(&authority.b);
        created(&b, &authority.b);
        b.push("origin").unwrap();
        at_place(&authority, place, |store| {
            // `created` wrote the same refs here: drop them so the fetch has work.
            for (name, _) in refs_of(&authority.a) {
                git(&authority.a, &["update-ref", "-d", &name]);
            }
            store.fetch("origin").unwrap();
            assert_eq!(
                refs_of(&authority.a),
                refs_of(&authority.b),
                "fetch from {place:?}"
            );
        });
    }
}

// MIS-0090 milestone 1: `push_drive` sends a drive's ref and the drive counter, and
// nothing else.

fn drv(n: u32) -> minifactory_model::DriveId {
    minifactory_model::DriveId::new(n)
}

/// DRV-0001 created through the store of the clone at `path`, with its counter.
fn drive_created(store: &Store, n: u32) -> Head {
    use minifactory_model::{Drive, Layout, Scope};
    allocated_up_to(store, drv(n));
    store
        .append::<Drive>(
            drv(n),
            None,
            &Record::Created(Drive::new(drv(n), "project", Scope::Project, Layout::Free)),
            HUMAN_ACTOR,
        )
        .unwrap()
}

const DRIVE_COUNTER: &str = "refs/minifactory/counters/drives";

#[test]
fn push_drive_sends_the_drive_ref_and_the_counter_and_no_other() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    let head = drive_created(&store, 1);
    // A mission and a decision here, never pushed.
    created(&store, &pair.clone);
    decision_written(&pair.clone, 1);

    store.push_drive("origin", drv(1)).unwrap();

    let held = refs_of(&pair.authority);
    assert_eq!(
        held.iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        [DRIVE_COUNTER, ref_of(drv(1)).as_str()],
        "{held:?}"
    );
    assert_eq!(
        target(&pair.authority, &ref_of(drv(1))),
        Some(head.to_string())
    );
    assert_eq!(
        target(&pair.authority, DRIVE_COUNTER),
        target(&pair.clone, DRIVE_COUNTER)
    );
}

#[test]
fn push_drive_leaves_the_authoritys_other_refs_unchanged() {
    let pair = Pair::new();
    let other = pair.second_clone();
    decision_written(&other, 9);
    git(&other, &["push", "-q", "origin", &ref_of(dec(9))]);
    let store = open(&pair.clone);
    drive_created(&store, 1);
    let before = refs_of(&pair.authority);
    assert_eq!(before.len(), 1);

    store.push_drive("origin", drv(1)).unwrap();

    let held = refs_of(&pair.authority);
    assert_eq!(held.len(), 3, "{held:?}");
    assert!(held.contains(&before[0]), "{held:?}");
}

#[test]
fn push_drive_with_the_counter_moved_by_another_clone_fails_and_changes_nothing() {
    let pair = Pair::new();
    let other = open(&pair.second_clone());
    // Another clone created DRV-0001 and sent it first.
    drive_created(&other, 1);
    other.push_drive("origin", drv(1)).unwrap();
    // This clone, which never fetched, did the same under the same number.
    let store = open(&pair.clone);
    drive_created(&store, 1);
    let before = refs_of(&pair.authority);

    let err = store.push_drive("origin", drv(1)).unwrap_err();

    assert!(matches!(err, StoreError::Rejected { .. }), "{err:?}");
    assert_eq!(refs_of(&pair.authority), before);
}

#[test]
fn push_drive_of_a_drive_this_clone_lacks_runs_no_git() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    let err = store.push_drive("nowhere", drv(1)).unwrap_err();
    assert!(
        matches!(&err, StoreError::Missing { reference } if *reference == ref_of(drv(1))),
        "{err:?}"
    );
}

#[test]
fn push_drive_succeeds_while_another_ref_diverged() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    decision_written(&pair.clone, 1);
    git(&pair.clone, &["push", "-q", "origin", &ref_of(dec(1))]);
    write_commit_at(
        &pair.authority,
        &ref_of(dec(1)),
        None,
        "{}",
        "{}",
        "written on the authority",
    );
    drive_created(&store, 1);
    assert!(store.push("origin").is_err(), "the full push is refused");

    store.push_drive("origin", drv(1)).unwrap();

    assert!(target(&pair.authority, &ref_of(drv(1))).is_some());
}

// MIS-0122 milestone 1: which refs are unsent, kept exact by recording each successful
// push in the tracking refs.

/// The refs of the clone at `path` under `refs/minifactory/`, by name.
fn local_names(path: &Path) -> Vec<String> {
    refs_of(path).into_iter().map(|(name, _)| name).collect()
}

/// The tracking ref of `origin` for `reference`.
fn tracking_name(reference: &str) -> String {
    let suffix = reference.strip_prefix("refs/minifactory/").unwrap();
    format!("refs/remotes/origin/minifactory/{suffix}")
}

/// What the tracking ref of `origin` holds for `reference`, in the clone at `path`.
fn tracked(path: &Path, reference: &str) -> Option<String> {
    target(path, &tracking_name(reference))
}

/// MIS-0001, MIL-0001, SES-0001 with its log, DEC-0001 and DRV-0001 with its counter in
/// the clone at `path`.
fn many_refs(store: &Store, path: &Path) {
    use minifactory_model::{Role, Session};
    created(store, path);
    decision_written(path, 1);
    let started = Session::start(ses(1), mis(1), Role::Coder, "laptop", at(1_000_000), 300);
    write_history_at::<Session>(path, &ref_of(ses(1)), &[Record::Created(started.unwrap())]);
    store.write_log(ses(1), b"log", Role::Coder).unwrap();
    drive_created(store, 1);
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}

#[test]
fn unsent_lists_every_ref_of_a_clone_that_never_fetched() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    many_refs(&store, &pair.clone);

    let unsent = store.unsent("origin").unwrap();

    assert_eq!(unsent, sorted(local_names(&pair.clone)));
    assert!(unsent.len() >= 7, "{unsent:?}");
}

#[test]
fn unsent_is_empty_for_a_clone_with_no_ref() {
    let pair = Pair::new();
    assert_eq!(
        open(&pair.clone).unsent("origin").unwrap(),
        Vec::<String>::new()
    );
}

#[test]
fn unsent_is_empty_after_a_sync_and_names_only_a_write_after_it() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    let head = created(&store, &pair.clone);
    store.sync("origin").unwrap();
    assert_eq!(store.unsent("origin").unwrap(), Vec::<String>::new());

    start(&store, &pair.clone, head).unwrap();

    assert_eq!(store.unsent("origin").unwrap(), [ref_of(mil(1))]);
}

#[test]
fn unsent_is_empty_after_a_sync_that_found_nothing_new_to_send() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    created(&store, &pair.clone);
    store.sync("origin").unwrap();
    store.sync("origin").unwrap();
    assert_eq!(store.unsent("origin").unwrap(), Vec::<String>::new());
}

#[test]
fn unsent_is_empty_after_a_fetch_that_moved_refs_forward() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    let head = created(&store, &pair.clone);
    store.sync("origin").unwrap();
    // The other clone moves MIL-0001 and sends it; this clone then fetches it.
    let other = pair.second_clone();
    let b = open(&other);
    b.sync("origin").unwrap();
    start(&b, &other, head).unwrap();
    b.sync("origin").unwrap();

    store.sync("origin").unwrap();

    assert_eq!(store.unsent("origin").unwrap(), Vec::<String>::new());
}

#[test]
fn unsent_leaves_out_what_push_one_sent() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    session_written(&pair.clone);
    created(&store, &pair.clone);

    store.push_one("origin", ses(1)).unwrap();

    let unsent = store.unsent("origin").unwrap();
    assert!(!unsent.contains(&ref_of(ses(1))), "{unsent:?}");
    assert_eq!(unsent, [ref_of(mil(1)), ref_of(mis(1))]);
}

#[test]
fn unsent_leaves_out_what_push_session_sent_the_log_included() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    many_refs(&store, &pair.clone);

    store.push_session("origin", ses(1)).unwrap();

    let unsent = store.unsent("origin").unwrap();
    for sent in [ref_of(ses(1)), minifactory_store::layout::log_ref(ses(1))] {
        assert!(!unsent.contains(&sent), "{sent} in {unsent:?}");
    }
    assert!(unsent.contains(&ref_of(mis(1))), "{unsent:?}");
    assert_eq!(unsent.len(), local_names(&pair.clone).len() - 2);
}

#[test]
fn unsent_leaves_out_what_push_drive_sent() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    many_refs(&store, &pair.clone);

    store.push_drive("origin", drv(1)).unwrap();

    let unsent = store.unsent("origin").unwrap();
    for sent in [ref_of(drv(1)), DRIVE_COUNTER.to_owned()] {
        assert!(!unsent.contains(&sent), "{sent} in {unsent:?}");
    }
    assert_eq!(unsent.len(), local_names(&pair.clone).len() - 2);
}

#[test]
fn unsent_is_empty_after_a_push_and_names_a_write_after_it() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    let head = created(&store, &pair.clone);
    decision_written(&pair.clone, 1);

    store.push("origin").unwrap();
    assert_eq!(store.unsent("origin").unwrap(), Vec::<String>::new());

    start(&store, &pair.clone, head).unwrap();
    assert_eq!(store.unsent("origin").unwrap(), [ref_of(mil(1))]);
}

#[test]
fn a_push_records_the_object_it_sent_in_the_tracking_ref() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    created(&store, &pair.clone);

    store.push("origin").unwrap();

    for (name, value) in refs_of(&pair.clone) {
        assert_eq!(tracked(&pair.clone, &name), Some(value), "{name}");
    }
}

#[test]
fn a_push_refused_by_the_authority_leaves_the_tracking_refs_as_they_were() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    let head = created(&store, &pair.clone);
    store.sync("origin").unwrap();
    let before = tracked(&pair.clone, &ref_of(mil(1)));
    start(&store, &pair.clone, head).unwrap();
    session_written(&pair.clone);
    let flag = refusing_authority(&pair.authority);
    std::fs::write(&flag, "").unwrap();

    store.push("origin").unwrap_err();
    store.push_one("origin", mil(1)).unwrap_err();
    store.push_session("origin", ses(1)).unwrap_err();
    store.sync("origin").unwrap_err();

    assert_eq!(tracked(&pair.clone, &ref_of(mil(1))), before);
    assert_eq!(tracked(&pair.clone, &ref_of(ses(1))), None);
    assert_eq!(
        store.unsent("origin").unwrap(),
        [ref_of(mil(1)), ref_of(ses(1))]
    );
}

#[test]
fn a_push_that_the_authority_refuses_as_stale_leaves_the_tracking_refs_as_they_were() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    let head = created(&store, &pair.clone);
    store.sync("origin").unwrap();
    let other = pair.second_clone();
    let b = open(&other);
    b.sync("origin").unwrap();
    start(&b, &other, head).unwrap();
    b.sync("origin").unwrap();
    // This clone moves the same ref on the old head, so its push is refused.
    start(&store, &pair.clone, head).unwrap();
    let before = tracked(&pair.clone, &ref_of(mil(1)));

    store.push_one("origin", mil(1)).unwrap_err();

    assert_eq!(tracked(&pair.clone, &ref_of(mil(1))), before);
    assert_eq!(store.unsent("origin").unwrap(), [ref_of(mil(1))]);
}

#[test]
fn the_content_of_a_cleaned_drive_is_never_unsent() {
    let pair = Pair::new();
    let id = done_drive_with_content_not_pushed(&pair.clone);
    let store = open(&pair.clone);
    let content = minifactory_store::layout::content_ref(id);
    // Not cleaned yet: the content was never sent, so it is unsent.
    assert!(store.unsent("origin").unwrap().contains(&content));

    let head = store
        .clean_drive(id, at(500), None, HUMAN_ACTOR)
        .unwrap()
        .expect("the drive was saved");
    // The clean deleted the content here; a copy that comes back, as from a clone that
    // saved it before the clean, is still never sent.
    git(&pair.clone, &["update-ref", &content, &head.to_string()]);

    let unsent = store.unsent("origin").unwrap();
    assert!(!unsent.contains(&content), "{unsent:?}");
    assert!(unsent.contains(&ref_of(id)), "{unsent:?}");
    assert!(target(&pair.clone, &content).is_some(), "still held here");
}

#[test]
fn a_push_that_deletes_cleaned_content_deletes_its_tracking_ref() {
    let pair = Pair::new();
    let id = done_drive_with_content_not_pushed(&pair.clone);
    let store = open(&pair.clone);
    let content = minifactory_store::layout::content_ref(id);
    let head = store
        .clean_drive(id, at(500), None, HUMAN_ACTOR)
        .unwrap()
        .expect("the drive was saved");
    git(
        &pair.clone,
        &["push", "-q", "origin", &format!("{head}:{content}")],
    );
    git(
        &pair.clone,
        &["update-ref", &tracking_name(&content), &head.to_string()],
    );
    assert!(tracked(&pair.clone, &content).is_some());

    store.push("origin").unwrap();

    assert_eq!(target(&pair.authority, &content), None);
    assert_eq!(tracked(&pair.clone, &content), None);
}

// MIS-0122 milestone 1: whether `info/exclude` holds the line `exclude_local_dir` writes.

#[test]
fn excludes_local_dir_is_false_in_a_new_repository_and_true_after_the_exclusion() {
    let pair = Pair::new();
    let store = open(&pair.clone);
    let file = pair.clone.join(".git/info/exclude");
    let before = std::fs::read_to_string(&file).unwrap_or_default();

    assert!(!store.excludes_local_dir().unwrap());
    assert_eq!(std::fs::read_to_string(&file).unwrap_or_default(), before);

    assert!(store.exclude_local_dir().unwrap());
    assert!(store.excludes_local_dir().unwrap());
}
