//! MIS-0083 milestone 1: initiatives are stored like every other kind (DEC-0009,
//! DEC-0048): one ref each, a counter, created draft, the snapshot of each commit equal
//! to the replay of its history, and sync carrying their refs.

use minifactory_model::{
    Drive, Initiative, InitiativeEvent, InitiativeId, InitiativeStatus, MissionId, Refusal,
    Snapshot,
};
use minifactory_store::layout::ref_of;
use minifactory_store::{Head, Record, RecordOf, Store, StoreError, Stray, StrayReason};

use crate::common::*;

fn ini(n: u32) -> InitiativeId {
    InitiativeId::new(n)
}

fn initiative(n: u32) -> Initiative {
    Initiative::new(
        ini(n),
        "Typed notes",
        "Notes keep their kind.\nRead by type.",
    )
    .unwrap()
}

fn event(make: fn(InitiativeId) -> InitiativeEvent, n: u32) -> RecordOf<Initiative> {
    Record::Event(make(ini(n)))
}

fn activated(n: u32) -> RecordOf<Initiative> {
    event(|initiative| InitiativeEvent::Activated { initiative }, n)
}

fn done(n: u32) -> RecordOf<Initiative> {
    event(|initiative| InitiativeEvent::Done { initiative }, n)
}

fn created(store: &Store) -> Head {
    assert_eq!(store.allocate::<InitiativeId>(HUMAN_ACTOR).unwrap(), ini(1));
    store
        .append::<Initiative>(ini(1), None, &Record::Created(initiative(1)), HUMAN_ACTOR)
        .unwrap()
}

#[test]
fn the_store_allocates_initiatives_in_sequence_on_a_counter_of_their_own() {
    let repo = Repo::new();
    let store = repo.store();
    assert_eq!(store.allocate::<InitiativeId>(HUMAN_ACTOR).unwrap(), ini(1));
    assert_eq!(store.allocate::<InitiativeId>(HUMAN_ACTOR).unwrap(), ini(2));
    assert!(
        repo.ref_target("refs/minifactory/counters/initiatives")
            .is_some()
    );
    // Other kinds still start at 1.
    assert_eq!(store.allocate::<MissionId>(HUMAN_ACTOR).unwrap(), mis(1));
    assert_eq!(ref_of(ini(1)), "refs/minifactory/initiatives/INI-0001");
}

#[test]
fn an_initiative_is_created_draft_whatever_its_definition_says() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, ini(1));
    let mut definition = initiative(1);
    definition.status = InitiativeStatus::Done;
    store
        .append::<Initiative>(ini(1), None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert_eq!(read.snapshot, initiative(1));
    assert_eq!(read.snapshot.status, InitiativeStatus::Draft);
}

#[test]
fn each_accepted_event_is_appended_and_the_read_equals_the_replay() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    assert_eq!(
        store.replay::<Initiative>(ini(1)).unwrap(),
        Some(initiative(1))
    );
    let head = store
        .append::<Initiative>(ini(1), Some(head), &activated(1), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert_eq!(read.head, head);
    assert_eq!(read.snapshot.status, InitiativeStatus::Active);
    assert_eq!(
        store.replay::<Initiative>(ini(1)).unwrap(),
        Some(read.snapshot.clone())
    );
    let head = store
        .append::<Initiative>(ini(1), Some(head), &done(1), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert_eq!(read.head, head);
    assert_eq!(read.snapshot.status, InitiativeStatus::Done);
    assert_eq!(
        store.replay::<Initiative>(ini(1)).unwrap(),
        Some(read.snapshot)
    );
    assert_eq!(store.verify::<Initiative>(ini(1)).unwrap(), None);
    assert_eq!(
        store.history::<Initiative>(ini(1)).unwrap(),
        vec![Record::Created(initiative(1)), activated(1), done(1)]
    );
    assert_eq!(store.log::<Initiative>(ini(1)).unwrap().len(), 3);
    assert_eq!(store.list::<InitiativeId>().unwrap().ids, [ini(1)]);
}

#[test]
fn an_abandoned_draft_is_a_history_the_replay_agrees_with() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let abandoned = event(|initiative| InitiativeEvent::Abandoned { initiative }, 1);
    store
        .append::<Initiative>(ini(1), Some(head), &abandoned, HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert_eq!(read.snapshot.status, InitiativeStatus::Abandoned);
    assert_eq!(store.verify::<Initiative>(ini(1)).unwrap(), None);
}

#[test]
fn a_refused_event_leaves_the_head_unchanged() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let before = repo.minifactory_refs();
    // Done on a draft, and an event of another initiative.
    for record in [done(1), activated(2)] {
        let refused = store.append::<Initiative>(ini(1), Some(head), &record, HUMAN_ACTOR);
        assert!(
            matches!(
                refused,
                Err(StoreError::Refused(
                    Refusal::InitiativeOutOfOrder { .. } | Refusal::OtherInitiative { .. }
                ))
            ),
            "{refused:?}"
        );
        assert_eq!(repo.minifactory_refs(), before);
    }
    assert_eq!(
        store.read::<Initiative>(ini(1)).unwrap().unwrap().head,
        head
    );
    // An event on an initiative that was never created.
    allocated_up_to(&store, ini(2));
    let before = repo.minifactory_refs();
    let none = store.append::<Initiative>(ini(2), None, &activated(2), HUMAN_ACTOR);
    assert!(
        matches!(none, Err(StoreError::WrongRecord { .. })),
        "{none:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
}

#[test]
fn an_append_after_a_stale_head_is_a_conflict_and_changes_nothing() {
    let repo = Repo::new();
    let store = repo.store();
    let created = created(&store);
    let moved = store
        .append::<Initiative>(ini(1), Some(created), &activated(1), HUMAN_ACTOR)
        .unwrap();
    let before = repo.minifactory_refs();
    let stale = store.append::<Initiative>(
        ini(1),
        Some(created),
        &event(|initiative| InitiativeEvent::Abandoned { initiative }, 1),
        HUMAN_ACTOR,
    );
    assert!(
        matches!(&stale, Err(StoreError::Conflict { actual: Some(actual), .. }) if *actual == moved),
        "{stale:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
    assert_eq!(repo.ref_target(&ref_of(ini(1))), Some(moved.to_string()));
}

#[test]
fn a_stored_initiative_that_breaks_a_content_rule_is_refused_at_its_creation() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, ini(1));
    let before = repo.minifactory_refs();
    let mut blank = initiative(1);
    blank.goal = " ".to_owned();
    let refused = store.append::<Initiative>(ini(1), None, &Record::Created(blank), HUMAN_ACTOR);
    assert!(
        matches!(refused, Err(StoreError::Invalid { .. })),
        "{refused:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
}

#[test]
fn initiatives_are_listed_with_their_strays() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    repo.write_history::<Drive>("refs/minifactory/initiatives/INI-0002", &drive_history(1));
    repo.git(&[
        "update-ref",
        "refs/minifactory/initiatives/INI-2",
        &head.to_string(),
    ]);
    let listing = store.list::<InitiativeId>().unwrap();
    assert_eq!(listing.ids, vec![ini(1)]);
    assert_eq!(
        listing.strays,
        vec![
            Stray {
                reference: "refs/minifactory/initiatives/INI-0002".to_owned(),
                reason: StrayReason::OtherEntity,
            },
            Stray {
                reference: "refs/minifactory/initiatives/INI-2".to_owned(),
                reason: StrayReason::Misnamed,
            },
        ]
    );
}

#[test]
fn an_initiative_reaches_a_second_clone_through_sync() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let head = created(&store);
    store
        .append::<Initiative>(ini(1), Some(head), &activated(1), HUMAN_ACTOR)
        .unwrap();
    store.sync("origin").unwrap();

    let other_path = pair.second_clone();
    let other = Store::open(&other_path).unwrap();
    other.sync("origin").unwrap();
    let here = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    let there = other.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert_eq!(there, here);
    assert_eq!(there.snapshot.status, InitiativeStatus::Active);
    assert_eq!(other.verify::<Initiative>(ini(1)).unwrap(), None);
    // The counter came too.
    assert_eq!(other.allocate::<InitiativeId>(HUMAN_ACTOR).unwrap(), ini(2));
}

#[test]
fn a_fetch_flags_a_state_changed_by_hand() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let created = created(&store);
    store.push("origin").unwrap();
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();
    assert_eq!(fetching.fetch("origin").unwrap().tampered, []);

    // On top of the creation: an event in the history, and a state.json whose title is
    // not what the history makes. Both parse and validate.
    let activate = InitiativeEvent::Activated { initiative: ini(1) };
    let mut state = serde_json::to_value(initiative(1).apply(&activate).unwrap()).unwrap();
    state["title"] = serde_json::Value::from("Edited by hand");
    let tampered = write_commit_at(
        &pair.clone,
        &ref_of(ini(1)),
        Some(&created.to_string()),
        &serde_json::to_string(&Record::<Initiative, InitiativeEvent>::Event(activate)).unwrap(),
        &serde_json::to_string(&state).unwrap(),
        "edited by hand",
    );
    store.push("origin").unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    assert_eq!(fetched.tampered.len(), 1, "{:?}", fetched.tampered);
    assert_eq!(fetched.tampered[0].reference, ref_of(ini(1)));
    let reason = &fetched.tampered[0].reason;
    assert!(!reason.is_empty() && !reason.contains('\n'), "{reason}");
    assert_eq!(git(&other, &["rev-parse", &ref_of(ini(1))]), tampered);
}

// MIS-0085 milestone 2: an initiative is activated with its drive in one ref transaction
// (DEC-0048), and `initiative_drive` finds the drive of an initiative.

use minifactory_model::{DriveEvent, DriveId, Layout, Role, Scope};
use minifactory_store::layout::content_ref;

fn initiative_drive_of(n: u32, initiative: u32) -> Drive {
    Drive::for_initiative(DriveId::new(n), ini(initiative))
}

fn create_drive_record(store: &Store, drive: &Drive) {
    allocated_up_to(store, drive.id);
    store
        .append::<Drive>(drive.id, None, &Record::Created(drive.clone()), HUMAN_ACTOR)
        .unwrap();
}

fn drive_ref(n: u32) -> String {
    ref_of(DriveId::new(n))
}

#[test]
fn activation_with_a_drive_moves_both_refs() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    allocated_up_to(&store, DriveId::new(1));
    let drive = initiative_drive_of(1, 1);
    let (initiative_head, drive_head) = store
        .writer()
        .unwrap()
        .activate_initiative(ini(1), head, Some(&drive), HUMAN_ACTOR)
        .unwrap();
    assert_eq!(
        repo.ref_target(&ref_of(ini(1))),
        Some(initiative_head.to_string())
    );
    assert_eq!(
        repo.ref_target(&drive_ref(1)),
        drive_head.map(|head| head.to_string())
    );
    assert!(drive_head.is_some());
    let read = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert_eq!(read.snapshot.status, InitiativeStatus::Active);
    assert_eq!(store.verify::<Initiative>(ini(1)).unwrap(), None);
    let stored = store.read::<Drive>(DriveId::new(1)).unwrap().unwrap();
    assert_eq!(stored.snapshot, drive);
    assert_eq!(stored.snapshot.scope, Scope::Initiative);
    assert_eq!(store.verify::<Drive>(DriveId::new(1)).unwrap(), None);
    // The drive's own content ref is not made by creating it.
    assert_eq!(repo.ref_target(&content_ref(DriveId::new(1))), None);
}

#[test]
fn activation_without_a_drive_moves_the_initiative_only() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let (new, drive) = store
        .writer()
        .unwrap()
        .activate_initiative(ini(1), head, None, HUMAN_ACTOR)
        .unwrap();
    assert_eq!(drive, None);
    assert_eq!(repo.ref_target(&ref_of(ini(1))), Some(new.to_string()));
    assert_eq!(
        store
            .read::<Initiative>(ini(1))
            .unwrap()
            .unwrap()
            .snapshot
            .status,
        InitiativeStatus::Active
    );
}

#[test]
fn a_stale_head_moves_neither_ref() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    allocated_up_to(&store, DriveId::new(1));
    // Another writer abandoned the initiative after `head` was read.
    let moved = store
        .append::<Initiative>(
            ini(1),
            Some(head),
            &event(|initiative| InitiativeEvent::Abandoned { initiative }, 1),
            HUMAN_ACTOR,
        )
        .unwrap();
    let before = repo.minifactory_refs();
    let result = store.writer().unwrap().activate_initiative(
        ini(1),
        head,
        Some(&initiative_drive_of(1, 1)),
        HUMAN_ACTOR,
    );
    assert!(result.is_err(), "{result:?}");
    assert_eq!(repo.minifactory_refs(), before);
    assert_eq!(repo.ref_target(&ref_of(ini(1))), Some(moved.to_string()));
    assert_eq!(repo.ref_target(&drive_ref(1)), None);
}

#[test]
fn an_event_the_initiative_refuses_creates_no_drive() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let active = store
        .append::<Initiative>(ini(1), Some(head), &activated(1), HUMAN_ACTOR)
        .unwrap();
    allocated_up_to(&store, DriveId::new(1));
    let before = repo.minifactory_refs();
    let result = store.writer().unwrap().activate_initiative(
        ini(1),
        active,
        Some(&initiative_drive_of(1, 1)),
        HUMAN_ACTOR,
    );
    assert!(matches!(result, Err(StoreError::Refused(_))), "{result:?}");
    assert_eq!(repo.minifactory_refs(), before);
}

#[test]
fn a_drive_that_is_not_for_the_initiative_is_refused_and_nothing_moves() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    allocated_up_to(&store, DriveId::new(1));
    let mut other_writers = initiative_drive_of(1, 1);
    other_writers.writers = vec![Role::Coder];
    let mut cleaned = initiative_drive_of(1, 1);
    cleaned.cleaned = Some(at(1));
    let mut other_name = initiative_drive_of(1, 1);
    other_name.name = "something else".to_owned();
    for drive in [
        initiative_drive_of(1, 2),
        other_writers,
        cleaned,
        other_name,
        Drive::for_mission(DriveId::new(1), mis(1)),
        Drive::new(DriveId::new(1), "INI-0001", Scope::Project, Layout::Free),
    ] {
        let before = repo.minifactory_refs();
        let result =
            store
                .writer()
                .unwrap()
                .activate_initiative(ini(1), head, Some(&drive), HUMAN_ACTOR);
        assert!(
            matches!(result, Err(StoreError::WrongRecord { .. })),
            "{drive:?}: {result:?}"
        );
        assert_eq!(repo.minifactory_refs(), before);
    }
}

#[test]
fn a_drive_whose_number_was_never_allocated_is_refused_and_nothing_moves() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let before = repo.minifactory_refs();
    let result = store.writer().unwrap().activate_initiative(
        ini(1),
        head,
        Some(&initiative_drive_of(1, 1)),
        HUMAN_ACTOR,
    );
    assert!(
        matches!(result, Err(StoreError::NotAllocated { .. })),
        "{result:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
}

#[test]
fn initiative_drive_gives_none_the_one_and_the_lowest_of_two() {
    let repo = Repo::new();
    let store = repo.store();
    assert_eq!(store.initiative_drive(ini(1)).unwrap(), None);
    // Drives that are not the initiative's do not count.
    create_drive_record(&store, &Drive::for_mission(DriveId::new(1), mis(1)));
    create_drive_record(&store, &initiative_drive_of(2, 2));
    assert_eq!(store.initiative_drive(ini(1)).unwrap(), None);
    assert_eq!(
        store.initiative_drive(ini(2)).unwrap(),
        Some(DriveId::new(2))
    );
    create_drive_record(&store, &initiative_drive_of(5, 1));
    assert_eq!(
        store.initiative_drive(ini(1)).unwrap(),
        Some(DriveId::new(5))
    );
    create_drive_record(&store, &initiative_drive_of(4, 1));
    assert_eq!(
        store.initiative_drive(ini(1)).unwrap(),
        Some(DriveId::new(4))
    );
    // A cleaned one is found: it still is the initiative's drive.
    repo.write_history::<Drive>(
        &drive_ref(3),
        &[
            Record::Created(initiative_drive_of(3, 1)),
            Record::Event(DriveEvent::Cleaned { at: at(9) }),
        ],
    );
    assert_eq!(
        store.initiative_drive(ini(1)).unwrap(),
        Some(DriveId::new(3))
    );
}

// MIS-0091 milestone 3: an initiative gathers notes by link, written once at creation.

#[test]
fn an_initiative_with_links_is_stored_and_reads_back_equal_through_an_event() {
    let repo = Repo::new();
    let store = repo.store();
    assert_eq!(store.allocate::<InitiativeId>(HUMAN_ACTOR).unwrap(), ini(1));
    let gathering = initiative(1)
        .with_links(vec![
            "QST-0002".parse().unwrap(),
            "DBT-0001".parse().unwrap(),
        ])
        .unwrap();
    let head = store
        .append::<Initiative>(
            ini(1),
            None,
            &Record::Created(gathering.clone()),
            HUMAN_ACTOR,
        )
        .unwrap();
    store
        .append::<Initiative>(ini(1), Some(head), &activated(1), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert_eq!(read.snapshot.links, gathering.links);
    assert_eq!(read.snapshot.status, InitiativeStatus::Active);
    assert_eq!(store.verify::<Initiative>(ini(1)).unwrap(), None);
}

#[test]
fn an_initiative_with_a_link_the_model_refuses_is_not_stored() {
    let repo = Repo::new();
    let store = repo.store();
    store.allocate::<InitiativeId>(HUMAN_ACTOR).unwrap();
    for links in [
        vec!["MIS-0001".parse().unwrap()],
        vec!["DBT-0001".parse().unwrap(), "DBT-0001".parse().unwrap()],
    ] {
        let mut broken = initiative(1);
        broken.links = links;
        assert!(
            store
                .append::<Initiative>(ini(1), None, &Record::Created(broken), HUMAN_ACTOR)
                .is_err()
        );
        assert_eq!(repo.ref_target(&ref_of(ini(1))), None);
    }
}

#[test]
fn an_initiative_stored_before_links_reads_back_equal_and_is_rewritten_byte_for_byte() {
    let repo = Repo::new();
    let store = repo.store();
    created(&store);
    let read = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert_eq!(read.snapshot, initiative(1));
    assert_eq!(read.snapshot.links, []);
    // The snapshot file of the commit holds no `links` key.
    let tree = repo.git(&["ls-tree", "-r", &ref_of(ini(1))]);
    assert!(tree.contains("state.json"), "{tree}");
    let state = repo.git(&["show", &format!("{}:state.json", ref_of(ini(1)))]);
    assert!(!state.contains("links"), "{state}");
}

// ---------------------------------------------------------------------------------
// MIS-0094: an initiative's human gates are held by the store (DEC-0010, NB-0248).

const AGENTS: [Role; 5] = [
    Role::Author,
    Role::Coder,
    Role::Reviewer,
    Role::Fixer,
    Role::Steward,
];

fn abandoned(n: u32) -> RecordOf<Initiative> {
    event(|initiative| InitiativeEvent::Abandoned { initiative }, n)
}

#[track_caller]
fn assert_gate(result: Result<impl std::fmt::Debug, StoreError>, role: Role) {
    match result {
        Err(StoreError::WrongRecord { reason, .. }) => {
            assert!(reason.contains("DEC-0010"), "{role}: {reason}");
        }
        other => panic!("{role}: expected the gate, got {other:?}"),
    }
}

#[test]
fn an_agent_role_cannot_append_a_gate_event_of_an_initiative() {
    for role in AGENTS {
        let repo = Repo::new();
        let store = repo.store();
        let draft = created(&store);
        let before = refs_of(&repo.path);
        assert_gate(
            store.append::<Initiative>(ini(1), Some(draft), &activated(1), role),
            role,
        );
        assert_gate(
            store.append::<Initiative>(ini(1), Some(draft), &abandoned(1), role),
            role,
        );
        assert_eq!(refs_of(&repo.path), before, "{role}");

        let active = store
            .append::<Initiative>(ini(1), Some(draft), &activated(1), HUMAN_ACTOR)
            .unwrap();
        let before = refs_of(&repo.path);
        assert_gate(
            store.append::<Initiative>(ini(1), Some(active), &done(1), role),
            role,
        );
        assert_eq!(refs_of(&repo.path), before, "{role}");
    }
}

#[test]
fn an_agent_role_cannot_activate_an_initiative_with_or_without_a_drive() {
    for role in AGENTS {
        let repo = Repo::new();
        let store = repo.store();
        let head = created(&store);
        allocated_up_to(&store, DriveId::new(1));
        let drive = initiative_drive_of(1, 1);
        let before = refs_of(&repo.path);
        assert_gate(
            store
                .writer()
                .unwrap()
                .activate_initiative(ini(1), head, Some(&drive), role),
            role,
        );
        assert_gate(
            store
                .writer()
                .unwrap()
                .activate_initiative(ini(1), head, None, role),
            role,
        );
        assert_eq!(refs_of(&repo.path), before, "{role}");
        assert_eq!(repo.ref_target(&drive_ref(1)), None, "{role}");
    }
}

#[test]
fn the_human_still_moves_the_gates_and_every_role_still_creates_a_draft() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let active = store
        .append::<Initiative>(ini(1), Some(head), &activated(1), HUMAN_ACTOR)
        .unwrap();
    store
        .append::<Initiative>(ini(1), Some(active), &done(1), HUMAN_ACTOR)
        .unwrap();
    let head = {
        allocated_up_to(&store, ini(2));
        store
            .append::<Initiative>(ini(2), None, &Record::Created(initiative(2)), HUMAN_ACTOR)
            .unwrap()
    };
    store
        .append::<Initiative>(ini(2), Some(head), &abandoned(2), HUMAN_ACTOR)
        .unwrap();

    for (n, role) in (3..).zip(AGENTS) {
        allocated_up_to(&store, ini(n));
        store
            .append::<Initiative>(ini(n), None, &Record::Created(initiative(n)), role)
            .unwrap();
        let read = store.read::<Initiative>(ini(n)).unwrap().unwrap();
        assert_eq!(read.snapshot.status, InitiativeStatus::Draft, "{role}");
    }
}
