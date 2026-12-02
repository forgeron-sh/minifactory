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
