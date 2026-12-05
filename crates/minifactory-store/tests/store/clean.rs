//! MIS-0018: a human cleans the content of a finished mission's drive (DEC-0014). The
//! drive's ref keeps its history and gains `Cleaned`; its content ref is deleted, here
//! and on the authority, and nothing of it is saved, restored or read again.

use std::path::Path;

use minifactory_model::drive::CleanRefusal;
use minifactory_model::{
    Drive, DriveEvent, DriveId, Layout, Lifetime, MissionEvent, MissionId, MissionSnapshot,
    MissionState, Resolution, Role, Scope, Snapshot, Timestamp, Verdict,
};
use minifactory_store::layout::{content_ref, ref_of};
use minifactory_store::{Head, Record, RecordOf, Store, StoreError};

use crate::common::*;
use crate::drives::{Folder, HUMAN, count_commits, create_drive, drv, fill};

const ALL_STATES: [MissionState; 8] = [
    MissionState::Draft,
    MissionState::Ready,
    MissionState::Running,
    MissionState::Review,
    MissionState::Done,
    MissionState::Problem,
    MissionState::Abandoned,
    MissionState::Held,
];

const UNFINISHED: [MissionState; 6] = [
    MissionState::Draft,
    MissionState::Ready,
    MissionState::Running,
    MissionState::Review,
    MissionState::Problem,
    MissionState::Held,
];

/// The events that take a new mission to `state`.
fn events_to(mission: MissionId, state: MissionState) -> Vec<MissionEvent> {
    let review = |events: &mut Vec<MissionEvent>, verdict| {
        events.push(MissionEvent::ReviewRequested { mission });
        events.push(MissionEvent::Verdict {
            mission,
            verdict,
            fixes: Vec::new(),
            findings: Vec::new(),
        });
    };
    let mut events = Vec::new();
    if state == MissionState::Draft {
        return events;
    }
    events.push(MissionEvent::Validated { mission });
    if state == MissionState::Ready {
        return events;
    }
    events.push(MissionEvent::Started { mission });
    match state {
        MissionState::Running => {}
        MissionState::Review => events.push(MissionEvent::ReviewRequested { mission }),
        MissionState::Done => review(&mut events, Verdict::Valid),
        MissionState::Problem | MissionState::Abandoned => {
            for _ in 0..=minifactory_model::MAX_FIX_ROUNDS {
                review(&mut events, Verdict::NotValid);
            }
            if state == MissionState::Abandoned {
                events.push(MissionEvent::Resolved {
                    mission,
                    resolution: Resolution::Abandoned,
                });
            }
        }
        // Held from running: the accepted risk is that its drive is not cleaned.
        MissionState::Held => events.push(MissionEvent::Held {
            mission,
            reason: "an agent ended without moving the mission".to_owned(),
            next: "minifactory mission release".to_owned(),
        }),
        MissionState::Draft | MissionState::Ready | MissionState::Checks | MissionState::Human => {
            unreachable!()
        }
    }
    events
}

/// Writes mission `n`, owning `drive` as its own, in `state`, with plumbing.
fn mission_owning(path: &Path, n: u32, drive: DriveId, state: MissionState) {
    let id = MissionId::new(n);
    let mut definition = minifactory_model::Mission::new(id, format!("mission {n}"));
    definition.drive = Some(drive);
    let mut records: Vec<RecordOf<MissionSnapshot>> = vec![Record::Created(definition)];
    records.extend(events_to(id, state).into_iter().map(Record::Event));
    let snapshot = write_history_at::<MissionSnapshot>(path, &ref_of(id), &records);
    assert_eq!(snapshot.state, state);
}

/// The mission drive DRV-000n of MIS-000n, in `state`, saved once from a folder.
pub(crate) fn saved_mission_drive(
    repo: &Repo,
    n: u32,
    state: MissionState,
) -> (DriveId, Head, Folder) {
    saved_mission_drive_at(&repo.path, n, state)
}

pub(crate) fn saved_mission_drive_at(
    path: &Path,
    n: u32,
    state: MissionState,
) -> (DriveId, Head, Folder) {
    let store = Store::open(path).unwrap();
    let id = drv(n);
    create_drive(&store, Drive::for_mission(id, MissionId::new(n)));
    mission_owning(path, n, id, state);
    let folder = Folder::new();
    fill(&folder.path, &[("findings/one.md", b"# One\n")]);
    let saved = store
        .save_drive(id, &folder.path, Role::Coder, None, "first")
        .unwrap();
    (id, saved.head, folder)
}

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

#[test]
fn a_done_missions_drive_is_cleaned_and_its_history_kept() {
    let repo = Repo::new();
    let (id, head, _folder) = saved_mission_drive(&repo, 1, MissionState::Done);
    let store = repo.store();
    let before = count_commits(&repo.path, &ref_of(id));

    let deleted = store.clean_drive(id, at(500), None, HUMAN_ACTOR).unwrap();

    assert_eq!(deleted, Some(head));
    assert_eq!(repo.ref_target(&content_ref(id)), None);
    assert_eq!(store.drive_head(id).unwrap(), None);
    // The drive ref keeps every commit it had and gains one: the clean.
    assert_eq!(count_commits(&repo.path, &ref_of(id)), before + 1);
    let history = store.history::<Drive>(id).unwrap();
    let records: Vec<_> = history.iter().collect();
    assert!(matches!(records.first(), Some(Record::Created(_))));
    assert_eq!(
        records.last(),
        Some(&&Record::Event(DriveEvent::Cleaned { at: at(500) }))
    );
    let drive = store.read::<Drive>(id).unwrap().unwrap().snapshot;
    assert_eq!(drive.cleaned, Some(at(500)));
    assert_eq!(store.verify::<Drive>(id).unwrap(), None);
}

#[test]
fn an_abandoned_missions_drive_is_cleaned() {
    let repo = Repo::new();
    let (id, head, _folder) = saved_mission_drive(&repo, 1, MissionState::Abandoned);
    let store = repo.store();
    assert_eq!(
        store.clean_drive(id, at(500), None, HUMAN_ACTOR).unwrap(),
        Some(head)
    );
    assert_eq!(repo.ref_target(&content_ref(id)), None);
    assert_eq!(
        store.read::<Drive>(id).unwrap().unwrap().snapshot.cleaned,
        Some(at(500))
    );
}

#[test]
fn a_drive_never_saved_is_cleaned_too() {
    let repo = Repo::new();
    let store = repo.store();
    create_drive(&store, Drive::for_mission(drv(1), MissionId::new(1)));
    mission_owning(&repo.path, 1, drv(1), MissionState::Done);
    assert_eq!(
        store
            .clean_drive(drv(1), at(500), None, HUMAN_ACTOR)
            .unwrap(),
        None
    );
    assert_eq!(
        store
            .read::<Drive>(drv(1))
            .unwrap()
            .unwrap()
            .snapshot
            .cleaned,
        Some(at(500))
    );
}

/// Asserts the clean of `id` is refused with `expected`, and that no ref moved.
fn refused(repo: &Repo, id: DriveId, expected: &CleanRefusal) {
    let store = repo.store();
    let before = repo.minifactory_refs();
    let err = store
        .clean_drive(id, at(900), None, HUMAN_ACTOR)
        .unwrap_err();
    match &err {
        StoreError::NotCleanable(refusal) => assert_eq!(refusal, expected),
        other => panic!("{id}: expected {expected:?}, got {other:?}"),
    }
    assert_eq!(repo.minifactory_refs(), before, "{id}: {err}");
}

#[test]
fn every_refused_clean_writes_nothing() {
    // A permanent drive, the notebook among them, owned or not.
    let repo = Repo::new();
    let store = repo.store();
    let notebook = Drive::new(drv(1), "notebook", Scope::Project, Layout::Free);
    create_drive(&store, notebook);
    refused(&repo, drv(1), &CleanRefusal::Permanent { drive: drv(1) });
    let mut declared = Drive::new(drv(2), "kept", Scope::Mission, Layout::Free);
    // Stored with a lifetime its scope does not give: a stored `permanent` is never cleaned.
    declared.lifetime = Lifetime::Permanent;
    declared.writers = vec![Role::Coder];
    create_drive(&store, declared);
    mission_owning(&repo.path, 2, drv(2), MissionState::Done);
    refused(&repo, drv(2), &CleanRefusal::Permanent { drive: drv(2) });

    // A mission drive no mission owns.
    create_drive(&store, Drive::for_mission(drv(3), MissionId::new(3)));
    refused(&repo, drv(3), &CleanRefusal::NoMission { drive: drv(3) });

    // A drive of a mission in each unfinished state, saved, so the content ref exists.
    for (offset, state) in UNFINISHED.into_iter().enumerate() {
        let repo = Repo::new();
        let n = u32::try_from(offset).unwrap() + 1;
        let (id, head, _folder) = saved_mission_drive(&repo, n, state);
        refused(
            &repo,
            id,
            &CleanRefusal::Unfinished {
                drive: id,
                mission: MissionId::new(n),
                state,
            },
        );
        assert_eq!(
            repo.ref_target(&content_ref(id)),
            Some(head.to_string()),
            "{state}"
        );
    }

    // A drive cleaned already: the second clean is told when.
    let repo = Repo::new();
    let (id, _, _folder) = saved_mission_drive(&repo, 1, MissionState::Done);
    repo.store()
        .clean_drive(id, at(500), None, HUMAN_ACTOR)
        .unwrap();
    refused(
        &repo,
        id,
        &CleanRefusal::Cleaned {
            drive: id,
            at: at(500),
        },
    );
}

#[test]
fn every_mission_state_but_done_and_abandoned_is_refused() {
    for state in ALL_STATES {
        let repo = Repo::new();
        let (id, _, _folder) = saved_mission_drive(&repo, 1, state);
        let cleaned = repo.store().clean_drive(id, at(500), None, HUMAN_ACTOR);
        match state {
            MissionState::Done | MissionState::Abandoned => {
                assert!(cleaned.is_ok(), "{state}: {cleaned:?}");
            }
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Problem
            | MissionState::Held => {
                assert!(
                    matches!(cleaned, Err(StoreError::NotCleanable(_))),
                    "{state}: {cleaned:?}"
                );
            }
        }
    }
}

/// Asserts `err` is the one line that says `id` was cleaned at `when`.
fn says_cleaned<T: std::fmt::Debug>(result: Result<T, StoreError>, id: DriveId, when: Timestamp) {
    match result {
        Err(StoreError::DriveCleaned { drive, at }) => {
            assert_eq!((drive, at), (id, when));
            let line = StoreError::DriveCleaned { drive, at }.to_string();
            assert!(line.contains(&id.to_string()), "{line}");
            assert!(line.contains("cleaned"), "{line}");
            assert!(!line.contains('\n'), "{line}");
        }
        other => panic!("expected {id} refused as cleaned, got {other:?}"),
    }
}

#[test]
fn save_restore_and_reading_a_save_refuse_a_cleaned_drive() {
    let repo = Repo::new();
    let (id, head, folder) = saved_mission_drive(&repo, 1, MissionState::Done);
    let store = repo.store();
    store.clean_drive(id, at(500), None, HUMAN_ACTOR).unwrap();
    let before = repo.minifactory_refs();

    // The folder still holds what was saved; a save from it, from the head it was
    // restored at or from nothing, is refused.
    for expected in [Some(head), None] {
        for role in [Role::Coder, HUMAN] {
            says_cleaned(
                store.save_drive(id, &folder.path, role, expected, "again"),
                id,
                at(500),
            );
        }
    }
    let destination = folder.sibling("restored");
    for role in [Role::Reviewer, HUMAN] {
        says_cleaned(
            store.restore_drive(id, &destination, role, false),
            id,
            at(500),
        );
    }
    assert!(!destination.exists());
    for save in [0, 1] {
        says_cleaned(store.drive_save_files(id, save, HUMAN), id, at(500));
    }
    assert_eq!(repo.minifactory_refs(), before);
}

/// A drive cleaned through the model's own `apply`, not through `clean_drive`: the
/// refusals of the store read the snapshot, whatever wrote it.
#[test]
fn a_drive_cleaned_by_its_event_alone_is_refused_too() {
    let repo = Repo::new();
    let (id, _, folder) = saved_mission_drive(&repo, 1, MissionState::Done);
    let store = repo.store();
    let head = store.head(id).unwrap().unwrap();
    let snapshot = store.read::<Drive>(id).unwrap().unwrap().snapshot;
    // The store's own `append` refuses `Cleaned` (`clean_drive` writes it), so this is a
    // history written with git, as `write_history_at` writes one.
    let cleaned = snapshot.apply(&DriveEvent::Cleaned { at: at(7) }).unwrap();
    write_commit_at(
        &repo.path,
        &ref_of(id),
        Some(&head.to_string()),
        &serde_json::to_string(&Record::<Drive, DriveEvent>::Event(DriveEvent::Cleaned {
            at: at(7),
        }))
        .unwrap(),
        &serde_json::to_string(&cleaned).unwrap(),
        "written by a test",
    );
    says_cleaned(
        store.save_drive(id, &folder.path, Role::Coder, None, "x"),
        id,
        at(7),
    );
}

// Milestone 3: the authority and the other clones.

/// An `update` hook on the bare authority at `path`: it logs each ref update as
/// `<ref> <new>` and refuses those whose ref is `refuse`, if any.
fn hook(path: &Path, refuse: Option<&str>) {
    let hooks = path.join("hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let log = path.join("updates.log");
    let refuse = refuse.map_or(String::new(), |reference| {
        format!("if [ \"$1\" = \"{reference}\" ]; then echo refused by a test >&2; exit 1; fi\n")
    });
    let script = hooks.join("update");
    std::fs::write(
        &script,
        format!("#!/bin/sh\n{refuse}echo \"$1 $3\" >> {}\n", log.display()),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// The ref updates the authority's hook logged, in order.
fn updates(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path.join("updates.log"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

const ZERO: &str = "0000000000000000000000000000000000000000";

/// Where `reference` points in the repository at `path`.
fn target(path: &Path, reference: &str) -> Option<String> {
    let out = git(path, &["for-each-ref", "--format=%(objectname)", reference]);
    (!out.is_empty()).then_some(out)
}

/// Clone A of `pair` holds MIS-0001, done, and its drive DRV-0001 saved once; both are
/// on the authority, and clone B fetched them, content included.
fn shared(pair: &Pair) -> (DriveId, Head, Folder, std::path::PathBuf) {
    let (id, head, folder) = saved_mission_drive_at(&pair.clone, 1, MissionState::Done);
    Store::open(&pair.clone).unwrap().push("origin").unwrap();
    let b = pair.second_clone();
    Store::open(&b).unwrap().fetch("origin").unwrap();
    assert_eq!(target(&b, &content_ref(id)), Some(head.to_string()));
    (id, head, folder, b)
}

#[test]
fn a_clean_with_an_authority_sends_the_event_then_deletes_the_content_there() {
    let pair = Pair::new();
    let (id, head, _folder, _b) = shared(&pair);
    assert_eq!(
        target(&pair.authority, &content_ref(id)),
        Some(head.to_string())
    );
    hook(&pair.authority, None);
    let a = Store::open(&pair.clone).unwrap();

    assert_eq!(
        a.clean_drive(id, at(500), Some("origin"), HUMAN_ACTOR)
            .unwrap(),
        Some(head)
    );

    let drive_ref = ref_of(id);
    let event = target(&pair.clone, &drive_ref).unwrap();
    assert_eq!(target(&pair.authority, &drive_ref), Some(event.clone()));
    assert_eq!(target(&pair.authority, &content_ref(id)), None);
    assert_eq!(target(&pair.clone, &content_ref(id)), None);
    // The event reached the authority in a push of its own, before the deletion.
    assert_eq!(
        updates(&pair.authority),
        [
            format!("{drive_ref} {event}"),
            format!("{} {ZERO}", content_ref(id))
        ]
    );
}

#[test]
fn a_refused_event_push_deletes_nothing_and_a_sync_finishes_the_clean() {
    let pair = Pair::new();
    let (id, head, _folder, _b) = shared(&pair);
    hook(&pair.authority, Some(&ref_of(id)));
    let a = Store::open(&pair.clone).unwrap();
    let authority_drive = target(&pair.authority, &ref_of(id));

    let err = a
        .clean_drive(id, at(500), Some("origin"), HUMAN_ACTOR)
        .unwrap_err();
    match &err {
        StoreError::CleanNotPushed { drive, sent, .. } => {
            assert_eq!((*drive, *sent), (id, false));
        }
        other => panic!("expected the event refused, got {other:?}"),
    }
    let line = err.to_string();
    assert!(line.contains("deleted nowhere"), "{line}");
    assert!(
        line.contains("DRV-0001") && line.contains("origin"),
        "{line}"
    );
    // Nothing deleted, here or on the authority; the authority's drive did not move.
    assert_eq!(
        target(&pair.clone, &content_ref(id)),
        Some(head.to_string())
    );
    assert_eq!(
        target(&pair.authority, &content_ref(id)),
        Some(head.to_string())
    );
    assert_eq!(target(&pair.authority, &ref_of(id)), authority_drive);
    assert!(updates(&pair.authority).is_empty());
    // The clean is recorded here: the drive is not saved or restored again.
    says_cleaned(a.drive_save_files(id, 1, HUMAN), id, at(500));

    // Once the authority takes it, a sync carries the event and deletes the content
    // in the same push, here and there.
    hook(&pair.authority, None);
    let fetched = a.sync("origin").unwrap();
    assert_eq!(fetched.dropped, [content_ref(id)]);
    assert_eq!(target(&pair.clone, &content_ref(id)), None);
    assert_eq!(target(&pair.authority, &content_ref(id)), None);
    assert_eq!(
        target(&pair.authority, &ref_of(id)),
        target(&pair.clone, &ref_of(id))
    );
}

#[test]
fn a_clean_here_alone_is_finished_on_the_authority_by_the_next_sync() {
    let pair = Pair::new();
    let (id, _, _folder, _b) = shared(&pair);
    let a = Store::open(&pair.clone).unwrap();
    a.clean_drive(id, at(500), None, HUMAN_ACTOR).unwrap();
    assert!(target(&pair.authority, &content_ref(id)).is_some());
    hook(&pair.authority, None);

    a.sync("origin").unwrap();

    assert_eq!(target(&pair.authority, &content_ref(id)), None);
    let drive_ref = ref_of(id);
    let event = target(&pair.clone, &drive_ref).unwrap();
    assert_eq!(target(&pair.authority, &drive_ref), Some(event));
    // One atomic push: the event and the deletion together.
    let logged = updates(&pair.authority);
    assert!(
        logged.contains(&format!("{} {ZERO}", content_ref(id))),
        "{logged:?}"
    );
}

#[test]
fn a_fetch_drops_the_content_of_a_cleaned_drive() {
    let pair = Pair::new();
    let (id, _, _folder, b) = shared(&pair);
    Store::open(&pair.clone)
        .unwrap()
        .clean_drive(id, at(500), Some("origin"), HUMAN_ACTOR)
        .unwrap();
    let b_store = Store::open(&b).unwrap();

    let fetched = b_store.fetch("origin").unwrap();

    assert_eq!(fetched.dropped, [content_ref(id)]);
    assert!(fetched.forwarded.contains(&ref_of(id)), "{fetched:?}");
    assert!(!fetched.forwarded.contains(&content_ref(id)), "{fetched:?}");
    assert_eq!(target(&b, &content_ref(id)), None);
    assert_eq!(b_store.drive_head(id).unwrap(), None);
}

#[test]
fn another_clone_syncs_and_loses_the_content_and_the_authority_never_gets_it_back() {
    let pair = Pair::new();
    let (id, head, _folder, b) = shared(&pair);
    Store::open(&pair.clone)
        .unwrap()
        .clean_drive(id, at(500), Some("origin"), HUMAN_ACTOR)
        .unwrap();
    let b_store = Store::open(&b).unwrap();
    assert_eq!(target(&b, &content_ref(id)), Some(head.to_string()));

    let fetched = b_store.sync("origin").unwrap();

    assert_eq!(fetched.dropped, [content_ref(id)]);
    assert_eq!(target(&b, &content_ref(id)), None);
    assert_eq!(target(&pair.authority, &content_ref(id)), None);
    // B's folder still holds what B restored; a save of it is refused.
    let folder = Folder::new();
    fill(&folder.path, &[("findings/one.md", b"# One, from B\n")]);
    says_cleaned(
        b_store.save_drive(id, &folder.path, Role::Coder, Some(head), "back"),
        id,
        at(500),
    );
    b_store.sync("origin").unwrap();
    assert_eq!(target(&pair.authority, &content_ref(id)), None);
}

#[test]
fn a_push_never_sends_the_content_of_a_cleaned_drive() {
    let pair = Pair::new();
    let (id, head, _folder, b) = shared(&pair);
    Store::open(&pair.clone)
        .unwrap()
        .clean_drive(id, at(500), Some("origin"), HUMAN_ACTOR)
        .unwrap();
    // B takes the cleaned drive ref by hand and keeps its stale content ref, as a clone
    // that did not fetch through the store would.
    let drive_ref = ref_of(id);
    git(
        &b,
        &["fetch", "-q", "origin", &format!("{drive_ref}:{drive_ref}")],
    );
    assert_eq!(target(&b, &content_ref(id)), Some(head.to_string()));

    Store::open(&b).unwrap().push("origin").unwrap();

    assert_eq!(target(&pair.authority, &content_ref(id)), None);
}

// MIS-0033 milestone 1.

#[test]
fn content_another_clone_pushes_after_the_clean_fetched_is_deleted_by_the_clean() {
    let pair = Pair::new();
    let (id, head, _folder) = saved_mission_drive_at(&pair.clone, 1, MissionState::Done);
    let content = content_ref(id);
    // Everything but the content is on the authority, so the clean's fetch sees none.
    git(
        &pair.clone,
        &[
            "push",
            "-q",
            "origin",
            "refs/minifactory/*:refs/minifactory/*",
            &format!("^{content}"),
        ],
    );
    assert_eq!(target(&pair.authority, &content), None);
    // Another clone holds the same content and pushes it with plain git.
    let b = pair.second_clone();
    git(
        &b,
        &[
            "fetch",
            "-q",
            pair.clone.to_str().unwrap(),
            &format!("{content}:{content}"),
        ],
    );
    // The clean's event push waits 3 s in the authority's pre-receive hook, once.
    let marker = pair.authority.join("first-push");
    let hook = pair.authority.join("hooks").join("pre-receive");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(
        &hook,
        format!(
            "#!/bin/sh\ncat >/dev/null\nif [ ! -e '{m}' ]; then touch '{m}'; sleep 3; fi\n",
            m = marker.display()
        ),
    )
    .unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let clone = pair.clone.clone();
    let cleaning = std::thread::spawn(move || {
        Store::open(&clone)
            .unwrap()
            .clean_drive(id, at(500), Some("origin"), HUMAN_ACTOR)
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !marker.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(marker.exists(), "the clean never reached the authority");
    git(
        &b,
        &["push", "-q", "origin", &format!("{content}:{content}")],
    );
    assert_eq!(target(&pair.authority, &content), Some(head.to_string()));

    assert_eq!(cleaning.join().unwrap().unwrap(), Some(head));

    assert_eq!(target(&pair.authority, &content), None);
    assert_eq!(target(&pair.clone, &content), None);
}

#[test]
fn a_clean_keeps_the_content_of_the_drives_that_are_not_cleaned() {
    let pair = Pair::new();
    let (one, _, _f1) = saved_mission_drive_at(&pair.clone, 1, MissionState::Done);
    let (two, head_two, _f2) = saved_mission_drive_at(&pair.clone, 2, MissionState::Done);
    let a = Store::open(&pair.clone).unwrap();
    a.push("origin").unwrap();
    assert!(target(&pair.authority, &content_ref(one)).is_some());

    a.clean_drive(one, at(500), Some("origin"), HUMAN_ACTOR)
        .unwrap();

    assert_eq!(target(&pair.authority, &content_ref(one)), None);
    assert_eq!(
        target(&pair.authority, &content_ref(two)),
        Some(head_two.to_string())
    );
    a.push("origin").unwrap();
    assert_eq!(
        target(&pair.authority, &content_ref(two)),
        Some(head_two.to_string())
    );
}

// MIS-0045 milestone 2: a clean answers for its own drive.

/// Both drives, DRV-0001 and DRV-0002, done and saved once in clone A of `pair`, and on
/// the authority with their content.
fn two_shared(pair: &Pair) -> (DriveId, DriveId) {
    let (one, _, _folder_one) = saved_mission_drive_at(&pair.clone, 1, MissionState::Done);
    let (two, _, _folder_two) = saved_mission_drive_at(&pair.clone, 2, MissionState::Done);
    Store::open(&pair.clone).unwrap().push("origin").unwrap();
    for id in [one, two] {
        assert!(target(&pair.authority, &content_ref(id)).is_some());
    }
    (one, two)
}

#[test]
fn a_clean_succeeds_while_the_authority_refuses_the_content_of_another_cleaned_drive() {
    let pair = Pair::new();
    let (one, two) = two_shared(&pair);
    let a = Store::open(&pair.clone).unwrap();
    let held_back = target(&pair.authority, &content_ref(two)).unwrap();
    // B, DRV-0002, was cleaned here alone, and the authority refuses to delete its content.
    a.clean_drive(two, at(400), None, HUMAN_ACTOR).unwrap();
    hook(&pair.authority, Some(&content_ref(two)));

    a.clean_drive(one, at(500), Some("origin"), HUMAN_ACTOR)
        .unwrap();

    // A's clean is whole: its event and the deletion of its content are on the authority.
    assert_eq!(
        target(&pair.authority, &ref_of(one)),
        target(&pair.clone, &ref_of(one))
    );
    assert_eq!(target(&pair.authority, &content_ref(one)), None);
    assert_eq!(target(&pair.clone, &content_ref(one)), None);
    // B's content stays on the authority, which refused it.
    assert_eq!(
        target(&pair.authority, &content_ref(two)),
        Some(held_back.clone())
    );

    // Once the refusal is lifted, a push deletes it.
    std::fs::remove_file(pair.authority.join("hooks").join("update")).unwrap();
    a.push("origin").unwrap();
    assert_eq!(target(&pair.authority, &content_ref(two)), None);
    assert_eq!(
        target(&pair.authority, &ref_of(two)),
        target(&pair.clone, &ref_of(two))
    );
}

#[test]
fn a_refusal_of_the_drives_own_content_is_still_a_clean_not_pushed() {
    let pair = Pair::new();
    let (one, two) = two_shared(&pair);
    let a = Store::open(&pair.clone).unwrap();
    hook(&pair.authority, Some(&content_ref(one)));

    let err = a
        .clean_drive(one, at(500), Some("origin"), HUMAN_ACTOR)
        .unwrap_err();

    match &err {
        StoreError::CleanNotPushed { drive, sent, .. } => assert_eq!((*drive, *sent), (one, true)),
        other => panic!("expected the deletion refused, got {other:?}"),
    }
    // The event is on the authority; the content of both drives still is.
    assert_eq!(
        target(&pair.authority, &ref_of(one)),
        target(&pair.clone, &ref_of(one))
    );
    for id in [one, two] {
        assert!(target(&pair.authority, &content_ref(id)).is_some());
    }
}

/// An `update` hook that, when the authority is asked to move `trigger`, overwrites the
/// loose ref file at `victim` with something that is no object id: a drive ref the clone
/// can no longer read once the clean's own pushes are done.
fn spoiling_hook(authority: &Path, trigger: &str, victim: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let hooks = authority.join("hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let script = hooks.join("update");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"{trigger}\" ]; then echo not an object id > {}; fi\n",
            victim.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// MIS-0095 NB-0153: both pushes of the clean succeeded, so a failure to list the other
/// cleaned drives afterwards is not the clean's.
#[test]
fn a_clean_whose_two_pushes_succeeded_is_done_though_the_other_drives_cannot_be_listed() {
    let pair = Pair::new();
    let (one, two) = two_shared(&pair);
    let a = Store::open(&pair.clone).unwrap();
    let victim = pair.clone.join(".git").join(ref_of(two));
    spoiling_hook(&pair.authority, &content_ref(one), &victim);

    let cleaned = a.clean_drive(one, at(500), Some("origin"), HUMAN_ACTOR);

    assert!(cleaned.is_ok(), "{cleaned:?}");
    assert_eq!(
        std::fs::read_to_string(&victim).unwrap(),
        "not an object id\n",
        "the hook ran after the event push"
    );
    assert_eq!(target(&pair.authority, &content_ref(one)), None);
    assert_eq!(
        target(&pair.authority, &ref_of(one)),
        target(&pair.clone, &ref_of(one))
    );
}

// MIS-0044: `Cleaned` is written by `clean_drive` alone, which applies `Drive::may_clean`.

fn assert_wrong_record(result: Result<Head, StoreError>) {
    match result {
        Err(StoreError::WrongRecord { reason, .. }) => {
            assert!(reason.contains("clean_drive"), "{reason}");
        }
        other => panic!("not a wrong record: {other:?}"),
    }
}

#[test]
fn append_refuses_cleaned_on_a_permanent_drive_and_on_the_drive_of_a_running_mission() {
    let repo = Repo::new();
    let store = repo.store();
    let permanent = drv(7);
    create_drive(
        &store,
        Drive::new(permanent, "notes", Scope::Project, Layout::Free),
    );
    let (running, _, _) = saved_mission_drive(&repo, 1, MissionState::Running);
    let before = repo.minifactory_refs();
    for id in [permanent, running] {
        let head = store.head(id).unwrap();
        let cleaned = Record::Event(DriveEvent::Cleaned { at: at(5) });
        assert_wrong_record(store.append::<Drive>(id, head, &cleaned, HUMAN_ACTOR));
        let writer = store.writer().unwrap();
        assert_wrong_record(writer.append::<Drive>(id, head, &cleaned, HUMAN_ACTOR));
        drop(writer);
        assert_eq!(repo.minifactory_refs(), before, "{id}");
        assert_eq!(
            store.read::<Drive>(id).unwrap().unwrap().snapshot.cleaned,
            None
        );
    }
}

#[test]
fn clean_drive_still_writes_cleaned_and_caps_changed_still_goes_through_append() {
    let repo = Repo::new();
    let (id, _, _) = saved_mission_drive(&repo, 1, MissionState::Done);
    let store = repo.store();
    let head = store.head(id).unwrap();
    let changed = Record::Event(DriveEvent::CapsChanged { bytes: 5, files: 5 });
    let head = store
        .append::<Drive>(id, head, &changed, HUMAN_ACTOR)
        .unwrap();
    assert_eq!(store.head(id).unwrap(), Some(head));
    store.clean_drive(id, at(9), None, HUMAN_ACTOR).unwrap();
    let drive = store.read::<Drive>(id).unwrap().unwrap().snapshot;
    assert_eq!(drive.cleaned, Some(at(9)));
    assert_eq!(store.drive_head(id).unwrap(), None);
}

#[test]
fn a_drive_created_already_cleaned_is_refused_by_append() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, drv(3));
    let before = repo.minifactory_refs();
    let mut drive = Drive::new(drv(3), "notes", Scope::Project, Layout::Free);
    drive.cleaned = Some(at(1));
    let result = store.append::<Drive>(drv(3), None, &Record::Created(drive), HUMAN_ACTOR);
    assert!(
        matches!(result, Err(StoreError::WrongRecord { .. })),
        "{result:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
}

// MIS-0048 milestone 3: several drives cleaned under one lock and one fetch (NB-0077).

/// A permanent drive, DRV-000n.
fn permanent(store: &Store, n: u32) {
    create_drive(
        store,
        Drive::new(drv(n), "kept", Scope::Project, Layout::Free),
    );
}

#[test]
fn clean_drives_cleans_the_eligible_ones_in_order_and_goes_past_a_skipped_one() {
    let repo = Repo::new();
    let (one, head_one, _a) = saved_mission_drive(&repo, 1, MissionState::Done);
    let store = repo.store();
    permanent(&store, 2);
    let (three, head_three, _b) = saved_mission_drive(&repo, 3, MissionState::Abandoned);

    let outcomes = store
        .clean_drives(&[one, drv(2), three], at(500), None, HUMAN_ACTOR)
        .unwrap();

    assert_eq!(outcomes.len(), 3, "{outcomes:?}");
    assert_eq!(outcomes[0].0, one);
    assert!(matches!(&outcomes[0].1, Ok(Some(head)) if *head == head_one));
    assert_eq!(outcomes[1].0, drv(2));
    assert!(
        matches!(&outcomes[1].1, Err(StoreError::NotCleanable(CleanRefusal::Permanent { drive })) if *drive == drv(2)),
        "{:?}",
        outcomes[1]
    );
    assert_eq!(outcomes[2].0, three);
    assert!(matches!(&outcomes[2].1, Ok(Some(head)) if *head == head_three));
    for id in [one, three] {
        assert_eq!(repo.ref_target(&content_ref(id)), None, "{id}");
        let drive = store.read::<Drive>(id).unwrap().unwrap().snapshot;
        assert_eq!(drive.cleaned, Some(at(500)), "{id}");
    }
    let kept = store.read::<Drive>(drv(2)).unwrap().unwrap().snapshot;
    assert_eq!(kept.cleaned, None);
}

#[test]
fn clean_drives_stops_after_a_missing_drive() {
    let repo = Repo::new();
    let (one, _, _a) = saved_mission_drive(&repo, 1, MissionState::Done);
    let (three, head_three, _b) = saved_mission_drive(&repo, 3, MissionState::Done);
    let store = repo.store();

    let outcomes = store
        .clean_drives(&[one, drv(2), three], at(500), None, HUMAN_ACTOR)
        .unwrap();

    assert_eq!(outcomes.len(), 2, "no outcome for the third: {outcomes:?}");
    assert!(matches!(&outcomes[0].1, Ok(Some(_))));
    assert_eq!(outcomes[1].0, drv(2));
    assert!(
        matches!(&outcomes[1].1, Err(StoreError::Missing { reference }) if *reference == ref_of(drv(2))),
        "{:?}",
        outcomes[1]
    );
    assert_eq!(
        repo.ref_target(&content_ref(three)),
        Some(head_three.to_string())
    );
    let untouched = store.read::<Drive>(three).unwrap().unwrap().snapshot;
    assert_eq!(untouched.cleaned, None);
}

#[test]
fn clean_drives_stops_after_a_clean_the_authority_refused() {
    let pair = Pair::new();
    let (one, two) = two_shared(&pair);
    let a = Store::open(&pair.clone).unwrap();
    hook(&pair.authority, Some(&content_ref(one)));

    let outcomes = a
        .clean_drives(&[one, two], at(500), Some("origin"), HUMAN_ACTOR)
        .unwrap();

    assert_eq!(outcomes.len(), 1, "no outcome for the second: {outcomes:?}");
    assert!(
        matches!(&outcomes[0].1, Err(StoreError::CleanNotPushed { drive, .. }) if *drive == one),
        "{:?}",
        outcomes[0]
    );
    let untouched = a.read::<Drive>(two).unwrap().unwrap().snapshot;
    assert_eq!(untouched.cleaned, None);
    assert!(target(&pair.clone, &content_ref(two)).is_some());
}

#[test]
fn clean_drives_with_an_authority_cleans_each_drive_there() {
    let pair = Pair::new();
    let (one, two) = two_shared(&pair);
    let a = Store::open(&pair.clone).unwrap();

    let outcomes = a
        .clean_drives(&[one, two], at(500), Some("origin"), HUMAN_ACTOR)
        .unwrap();

    assert_eq!(outcomes.len(), 2);
    assert!(outcomes.iter().all(|(_, outcome)| outcome.is_ok()));
    for id in [one, two] {
        assert_eq!(target(&pair.authority, &content_ref(id)), None, "{id}");
        assert_eq!(target(&pair.clone, &content_ref(id)), None, "{id}");
        assert_eq!(
            target(&pair.authority, &ref_of(id)),
            target(&pair.clone, &ref_of(id)),
            "{id}"
        );
    }
}

#[test]
fn clean_drives_whose_fetch_fails_cleans_nothing_and_says_so_as_a_whole() {
    let repo = Repo::new();
    let (one, _, _a) = saved_mission_drive(&repo, 1, MissionState::Done);
    let store = repo.store();
    let before = repo.minifactory_refs();

    let err = store
        .clean_drives(&[one], at(500), Some("nowhere"), HUMAN_ACTOR)
        .unwrap_err();

    assert!(matches!(&err, StoreError::Rejected { .. }), "{err}");
    assert_eq!(repo.minifactory_refs(), before);
}

// MIS-0085 milestone 2: a drive is cleaned by its scope (DEC-0047), through DEC-0014's
// human gate.

use minifactory_model::{
    Initiative, InitiativeEvent, InitiativeId, InitiativeStatus, Session, SessionId,
};

fn ini(n: u32) -> InitiativeId {
    InitiativeId::new(n)
}

/// Writes initiative `n` in `status`, with plumbing.
fn initiative_in(path: &Path, n: u32, status: InitiativeStatus) {
    let id = ini(n);
    let mut records: Vec<RecordOf<Initiative>> = vec![Record::Created(
        Initiative::new(id, "Typed notes", "Notes keep their kind.").unwrap(),
    )];
    let events = match status {
        InitiativeStatus::Draft => vec![],
        InitiativeStatus::Active => vec![InitiativeEvent::Activated { initiative: id }],
        InitiativeStatus::Done => vec![
            InitiativeEvent::Activated { initiative: id },
            InitiativeEvent::Done { initiative: id },
        ],
        InitiativeStatus::Abandoned => vec![
            InitiativeEvent::Activated { initiative: id },
            InitiativeEvent::Abandoned { initiative: id },
        ],
    };
    records.extend(events.into_iter().map(Record::Event));
    let snapshot = write_history_at::<Initiative>(path, &ref_of(id), &records);
    assert_eq!(snapshot.status, status);
}

/// Writes mission `n`, with no drive, in `state`, with plumbing; `declares` are drives it
/// declares.
fn mission_in_state(path: &Path, n: u32, state: MissionState, declares: &[DriveId]) {
    let id = MissionId::new(n);
    let mut definition = minifactory_model::Mission::new(id, format!("mission {n}"));
    definition.drives = declares.to_vec();
    let mut records: Vec<RecordOf<MissionSnapshot>> = vec![Record::Created(definition)];
    records.extend(events_to(id, state).into_iter().map(Record::Event));
    let snapshot = write_history_at::<MissionSnapshot>(path, &ref_of(id), &records);
    assert_eq!(snapshot.state, state);
}

/// Writes session `n`, run by the coder for mission `mission`.
fn session_of(path: &Path, n: u32, mission: u32) {
    let id = SessionId::new(n);
    let session = Session::start(
        id,
        MissionId::new(mission),
        Role::Coder,
        "laptop",
        at(1),
        300,
    )
    .unwrap();
    write_history_at::<Session>(path, &ref_of(id), &[Record::Created(session)]);
}

/// Creates `drive` and saves one file in it, as the human.
fn created_and_saved(repo: &Repo, drive: Drive) -> (Head, Folder) {
    let store = repo.store();
    let id = drive.id;
    create_drive(&store, drive);
    let folder = Folder::new();
    fill(&folder.path, &[("one.md", b"# One\n")]);
    let saved = store
        .save_drive(id, &folder.path, HUMAN, None, "first")
        .unwrap();
    (saved.head, folder)
}

/// Asserts `id` is cleaned: `Cleaned` recorded, content ref deleted.
fn assert_cleaned(repo: &Repo, id: DriveId, head: Head) {
    let store = repo.store();
    let before = count_commits(&repo.path, &ref_of(id));
    let deleted = store.clean_drive(id, at(500), None, HUMAN_ACTOR).unwrap();
    assert_eq!(deleted, Some(head), "{id}");
    assert_eq!(repo.ref_target(&content_ref(id)), None, "{id}");
    assert_eq!(count_commits(&repo.path, &ref_of(id)), before + 1, "{id}");
    assert_eq!(
        store.read::<Drive>(id).unwrap().unwrap().snapshot.cleaned,
        Some(at(500)),
        "{id}"
    );
    assert_eq!(store.verify::<Drive>(id).unwrap(), None);
}

/// Asserts `id` is refused with `expected`, and its content ref and history are as they
/// were.
fn assert_kept(repo: &Repo, id: DriveId, head: Head, expected: &CleanRefusal) {
    let commits = count_commits(&repo.path, &ref_of(id));
    refused(repo, id, expected);
    assert_eq!(repo.ref_target(&content_ref(id)), Some(head.to_string()));
    assert_eq!(count_commits(&repo.path, &ref_of(id)), commits);
}

const STATUSES: [InitiativeStatus; 4] = [
    InitiativeStatus::Draft,
    InitiativeStatus::Active,
    InitiativeStatus::Done,
    InitiativeStatus::Abandoned,
];

#[test]
fn an_initiative_drive_is_cleaned_only_once_its_initiative_is_done_or_abandoned() {
    for status in STATUSES {
        let repo = Repo::new();
        initiative_in(&repo.path, 1, status);
        let (head, _folder) = created_and_saved(&repo, Drive::for_initiative(drv(1), ini(1)));
        match status {
            InitiativeStatus::Draft | InitiativeStatus::Active => assert_kept(
                &repo,
                drv(1),
                head,
                &CleanRefusal::InitiativeOpen {
                    drive: drv(1),
                    initiative: ini(1),
                    status,
                },
            ),
            InitiativeStatus::Done | InitiativeStatus::Abandoned => {
                assert_cleaned(&repo, drv(1), head);
            }
        }
    }
}

#[test]
fn an_initiative_drive_of_a_missing_initiative_is_refused() {
    let repo = Repo::new();
    let (head, _folder) = created_and_saved(&repo, Drive::for_initiative(drv(1), ini(7)));
    assert_kept(
        &repo,
        drv(1),
        head,
        &CleanRefusal::NoInitiative { drive: drv(1) },
    );
}

#[test]
fn an_initiative_drive_a_mission_under_way_declares_is_kept_and_cleaned_when_it_is_over() {
    for state in UNFINISHED {
        let repo = Repo::new();
        initiative_in(&repo.path, 1, InitiativeStatus::Done);
        let (head, _folder) = created_and_saved(&repo, Drive::for_initiative(drv(1), ini(1)));
        mission_in_state(&repo.path, 4, state, &[drv(1)]);
        assert_kept(
            &repo,
            drv(1),
            head,
            &CleanRefusal::Unfinished {
                drive: drv(1),
                mission: MissionId::new(4),
                state,
            },
        );
    }
    let repo = Repo::new();
    initiative_in(&repo.path, 1, InitiativeStatus::Abandoned);
    let (head, _folder) = created_and_saved(&repo, Drive::for_initiative(drv(1), ini(1)));
    mission_in_state(&repo.path, 4, MissionState::Done, &[drv(1)]);
    assert_cleaned(&repo, drv(1), head);
}

#[test]
fn a_session_drive_is_cleaned_only_once_its_sessions_mission_is_done_or_abandoned() {
    for state in ALL_STATES {
        let repo = Repo::new();
        mission_in_state(&repo.path, 3, state, &[]);
        session_of(&repo.path, 2, 3);
        let drive = Drive::for_session(drv(1), "scratch", SessionId::new(2), Role::Coder);
        let (head, _folder) = created_and_saved(&repo, drive);
        match state {
            MissionState::Done | MissionState::Abandoned => assert_cleaned(&repo, drv(1), head),
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Problem
            | MissionState::Held => assert_kept(
                &repo,
                drv(1),
                head,
                &CleanRefusal::Unfinished {
                    drive: drv(1),
                    mission: MissionId::new(3),
                    state,
                },
            ),
        }
    }
}

#[test]
fn a_session_drive_of_a_missing_session_is_refused() {
    let repo = Repo::new();
    let drive = Drive::for_session(drv(1), "scratch", SessionId::new(2), Role::Coder);
    let (head, _folder) = created_and_saved(&repo, drive);
    assert_kept(
        &repo,
        drv(1),
        head,
        &CleanRefusal::NoSession { drive: drv(1) },
    );
    // A session whose mission does not exist is no session to judge by either.
    session_of(&repo.path, 2, 9);
    assert_kept(
        &repo,
        drv(1),
        head,
        &CleanRefusal::NoSession { drive: drv(1) },
    );
}

#[test]
fn a_session_drive_a_mission_under_way_declares_is_kept() {
    let repo = Repo::new();
    mission_in_state(&repo.path, 3, MissionState::Done, &[]);
    session_of(&repo.path, 2, 3);
    let drive = Drive::for_session(drv(1), "scratch", SessionId::new(2), Role::Coder);
    let (head, _folder) = created_and_saved(&repo, drive);
    mission_in_state(&repo.path, 4, MissionState::Running, &[drv(1)]);
    assert_kept(
        &repo,
        drv(1),
        head,
        &CleanRefusal::Unfinished {
            drive: drv(1),
            mission: MissionId::new(4),
            state: MissionState::Running,
        },
    );
}

#[test]
fn a_project_drive_is_refused_and_its_content_ref_kept() {
    let repo = Repo::new();
    let (head, _folder) = created_and_saved(
        &repo,
        Drive::new(drv(1), "references", Scope::Project, Layout::Free),
    );
    assert_kept(
        &repo,
        drv(1),
        head,
        &CleanRefusal::Permanent { drive: drv(1) },
    );
    // Stored with a mission lifetime, and owned by a done mission, it still is kept.
    let repo = Repo::new();
    let mut stored = Drive::new(drv(1), "references", Scope::Project, Layout::Free);
    stored.lifetime = Lifetime::Mission;
    let (head, _folder) = created_and_saved(&repo, stored);
    mission_in_state(&repo.path, 3, MissionState::Done, &[drv(1)]);
    assert_kept(
        &repo,
        drv(1),
        head,
        &CleanRefusal::Project { drive: drv(1) },
    );
}

#[test]
fn a_clean_of_several_drives_judges_each_by_its_scope() {
    let repo = Repo::new();
    initiative_in(&repo.path, 1, InitiativeStatus::Done);
    initiative_in(&repo.path, 2, InitiativeStatus::Active);
    let store = repo.store();
    create_drive(&store, Drive::for_initiative(drv(1), ini(1)));
    create_drive(&store, Drive::for_initiative(drv(2), ini(2)));
    create_drive(
        &store,
        Drive::new(drv(3), "references", Scope::Project, Layout::Free),
    );
    let outcomes = store
        .clean_drives(&[drv(1), drv(2), drv(3)], at(500), None, HUMAN_ACTOR)
        .unwrap();
    assert!(outcomes[0].1.is_ok());
    assert!(matches!(
        outcomes[1].1,
        Err(StoreError::NotCleanable(
            CleanRefusal::InitiativeOpen { .. }
        ))
    ));
    assert!(matches!(
        outcomes[2].1,
        Err(StoreError::NotCleanable(CleanRefusal::Permanent { .. }))
    ));
}

#[test]
fn drives_stored_before_the_four_scopes_are_cleaned_as_before() {
    use crate::drives::{OLD, write_old_drive};
    for (index, (scope, lifetime, _, _)) in OLD.into_iter().enumerate() {
        let repo = Repo::new();
        let id = drv(1);
        write_old_drive(&repo.path, 1, scope, lifetime, "old");
        let store = repo.store();
        let folder = Folder::new();
        fill(&folder.path, &[("one.md", b"# One\n")]);
        let head = store
            .save_drive(id, &folder.path, HUMAN, None, "first")
            .unwrap()
            .head;
        mission_owning(&repo.path, 1, id, MissionState::Done);
        match index {
            0 => assert_kept(&repo, id, head, &CleanRefusal::Permanent { drive: id }),
            1 => assert_kept(&repo, id, head, &CleanRefusal::Project { drive: id }),
            _ => assert_cleaned(&repo, id, head),
        }
    }
}
