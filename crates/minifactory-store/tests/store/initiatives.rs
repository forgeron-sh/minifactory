//! MIS-0074 milestone 2: initiatives are stored like every other kind (DEC-0009,
//! DEC-0047): one ref per initiative under its identifier, a counter, the snapshot of each
//! commit equal to the replay of its history, and sync carrying their refs.

use minifactory_model::{
    EntityId, EntityKind, Initiative, InitiativeEvent, InitiativeId, MissionId, Refusal, Snapshot,
};
use minifactory_store::layout::{self, Named, counter_ref, ref_of};
use minifactory_store::{Head, Record, RecordOf, Store, StoreError};

use crate::common::*;

fn ini(n: u32) -> InitiativeId {
    InitiativeId::new(n)
}

fn initiative(n: u32) -> Initiative {
    Initiative::new(ini(n), "Greetings", "Say hello.", at(1_000)).unwrap()
}

fn added(n: u32) -> RecordOf<Initiative> {
    Record::Event(InitiativeEvent::MissionAdded { mission: mis(n) })
}

fn removed(n: u32) -> RecordOf<Initiative> {
    Record::Event(InitiativeEvent::MissionRemoved { mission: mis(n) })
}

/// INI-0001 allocated and created through the store.
fn created(store: &Store) -> Head {
    assert_eq!(store.allocate::<InitiativeId>(HUMAN_ACTOR).unwrap(), ini(1));
    store
        .append::<Initiative>(ini(1), None, &Record::Created(initiative(1)), HUMAN_ACTOR)
        .unwrap()
}

#[test]
fn an_initiative_lives_at_its_ref_and_its_counter() {
    assert_eq!(layout::folder(EntityKind::Initiative), "initiatives");
    assert_eq!(ref_of(ini(1)), "refs/minifactory/initiatives/INI-0001");
    assert_eq!(
        counter_ref(EntityKind::Initiative),
        "refs/minifactory/counters/initiatives"
    );
    assert_eq!(
        layout::named("refs/minifactory/initiatives/INI-0001"),
        Some(Named::Entity(EntityId::Initiative(ini(1))))
    );
    assert_eq!(
        layout::named("refs/minifactory/counters/initiatives"),
        Some(Named::Counter(EntityKind::Initiative))
    );
    // An initiative's identifier in another kind's folder, and another's in initiatives/.
    assert_eq!(layout::named("refs/minifactory/questions/INI-0001"), None);
    assert_eq!(layout::named("refs/minifactory/initiatives/QST-0001"), None);

    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    assert_eq!(
        repo.ref_target("refs/minifactory/initiatives/INI-0001"),
        Some(head.to_string())
    );
    assert!(
        repo.ref_target("refs/minifactory/counters/initiatives")
            .is_some()
    );
    // Its own counter: other kinds still start at 1.
    assert_eq!(store.allocate::<InitiativeId>(HUMAN_ACTOR).unwrap(), ini(2));
    assert_eq!(store.allocate::<MissionId>(HUMAN_ACTOR).unwrap(), mis(1));
}

#[test]
fn allocate_create_add_and_remove_round_trip() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let read = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert_eq!(read.head, head);
    assert_eq!(read.snapshot, initiative(1));

    let head = store
        .append::<Initiative>(ini(1), Some(head), &added(2), HUMAN_ACTOR)
        .unwrap();
    let head = store
        .append::<Initiative>(ini(1), Some(head), &added(1), HUMAN_ACTOR)
        .unwrap();
    let head = store
        .append::<Initiative>(ini(1), Some(head), &removed(2), HUMAN_ACTOR)
        .unwrap();
    let expected = initiative(1)
        .replay(&[
            InitiativeEvent::MissionAdded { mission: mis(2) },
            InitiativeEvent::MissionAdded { mission: mis(1) },
            InitiativeEvent::MissionRemoved { mission: mis(2) },
        ])
        .unwrap();
    let read = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert_eq!(read.head, head);
    assert_eq!(read.snapshot, expected);
    assert_eq!(read.snapshot.missions, [mis(1)]);
    assert_eq!(store.replay::<Initiative>(ini(1)).unwrap(), Some(expected));
    assert_eq!(store.verify::<Initiative>(ini(1)).unwrap(), None);
    assert_eq!(
        store.history::<Initiative>(ini(1)).unwrap(),
        vec![
            Record::Created(initiative(1)),
            added(2),
            added(1),
            removed(2)
        ]
    );
    let log = store.log::<Initiative>(ini(1)).unwrap();
    assert_eq!(log.len(), 4);
    assert_eq!(log[3].head, head);
    assert_eq!(store.list::<InitiativeId>().unwrap().ids, [ini(1)]);
}

#[test]
fn a_creation_holds_no_mission_whatever_its_definition_says() {
    let repo = Repo::new();
    let store = repo.store();
    allocated_up_to(&store, ini(1));
    let mut definition = initiative(1);
    definition.missions = vec![mis(1)];
    store
        .append::<Initiative>(ini(1), None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert!(read.snapshot.missions.is_empty());
    assert_eq!(store.verify::<Initiative>(ini(1)).unwrap(), None);
}

#[test]
fn a_refused_event_writes_nothing() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created(&store);
    let head = store
        .append::<Initiative>(ini(1), Some(head), &added(1), HUMAN_ACTOR)
        .unwrap();
    let before = repo.minifactory_refs();

    let twice = store
        .append::<Initiative>(ini(1), Some(head.clone()), &added(1), HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(
        twice,
        StoreError::Refused(Refusal::InitiativeHoldsMission { .. })
    ));
    let absent = store
        .append::<Initiative>(ini(1), Some(head), &removed(2), HUMAN_ACTOR)
        .unwrap_err();
    assert!(matches!(
        absent,
        StoreError::Refused(Refusal::InitiativeLacksMission { .. })
    ));
    assert_eq!(repo.minifactory_refs(), before);
}

#[test]
fn an_initiative_reaches_a_second_clone_through_sync() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let head = created(&store);
    store
        .append::<Initiative>(ini(1), Some(head), &added(1), HUMAN_ACTOR)
        .unwrap();
    store.sync("origin").unwrap();

    let other_path = pair.second_clone();
    let other = Store::open(&other_path).unwrap();
    assert_eq!(other.read::<Initiative>(ini(1)).unwrap(), None);
    other.sync("origin").unwrap();
    let here = store.read::<Initiative>(ini(1)).unwrap().unwrap();
    let there = other.read::<Initiative>(ini(1)).unwrap().unwrap();
    assert_eq!(there, here);
    assert_eq!(there.snapshot.missions, [mis(1)]);
    assert_eq!(other.verify::<Initiative>(ini(1)).unwrap(), None);
    // The counter came too: the other clone takes the next number.
    assert_eq!(other.allocate::<InitiativeId>(HUMAN_ACTOR).unwrap(), ini(2));
    assert_eq!(
        refs_of(&other_path)
            .into_iter()
            .filter(|(name, _)| name.contains("initiatives"))
            .count(),
        2
    );
}
