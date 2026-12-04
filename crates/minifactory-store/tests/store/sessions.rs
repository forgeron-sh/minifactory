//! MIS-0020 milestone 2: sessions are stored like every other kind (DEC-0009, DEC-0016):
//! one ref per session under its identifier, a counter, the snapshot of each commit
//! equal to the replay of its history, and sync carrying their refs.

use minifactory_model::{
    Drive, Ending, EntityId, EntityKind, HumanForm, MissionId, Refusal, Role, Session, SessionEnd,
    SessionEvent, SessionId, Snapshot, SnapshotIssue,
};
use minifactory_store::layout::{self, Named, counter_ref, ref_of};
use minifactory_store::{Record, RecordOf, Store, StoreError, Stray, StrayReason};

use crate::common::*;

const START: u64 = 1_000_000;

fn ses(n: u32) -> SessionId {
    SessionId::new(n)
}

fn session(n: u32) -> Session {
    Session::start(ses(n), mis(1), Role::Coder, "laptop", at(START), 300).unwrap()
}

fn heartbeat(seconds: u64) -> RecordOf<Session> {
    Record::Event(SessionEvent::Heartbeat { at: at(seconds) })
}

fn exited(seconds: u64) -> RecordOf<Session> {
    Record::Event(SessionEvent::Ended {
        at: at(seconds),
        how: Ending::Exited { code: 0 },
    })
}

/// SES-0001 allocated and created through the store.
fn created(store: &Store) -> minifactory_store::Head {
    assert_eq!(store.allocate::<SessionId>(HUMAN_ACTOR).unwrap(), ses(1));
    store
        .append::<Session>(ses(1), None, &Record::Created(session(1)), HUMAN_ACTOR)
        .unwrap()
}

#[test]
fn a_session_lives_at_its_ref_and_its_counter() {
    assert_eq!(layout::folder(EntityKind::Session), "sessions");
    assert_eq!(ref_of(ses(1)), "refs/minifactory/sessions/SES-0001");
    assert_eq!(
        counter_ref(EntityKind::Session),
        "refs/minifactory/counters/sessions"
    );
    assert_eq!(
        layout::named("refs/minifactory/sessions/SES-0001"),
        Some(Named::Entity(EntityId::Session(ses(1))))
    );
    assert_eq!(
        layout::named("refs/minifactory/counters/sessions"),
        Some(Named::Counter(EntityKind::Session))
    );
    // A session's identifier in another kind's folder, and another's in sessions/.
    assert_eq!(layout::named("refs/minifactory/drives/SES-0001"), None);
    assert_eq!(layout::named("refs/minifactory/sessions/DRV-0001"), None);

    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    assert_eq!(
        repo.ref_target("refs/minifactory/sessions/SES-0001"),
        Some(head.to_string())
    );
    assert!(
        repo.ref_target("refs/minifactory/counters/sessions")
            .is_some()
    );
    // Its own counter: other kinds still start at 1.
    assert_eq!(store.allocate::<SessionId>(HUMAN_ACTOR).unwrap(), ses(2));
    assert_eq!(store.allocate::<MissionId>(HUMAN_ACTOR).unwrap(), mis(1));
    assert_eq!(
        store
            .allocate::<minifactory_model::DriveId>(HUMAN_ACTOR)
            .unwrap(),
        minifactory_model::DriveId::new(1)
    );
}

#[test]
fn allocate_create_heartbeat_end() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let head = store
        .append::<Session>(ses(1), Some(head), &heartbeat(START + 300), HUMAN_ACTOR)
        .unwrap();
    let head = store
        .append::<Session>(ses(1), Some(head), &exited(START + 400), HUMAN_ACTOR)
        .unwrap();

    let expected = session(1)
        .replay(&[
            SessionEvent::Heartbeat {
                at: at(START + 300),
            },
            SessionEvent::Ended {
                at: at(START + 400),
                how: Ending::Exited { code: 0 },
            },
        ])
        .unwrap();
    let read = store.read::<Session>(ses(1)).unwrap().unwrap();
    assert_eq!(read.head, head);
    assert_eq!(read.snapshot, expected);
    assert_eq!(read.snapshot.last_heartbeat, at(START + 300));
    assert_eq!(
        read.snapshot.end,
        Some(SessionEnd::Ended {
            at: at(START + 400),
            how: Ending::Exited { code: 0 }
        })
    );
    assert_eq!(store.replay::<Session>(ses(1)).unwrap(), Some(expected));
    assert_eq!(store.verify::<Session>(ses(1)).unwrap(), None);
    assert_eq!(
        store.history::<Session>(ses(1)).unwrap(),
        vec![
            Record::Created(session(1)),
            heartbeat(START + 300),
            exited(START + 400)
        ]
    );
    let log = store.log::<Session>(ses(1)).unwrap();
    assert_eq!(log.len(), 3);
    assert_eq!(log[2].head, head);
    assert_eq!(store.list::<SessionId>().unwrap(), [ses(1)]);
}

#[test]
fn a_creation_is_a_start() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, ses(1));
    let mut definition = session(1);
    definition.last_heartbeat = at(START + 900);
    definition.end = Some(SessionEnd::Lost {
        at: at(START + 900),
    });
    store
        .append::<Session>(ses(1), None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Session>(ses(1)).unwrap().unwrap().snapshot;
    assert_eq!(read, session(1));
}

#[test]
fn a_refused_session_event_writes_nothing() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let head = store
        .append::<Session>(ses(1), Some(head), &heartbeat(START + 600), HUMAN_ACTOR)
        .unwrap();
    let before = repo.minifactory_refs();

    let earlier = store.append::<Session>(ses(1), Some(head), &heartbeat(START + 599), HUMAN_ACTOR);
    assert!(matches!(
        earlier,
        Err(StoreError::Refused(Refusal::SessionBackwards { .. }))
    ));
    assert_eq!(repo.minifactory_refs(), before);

    let head = store
        .append::<Session>(ses(1), Some(head), &exited(START + 700), HUMAN_ACTOR)
        .unwrap();
    let before = repo.minifactory_refs();
    for record in [heartbeat(START + 800), exited(START + 800)] {
        let after_end = store.append::<Session>(ses(1), Some(head), &record, HUMAN_ACTOR);
        assert!(
            matches!(
                after_end,
                Err(StoreError::Refused(Refusal::SessionOver { .. }))
            ),
            "{after_end:?}"
        );
        assert_eq!(repo.minifactory_refs(), before);
    }
    let lost = store.append::<Session>(
        ses(1),
        Some(head),
        &Record::Event(SessionEvent::Lost {
            at: at(START + 800),
        }),
        HUMAN_ACTOR,
    );
    assert!(matches!(
        lost,
        Err(StoreError::Refused(Refusal::SessionOver { .. }))
    ));
    assert_eq!(repo.minifactory_refs(), before);

    // An end before any start: an event on a session that was never created.
    allocated_up_to(&store, ses(2));
    let before = repo.minifactory_refs();
    let no_start = store.append::<Session>(ses(2), None, &exited(START), HUMAN_ACTOR);
    assert!(matches!(no_start, Err(StoreError::WrongRecord { .. })));
    assert_eq!(repo.minifactory_refs(), before);

    // A human session is refused at its creation.
    allocated_up_to(&store, ses(3));
    let before = repo.minifactory_refs();
    let mut human = session(3);
    human.role = Role::Human(HumanForm::Terminal);
    let refused = store.append::<Session>(ses(3), None, &Record::Created(human), HUMAN_ACTOR);
    assert!(
        matches!(
            refused,
            Err(StoreError::Invalid {
                issue: SnapshotIssue::SessionNotAnAgent { .. },
                ..
            })
        ),
        "{refused:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
    assert_eq!(store.read::<Session>(ses(3)).unwrap(), None);
}

#[test]
fn sessions_are_listed_with_their_strays() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    repo.write_history::<Drive>("refs/minifactory/sessions/SES-0002", &drive_history(1));
    repo.git(&[
        "update-ref",
        "refs/minifactory/sessions/SES-2",
        &head.to_string(),
    ]);
    let listing = store.list::<SessionId>().unwrap();
    assert_eq!(listing.ids, vec![ses(1)]);
    assert_eq!(
        listing.strays,
        vec![
            Stray {
                reference: "refs/minifactory/sessions/SES-0002".to_owned(),
                reason: StrayReason::OtherEntity,
            },
            Stray {
                reference: "refs/minifactory/sessions/SES-2".to_owned(),
                reason: StrayReason::Misnamed,
            },
        ]
    );
    // A session in a drive's place is a stray of the drives, not a drive.
    repo.git(&[
        "update-ref",
        "refs/minifactory/drives/DRV-0001",
        &head.to_string(),
    ]);
    let drives = store.list::<minifactory_model::DriveId>().unwrap();
    assert!(drives.ids.is_empty());
    assert_eq!(
        drives.strays,
        vec![Stray {
            reference: "refs/minifactory/drives/DRV-0001".to_owned(),
            reason: StrayReason::OtherEntity,
        }]
    );
}

#[test]
fn a_session_reaches_a_second_clone_through_sync() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let head = created(&store);
    store
        .append::<Session>(ses(1), Some(head), &heartbeat(START + 300), HUMAN_ACTOR)
        .unwrap();
    store.sync("origin").unwrap();

    let other_path = pair.second_clone();
    let other = Store::open(&other_path).unwrap();
    assert_eq!(other.read::<Session>(ses(1)).unwrap(), None);
    other.sync("origin").unwrap();
    let here = store.read::<Session>(ses(1)).unwrap().unwrap();
    let there = other.read::<Session>(ses(1)).unwrap().unwrap();
    assert_eq!(there, here);
    assert_eq!(other.verify::<Session>(ses(1)).unwrap(), None);
    // The counter came too: the other clone takes the next number.
    assert_eq!(other.allocate::<SessionId>(HUMAN_ACTOR).unwrap(), ses(2));
    assert_eq!(
        refs_of(&other_path)
            .into_iter()
            .filter(|(name, _)| name.contains("session"))
            .count(),
        2
    );
}

// MIS-0044: what no command writes is refused.

#[test]
fn a_session_created_with_a_line_break_in_its_host_is_refused_and_nothing_is_written() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, ses(1));
    let before = repo.minifactory_refs();
    for control in ["\n", "\t", "\r", "\u{85}"] {
        let mut evil = session(1);
        evil.host = format!("evil{control}SES-9999  running");
        let err = store
            .append::<Session>(ses(1), None, &Record::Created(evil), HUMAN_ACTOR)
            .unwrap_err();
        assert!(
            matches!(
                &err,
                StoreError::Invalid {
                    issue: SnapshotIssue::ControlCharacter { field: "host", .. },
                    ..
                }
            ),
            "{control:?}: {err}"
        );
        assert_eq!(err.to_string().lines().count(), 1, "{err}");
        assert_eq!(repo.minifactory_refs(), before, "{control:?}");
    }
}

#[test]
fn a_lost_end_on_a_running_session_is_refused_and_nothing_is_written() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let before = repo.minifactory_refs();
    let stale = START + 3 * 300;
    let lost = |seconds| Record::Event(SessionEvent::Lost { at: at(seconds) });
    let refused = store.append::<Session>(ses(1), Some(head), &lost(stale - 1), HUMAN_ACTOR);
    assert!(
        matches!(
            refused,
            Err(StoreError::Refused(Refusal::SessionRunning { .. }))
        ),
        "{refused:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
    store
        .append::<Session>(ses(1), Some(head), &lost(stale), HUMAN_ACTOR)
        .unwrap();
}

// MIS-0052 (DEC-0034): one append takes no store lock, so it is not held up by a writer.

#[test]
fn an_append_while_another_store_holds_the_lock_is_not_held_up() {
    let repo = Repo::new();
    let holder = repo.store();
    let head = created(&holder);
    let writer = holder.writer().unwrap();
    let lock_file = repo.path.join(".git/minifactory.lock");
    assert!(lock_file.exists());

    // A second store of the same repository, as another process would be. Its appends go
    // through `Store::append`, not through the writer the first store holds.
    let other = repo.store();
    let mut head = head;
    for record in [heartbeat(START + 300), exited(START + 400)] {
        let started = std::time::Instant::now();
        head = other
            .append::<Session>(ses(1), Some(head), &record, HUMAN_ACTOR)
            .unwrap();
        let took = started.elapsed();
        assert!(took < std::time::Duration::from_secs(2), "{took:?}");
    }
    assert!(lock_file.exists(), "the lock was released by an append");

    let history = other.history::<Session>(ses(1)).unwrap();
    assert_eq!(
        history,
        [
            Record::Created(session(1)),
            heartbeat(START + 300),
            exited(START + 400)
        ]
    );
    drop(writer);
    assert!(!lock_file.exists(), "the lock outlived its writer");
}

// MIS-0090 milestone 1: a session is created with its drive in one ref transaction
// (DEC-0052).

fn drv(n: u32) -> minifactory_model::DriveId {
    minifactory_model::DriveId::new(n)
}

/// What `run` makes for session `n`: the drive of that session, named after it.
fn own_drive(drive: u32, n: u32) -> Drive {
    Drive::for_session(drv(drive), ses(n).to_string(), ses(n), Role::Coder)
}

/// SES-0001 and DRV-0001 allocated, nothing created.
fn allocated(store: &Store) {
    allocated_up_to(store, ses(1));
    allocated_up_to(store, drv(1));
}

#[test]
fn a_session_and_its_drive_are_created_in_one_transaction() {
    let repo = Repo::new();
    let store = repo.store();
    allocated(&store);
    let writer = store.writer().unwrap();
    let (session_head, drive_head) = writer
        .create_session_with_drive(&session(1), &own_drive(1, 1), HUMAN_ACTOR)
        .unwrap();
    drop(writer);
    assert_eq!(
        repo.ref_target(&ref_of(ses(1))),
        Some(session_head.to_string())
    );
    assert_eq!(
        repo.ref_target(&ref_of(drv(1))),
        Some(drive_head.to_string())
    );
    let read = store.read::<Session>(ses(1)).unwrap().unwrap();
    assert_eq!(read.snapshot, session(1));
    let drive = store.read::<Drive>(drv(1)).unwrap().unwrap().snapshot;
    assert_eq!(drive.scope, minifactory_model::Scope::Session);
    assert_eq!(drive.lifetime, minifactory_model::Lifetime::Mission);
    assert_eq!(drive.layout, minifactory_model::Layout::Free);
    assert_eq!(drive.writers, vec![Role::Coder]);
    assert_eq!(drive.session, Some(ses(1)));
    assert_eq!(drive.name, "SES-0001");
    assert_eq!(drive.cleaned, None);
    assert_eq!(store.verify::<Session>(ses(1)).unwrap(), None);
    assert_eq!(store.verify::<Drive>(drv(1)).unwrap(), None);
    // The drive was never saved: no content ref.
    assert_eq!(repo.ref_target(&layout::content_ref(drv(1))), None);
}

#[test]
fn a_creation_that_is_refused_leaves_neither_ref() {
    let repo = Repo::new();
    let store = repo.store();
    allocated(&store);
    allocated_up_to(&store, ses(2));
    allocated_up_to(&store, drv(2));
    let mut other_name = own_drive(1, 1);
    other_name.name = "scratch".to_owned();
    let mut cleaned = own_drive(1, 1);
    cleaned.cleaned = Some(at(5));
    let mut other_layout = own_drive(1, 1);
    other_layout.layout = minifactory_model::Layout::Imposed;
    let mut with_readers = own_drive(1, 1);
    with_readers.readers = minifactory_model::Readers::Only(vec![Role::Coder]);
    let mut initiative = own_drive(1, 1);
    initiative.initiative = Some(minifactory_model::InitiativeId::new(1));
    let cases: [(&str, Drive); 8] = [
        ("another session", own_drive(1, 2)),
        (
            "another role",
            Drive::for_session(drv(1), "SES-0001", ses(1), Role::Reviewer),
        ),
        (
            "scope project",
            Drive::new(
                drv(1),
                "SES-0001",
                minifactory_model::Scope::Project,
                minifactory_model::Layout::Free,
            ),
        ),
        ("another name", other_name),
        ("cleaned", cleaned),
        ("another layout", other_layout),
        ("restricted readers", with_readers),
        ("an initiative", initiative),
    ];
    let before = repo.minifactory_refs();
    for (what, drive) in cases {
        let err = store
            .writer()
            .unwrap()
            .create_session_with_drive(&session(1), &drive, HUMAN_ACTOR)
            .unwrap_err();
        assert!(
            matches!(&err, StoreError::WrongRecord { reference, .. } if *reference == ref_of(drv(1))),
            "{what}: {err:?}"
        );
        assert_eq!(err.to_string().lines().count(), 1, "{what}: {err}");
        assert_eq!(repo.minifactory_refs(), before, "{what}");
        assert_eq!(store.head(ses(1)).unwrap(), None, "{what}");
        assert_eq!(store.head(drv(1)).unwrap(), None, "{what}");
    }
}

#[test]
fn an_identifier_never_allocated_is_refused_and_leaves_neither_ref() {
    let repo = Repo::new();
    let store = repo.store();
    // The session was handed out, its drive never was.
    allocated_up_to(&store, ses(1));
    let before = repo.minifactory_refs();
    let err = store
        .writer()
        .unwrap()
        .create_session_with_drive(&session(1), &own_drive(1, 1), HUMAN_ACTOR)
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::NotAllocated { reference, .. } if *reference == ref_of(drv(1))),
        "{err:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
    // The drive was handed out, its session never was.
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, drv(1));
    let before = repo.minifactory_refs();
    let err = store
        .writer()
        .unwrap()
        .create_session_with_drive(&session(1), &own_drive(1, 1), HUMAN_ACTOR)
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::NotAllocated { reference, .. } if *reference == ref_of(ses(1))),
        "{err:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
    // A number above the last handed out is no better than one never handed out.
    let repo = Repo::new();
    let store = repo.store();
    allocated(&store);
    let before = repo.minifactory_refs();
    let err = store
        .writer()
        .unwrap()
        .create_session_with_drive(&session(2), &own_drive(1, 2), HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(err, StoreError::NotAllocated { .. }), "{err:?}");
    assert_eq!(repo.minifactory_refs(), before);
}

#[test]
fn a_session_ref_that_exists_stops_the_creation_and_stays_unchanged() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    allocated_up_to(&store, drv(1));
    let before = repo.minifactory_refs();
    let err = store
        .writer()
        .unwrap()
        .create_session_with_drive(&session(1), &own_drive(1, 1), HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(err, StoreError::Conflict { .. }), "{err:?}");
    assert_eq!(repo.minifactory_refs(), before);
    assert_eq!(repo.ref_target(&ref_of(ses(1))), Some(head.to_string()));
    assert_eq!(store.head(drv(1)).unwrap(), None);
}

#[test]
fn a_drive_ref_that_exists_stops_the_creation_and_no_session_is_written() {
    let repo = Repo::new();
    let store = repo.store();
    allocated(&store);
    let existing = store
        .append::<Drive>(drv(1), None, &Record::Created(own_drive(1, 1)), HUMAN_ACTOR)
        .unwrap();
    let before = repo.minifactory_refs();
    let err = store
        .writer()
        .unwrap()
        .create_session_with_drive(&session(1), &own_drive(1, 1), HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(err, StoreError::Conflict { .. }), "{err:?}");
    assert_eq!(repo.minifactory_refs(), before);
    assert_eq!(store.head(drv(1)).unwrap(), Some(existing));
    assert_eq!(store.head(ses(1)).unwrap(), None);
}

#[test]
fn a_session_the_model_refuses_leaves_its_drive_uncreated() {
    let repo = Repo::new();
    let store = repo.store();
    allocated(&store);
    // A session the model refuses: a heartbeat interval of zero.
    let mut invalid = session(1);
    invalid.interval_seconds = 0;
    let before = repo.minifactory_refs();
    let err = store
        .writer()
        .unwrap()
        .create_session_with_drive(&invalid, &own_drive(1, 1), HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(err, StoreError::Invalid { .. }), "{err:?}");
    assert_eq!(repo.minifactory_refs(), before);
}

// MIS-0091 milestone 1: the steward's session is bound to the project, with no mission.

fn steward_session(n: u32) -> Session {
    Session::for_steward(ses(n), "laptop", at(START), 300).unwrap()
}

fn steward_drive(drive: u32, n: u32) -> Drive {
    Drive::for_session(drv(drive), ses(n).to_string(), ses(n), Role::Steward)
}

#[test]
fn a_steward_session_is_stored_without_a_mission_and_reads_back_equal() {
    let repo = Repo::new();
    let store = repo.store();
    allocated(&store);
    let writer = store.writer().unwrap();
    writer
        .create_session_with_drive(&steward_session(1), &steward_drive(1, 1), HUMAN_ACTOR)
        .unwrap();
    drop(writer);
    let read = store.read::<Session>(ses(1)).unwrap().unwrap();
    assert_eq!(read.snapshot, steward_session(1));
    assert_eq!(read.snapshot.mission, None);
    assert_eq!(store.verify::<Session>(ses(1)).unwrap(), None);
    assert_eq!(store.verify::<Drive>(drv(1)).unwrap(), None);
}

#[test]
fn a_session_the_model_refuses_for_its_mission_is_not_stored() {
    let repo = Repo::new();
    let store = repo.store();
    allocated(&store);
    let mut with_mission = steward_session(1);
    with_mission.mission = Some(mis(1));
    let mut without = session(1);
    without.mission = None;
    for refused in [with_mission, without] {
        let before = repo.ref_target(&ref_of(ses(1)));
        assert!(
            store
                .append::<Session>(ses(1), None, &Record::Created(refused), HUMAN_ACTOR)
                .is_err()
        );
        assert_eq!(repo.ref_target(&ref_of(ses(1))), before);
    }
}

#[test]
fn a_steward_sessions_drive_is_bound_to_nothing_and_belongs_to_no_mission() {
    let repo = Repo::new();
    let store = repo.store();
    allocated(&store);
    let writer = store.writer().unwrap();
    writer
        .create_session_with_drive(&steward_session(1), &steward_drive(1, 1), HUMAN_ACTOR)
        .unwrap();
    drop(writer);
    // No mission lists it among its session drives.
    for mission in 1..=3 {
        assert_eq!(store.session_drives(mis(mission)).unwrap(), []);
    }
}

/// A steward session SES-0001 (with `events` after it) and its drive DRV-0001, saved once.
fn steward_with_content(repo: &Repo, events: &[SessionEvent]) {
    let store = repo.store();
    allocated(&store);
    let writer = store.writer().unwrap();
    writer
        .create_session_with_drive(&steward_session(1), &steward_drive(1, 1), HUMAN_ACTOR)
        .unwrap();
    drop(writer);
    let mut head = store.head(ses(1)).unwrap();
    for event in events {
        head = Some(
            store
                .append::<Session>(ses(1), head, &Record::Event(event.clone()), HUMAN_ACTOR)
                .unwrap(),
        );
    }
    let folder = repo.path.with_extension("content");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("notes.md"), b"# Notes\n").unwrap();
    store
        .save_drive(drv(1), &folder, Role::Steward, None, "first")
        .unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
}

fn assert_steward_drive_cleaned(repo: &Repo) {
    let store = repo.store();
    let outcomes = store
        .clean_drives(&[drv(1)], at(START + 10), None, HUMAN_ACTOR)
        .unwrap();
    assert!(matches!(outcomes[0].1, Ok(Some(_))), "{outcomes:?}");
    let drive = store.read::<Drive>(drv(1)).unwrap().unwrap().snapshot;
    assert_eq!(drive.cleaned, Some(at(START + 10)));
    assert_eq!(repo.ref_target(&layout::content_ref(drv(1))), None);
}

#[test]
fn a_running_steward_sessions_drive_is_cleaned_by_the_human() {
    let repo = Repo::new();
    steward_with_content(&repo, &[]);
    assert_steward_drive_cleaned(&repo);
}

#[test]
fn an_ended_steward_sessions_drive_is_cleaned_by_the_human() {
    let repo = Repo::new();
    let ended = SessionEvent::Ended {
        at: at(START + 5),
        how: Ending::Exited { code: 0 },
    };
    steward_with_content(&repo, &[ended]);
    assert_steward_drive_cleaned(&repo);
}

#[test]
fn a_lost_steward_sessions_drive_is_cleaned_by_the_human() {
    let repo = Repo::new();
    steward_with_content(
        &repo,
        &[SessionEvent::Lost {
            at: at(START + 3 * 300),
        }],
    );
    assert_steward_drive_cleaned(&repo);
}

#[test]
fn a_steward_sessions_drive_is_cleaned_once_and_the_second_clean_is_refused() {
    let repo = Repo::new();
    steward_with_content(&repo, &[]);
    assert_steward_drive_cleaned(&repo);
    let before = repo.minifactory_refs();
    let err = repo
        .store()
        .clean_drive(drv(1), at(START + 20), None, HUMAN_ACTOR)
        .unwrap_err();
    assert!(err.to_string().contains("cleaned"), "{err}");
    assert_eq!(repo.minifactory_refs(), before);
}

#[test]
fn a_session_drive_whose_session_does_not_exist_is_still_refused_even_for_the_steward() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, drv(1));
    store
        .append::<Drive>(
            drv(1),
            None,
            &Record::Created(steward_drive(1, 7)),
            HUMAN_ACTOR,
        )
        .unwrap();
    let before = repo.minifactory_refs();
    let err = store
        .clean_drive(drv(1), at(START + 10), None, HUMAN_ACTOR)
        .unwrap_err();
    assert!(
        matches!(&err, StoreError::NotCleanable(text) if text.to_string().contains("session")),
        "{err:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
}
