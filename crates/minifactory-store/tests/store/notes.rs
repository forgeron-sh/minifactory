//! MIS-0077 milestone 1: the six note types are stored like every other kind (DEC-0009,
//! DEC-0046): one ref per note, a counter, a snapshot equal to the replay of its
//! history, sync carrying the refs, and a fetch flagging a ref whose snapshot is not its
//! replay. Each test runs once per type, through the trait below.

use std::fmt::Debug;

use minifactory_model::alert::{Alert, AlertEvent};
use minifactory_model::debt::{Debt, DebtEvent};
use minifactory_model::defect::{Defect, DefectEvent};
use minifactory_model::note::{
    Actor, Effort, Evidence, Level, NoteAuthor, NoteLink, NoteScope, Priority, SessionPlace,
    Severity,
};
use minifactory_model::plain_note::{Note, NoteEvent};
use minifactory_model::risk::{Risk, RiskEvent};
use minifactory_model::trap::{Trap, TrapEvent};
use minifactory_model::{
    AlertId, DebtId, DefectId, Drive, EntityId, MissionId, NoteId, NumberedId, RiskId, Role,
    SessionId, TrapId,
};
use minifactory_store::layout::{self, ref_of};
use minifactory_store::{Record, RecordOf, Store, StoreError, Stored, Stray, StrayReason};

use crate::common::*;

const WRITTEN: u64 = 1_000_000;

/// What the tests need of a note type: a note as written, the events of each path of its
/// life, and one event the model refuses to a fresh note.
trait Kind:
    Stored<Definition = Self, Id: Debug, Event: Clone + PartialEq + Debug> + PartialEq + Debug + Clone
{
    fn written(n: u32) -> Self;
    /// Paths of events, each from a fresh note; together they hold every event.
    fn paths() -> Vec<Vec<Self::Event>>;
    /// An event refused to a fresh note whatever its time.
    fn refused() -> Self::Event;
}

fn id<K: Kind>(n: u32) -> K::Id {
    K::Id::from_number(n)
}

fn author() -> NoteAuthor {
    NoteAuthor {
        role: Role::Reviewer,
        session: Some(SessionId::new(1)),
    }
}

fn scope() -> NoteScope {
    NoteScope::Mission(MissionId::new(1))
}

fn links() -> Vec<NoteLink> {
    vec![NoteLink::Entity(EntityId::Mission(MissionId::new(1)))]
}

fn t(offset: u64) -> minifactory_model::Timestamp {
    at(WRITTEN + offset)
}

const HUMAN: Role = Role::Human(minifactory_model::HumanForm::Terminal);

impl Kind for Debt {
    fn written(n: u32) -> Self {
        Debt::write(
            DebtId::new(n),
            "Rename the helper",
            "",
            scope(),
            author(),
            Some(SessionPlace {
                mission: MissionId::new(1),
                initiative: None,
            }),
            links(),
            Priority::Medium,
            Effort::S,
            t(0),
        )
        .unwrap()
    }
    fn paths() -> Vec<Vec<DebtEvent>> {
        vec![
            vec![
                DebtEvent::FixClaimed {
                    by: Role::Coder,
                    at: t(1),
                    link: NoteLink::Entity(EntityId::Milestone(mil(1))),
                },
                DebtEvent::Fixed {
                    by: Role::Reviewer,
                    at: t(2),
                },
                DebtEvent::MovedToProject {
                    by: HUMAN,
                    at: t(3),
                },
            ],
            vec![DebtEvent::Obsoleted {
                by: Role::Reviewer,
                at: t(1),
                reason: "gone".to_owned(),
            }],
        ]
    }
    fn refused() -> DebtEvent {
        DebtEvent::Fixed {
            by: Role::Coder,
            at: t(1),
        }
    }
}

impl Kind for Defect {
    fn written(n: u32) -> Self {
        Defect::write(
            DefectId::new(n),
            "Off by one",
            "",
            scope(),
            author(),
            Some(SessionPlace {
                mission: MissionId::new(1),
                initiative: None,
            }),
            links(),
            Severity::Medium,
            Effort::S,
            Evidence::Reproduced,
            Actor::NormalUse,
            t(0),
        )
        .unwrap()
    }
    fn paths() -> Vec<Vec<DefectEvent>> {
        vec![
            vec![
                DefectEvent::FixClaimed {
                    by: Role::Fixer,
                    at: t(1),
                    link: NoteLink::Entity(EntityId::Milestone(mil(1))),
                },
                DefectEvent::Fixed {
                    by: Role::Reviewer,
                    at: t(2),
                },
                DefectEvent::MovedToProject {
                    by: HUMAN,
                    at: t(3),
                },
            ],
            vec![DefectEvent::Obsoleted {
                by: HUMAN,
                at: t(1),
                reason: "gone".to_owned(),
            }],
        ]
    }
    fn refused() -> DefectEvent {
        DefectEvent::Fixed {
            by: Role::Coder,
            at: t(1),
        }
    }
}

impl Kind for Risk {
    fn written(n: u32) -> Self {
        Risk::write(
            RiskId::new(n),
            "Slow on big repos",
            "",
            scope(),
            author(),
            Some(SessionPlace {
                mission: MissionId::new(1),
                initiative: None,
            }),
            links(),
            Severity::Medium,
            Actor::NormalUse,
            t(0),
        )
        .unwrap()
    }
    fn paths() -> Vec<Vec<RiskEvent>> {
        vec![
            vec![
                RiskEvent::Mitigated {
                    by: Role::Reviewer,
                    at: t(1),
                },
                RiskEvent::MovedToProject {
                    by: HUMAN,
                    at: t(2),
                },
            ],
            vec![RiskEvent::Accepted {
                by: HUMAN,
                at: t(1),
            }],
            vec![RiskEvent::Obsoleted {
                by: Role::Reviewer,
                at: t(1),
                reason: "gone".to_owned(),
            }],
        ]
    }
    fn refused() -> RiskEvent {
        RiskEvent::Accepted {
            by: Role::Reviewer,
            at: t(1),
        }
    }
}

impl Kind for Note {
    fn written(n: u32) -> Self {
        Note::write(
            NoteId::new(n),
            "Worth knowing",
            "",
            scope(),
            author(),
            Some(SessionPlace {
                mission: MissionId::new(1),
                initiative: None,
            }),
            links(),
            t(0),
        )
        .unwrap()
    }
    fn paths() -> Vec<Vec<NoteEvent>> {
        vec![vec![
            NoteEvent::Archived {
                by: Role::Reviewer,
                at: t(1),
            },
            NoteEvent::MovedToProject {
                by: HUMAN,
                at: t(2),
            },
        ]]
    }
    fn refused() -> NoteEvent {
        NoteEvent::Archived {
            by: Role::Coder,
            at: t(1),
        }
    }
}

impl Kind for Trap {
    fn written(n: u32) -> Self {
        Trap::write(
            TrapId::new(n),
            "Careful with the lock",
            "",
            scope(),
            author(),
            Some(SessionPlace {
                mission: MissionId::new(1),
                initiative: None,
            }),
            links(),
            t(0),
        )
        .unwrap()
    }
    fn paths() -> Vec<Vec<TrapEvent>> {
        vec![vec![
            TrapEvent::Obsoleted {
                by: Role::Reviewer,
                at: t(1),
                reason: "gone".to_owned(),
            },
            TrapEvent::MovedToProject {
                by: HUMAN,
                at: t(2),
            },
        ]]
    }
    fn refused() -> TrapEvent {
        TrapEvent::Obsoleted {
            by: Role::Coder,
            at: t(1),
            reason: "gone".to_owned(),
        }
    }
}

impl Kind for Alert {
    fn written(n: u32) -> Self {
        Alert::write(
            AlertId::new(n),
            "Disk almost full",
            "",
            scope(),
            author(),
            Some(SessionPlace {
                mission: MissionId::new(1),
                initiative: None,
            }),
            links(),
            Level::Warning,
            t(0),
        )
        .unwrap()
    }
    fn paths() -> Vec<Vec<AlertEvent>> {
        vec![vec![
            AlertEvent::Acknowledged {
                by: HUMAN,
                at: t(1),
            },
            AlertEvent::Closed {
                by: HUMAN,
                at: t(2),
            },
            AlertEvent::MovedToProject {
                by: Role::Reviewer,
                at: t(3),
            },
        ]]
    }
    fn refused() -> AlertEvent {
        AlertEvent::Acknowledged {
            by: Role::Reviewer,
            at: t(1),
        }
    }
}

/// Note number `n` allocated and created through the store.
fn created<K: Kind>(store: &Store, n: u32) -> minifactory_store::Head {
    assert_eq!(store.allocate::<K::Id>(HUMAN_ACTOR).unwrap(), id::<K>(n));
    store
        .append::<K>(
            id::<K>(n),
            None,
            &Record::Created(K::written(n)),
            HUMAN_ACTOR,
        )
        .unwrap()
}

fn lives_at_its_ref_and_counter<K: Kind>() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created::<K>(&store, 1);
    let name = ref_of(id::<K>(1));
    assert_eq!(
        name,
        format!(
            "refs/minifactory/{}/{}",
            layout::folder(K::Id::KIND),
            id::<K>(1)
        )
    );
    assert_eq!(repo.ref_target(&name), Some(head.to_string()));
    assert!(repo.ref_target(&layout::counter_ref(K::Id::KIND)).is_some());
    // Its own counter: another kind still starts at 1.
    assert_eq!(store.allocate::<K::Id>(HUMAN_ACTOR).unwrap(), id::<K>(2));
    assert_eq!(
        store
            .allocate::<minifactory_model::DecisionId>(HUMAN_ACTOR)
            .unwrap(),
        minifactory_model::DecisionId::new(1)
    );
}

fn allocate_create_and_every_event<K: Kind>() {
    let repo = Repo::new();
    let store = repo.store();
    let paths = K::paths();
    for (index, path) in paths.iter().enumerate() {
        let n = u32::try_from(index).unwrap() + 1;
        let mut head = created::<K>(&store, n);
        let mut expected = K::written(n);
        let mut records: Vec<RecordOf<K>> = vec![Record::Created(K::written(n))];
        assert_eq!(
            store.read::<K>(id::<K>(n)).unwrap().unwrap().snapshot,
            expected
        );
        for event in path {
            let record = Record::Event(event.clone());
            head = store
                .append::<K>(id::<K>(n), Some(head), &record, HUMAN_ACTOR)
                .unwrap();
            expected = expected.apply(event).unwrap();
            records.push(record);
            let read = store.read::<K>(id::<K>(n)).unwrap().unwrap();
            assert_eq!(read.head, head);
            assert_eq!(read.snapshot, expected);
            assert_eq!(
                store.replay::<K>(id::<K>(n)).unwrap(),
                Some(expected.clone())
            );
        }
        assert_ne!(expected, K::written(n), "the path moves the note");
        assert_eq!(store.verify::<K>(id::<K>(n)).unwrap(), None);
        assert_eq!(store.history::<K>(id::<K>(n)).unwrap(), records);
        assert_eq!(store.log::<K>(id::<K>(n)).unwrap().len(), records.len());
    }
    let listed = store.list::<K::Id>().unwrap();
    assert_eq!(listed.ids.len(), paths.len());
}

fn a_creation_is_in_its_first_status<K: Kind>() {
    let repo = Repo::new();
    let store = repo.store();
    assert_eq!(store.allocate::<K::Id>(HUMAN_ACTOR).unwrap(), id::<K>(1));
    // The first path without its last event, the move to the project scope, which a
    // creation does not reset: a claim or a status record, and a later status.
    let mut path = K::paths().remove(0);
    path.pop();
    let moved = K::written(1).replay(&path).unwrap();
    assert_ne!(moved, K::written(1));
    store
        .append::<K>(id::<K>(1), None, &Record::Created(moved), HUMAN_ACTOR)
        .unwrap();
    let read = store.read::<K>(id::<K>(1)).unwrap().unwrap().snapshot;
    assert_eq!(read, K::written(1));
    assert_eq!(store.verify::<K>(id::<K>(1)).unwrap(), None);
}

fn a_refused_event_and_a_stale_head_change_nothing<K: Kind>() {
    let repo = Repo::new();
    let store = repo.store();
    let head = created::<K>(&store, 1);
    let before = repo.minifactory_refs();
    let refused = store.append::<K>(
        id::<K>(1),
        Some(head),
        &Record::Event(K::refused()),
        HUMAN_ACTOR,
    );
    assert!(
        matches!(refused, Err(StoreError::Refused(_))),
        "{refused:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);

    // A good event after the head read, then another after the stale head.
    let first = K::paths().remove(0).remove(0);
    let moved = store
        .append::<K>(
            id::<K>(1),
            Some(head),
            &Record::Event(first.clone()),
            HUMAN_ACTOR,
        )
        .unwrap();
    let before = repo.minifactory_refs();
    let stale = store.append::<K>(id::<K>(1), Some(head), &Record::Event(first), HUMAN_ACTOR);
    assert!(
        matches!(stale, Err(StoreError::Conflict { .. })),
        "{stale:?}"
    );
    assert_eq!(repo.minifactory_refs(), before);
    assert_eq!(store.read::<K>(id::<K>(1)).unwrap().unwrap().head, moved);
}

fn notes_are_listed_with_their_strays<K: Kind>() {
    let repo = Repo::new();
    let store = repo.store();
    created::<K>(&store, 1);
    let folder = layout::folder(K::Id::KIND);
    let other = ref_of(id::<K>(2));
    repo.write_history::<Drive>(&other, &drive_history(1));
    let prefix = id::<K>(1).to_string();
    let prefix = prefix.split('-').next().unwrap().to_owned();
    let misnamed = format!("refs/minifactory/{folder}/{prefix}-2");
    let head = repo.ref_target(&ref_of(id::<K>(1))).unwrap();
    repo.git(&["update-ref", &misnamed, &head]);
    let listing = store.list::<K::Id>().unwrap();
    assert_eq!(listing.ids, vec![id::<K>(1)]);
    assert_eq!(
        listing.strays,
        vec![
            Stray {
                reference: other,
                reason: StrayReason::OtherEntity,
            },
            Stray {
                reference: misnamed,
                reason: StrayReason::Misnamed,
            },
        ]
    );
}

fn a_note_reaches_a_second_clone<K: Kind>() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let head = created::<K>(&store, 1);
    let first = K::paths().remove(0).remove(0);
    store
        .append::<K>(id::<K>(1), Some(head), &Record::Event(first), HUMAN_ACTOR)
        .unwrap();
    store.push("origin").unwrap();

    let other_path = pair.second_clone();
    let other = Store::open(&other_path).unwrap();
    // The clone started after the push already holds it; a fetch changes nothing.
    let fetched = other.fetch("origin").unwrap();
    assert_eq!(fetched.tampered, []);
    let here = store.read::<K>(id::<K>(1)).unwrap().unwrap();
    let there = other.read::<K>(id::<K>(1)).unwrap().unwrap();
    assert_eq!(there, here);
    assert_eq!(other.verify::<K>(id::<K>(1)).unwrap(), None);
    // The counter came too.
    assert_eq!(other.allocate::<K::Id>(HUMAN_ACTOR).unwrap(), id::<K>(2));
}

fn a_fetch_flags_a_state_changed_by_hand<K: Kind>() {
    let pair = Pair::new();
    let store = Store::open(&pair.clone).unwrap();
    let created = created::<K>(&store, 1);
    store.push("origin").unwrap();
    let other = pair.second_clone();
    let fetching = Store::open(&other).unwrap();
    assert_eq!(fetching.fetch("origin").unwrap().tampered, []);

    // By hand, on top of the creation: an event that is in the history, and a
    // state.json whose title is not what the history makes. Both parse and validate.
    let event = K::paths().remove(0).remove(0);
    let mut state = serde_json::to_value(K::written(1).apply(&event).unwrap()).unwrap();
    state["base"]["title"] = serde_json::Value::from("Edited by hand");
    let tampered = write_commit_at(
        &pair.clone,
        &ref_of(id::<K>(1)),
        Some(&created.to_string()),
        &serde_json::to_string(&Record::<K::Definition, K::Event>::Event(event)).unwrap(),
        &serde_json::to_string(&state).unwrap(),
        "edited by hand",
    );
    store.push("origin").unwrap();

    let fetched = fetching.fetch("origin").unwrap();
    assert_eq!(fetched.tampered.len(), 1, "{:?}", fetched.tampered);
    assert_eq!(fetched.tampered[0].reference, ref_of(id::<K>(1)));
    let reason = &fetched.tampered[0].reason;
    assert!(!reason.is_empty() && !reason.contains('\n'), "{reason}");
    // Reported, not refused: the clone holds what the authority holds.
    assert_eq!(git(&other, &["rev-parse", &ref_of(id::<K>(1))]), tampered);
}

macro_rules! per_type {
    ($($module:ident: $kind:ty),* $(,)?) => {$(
        mod $module {
            use super::*;

            #[test]
            fn lives_at_its_ref_and_counter() {
                super::lives_at_its_ref_and_counter::<$kind>();
            }

            #[test]
            fn allocate_create_and_every_event() {
                super::allocate_create_and_every_event::<$kind>();
            }

            #[test]
            fn a_creation_is_in_its_first_status() {
                super::a_creation_is_in_its_first_status::<$kind>();
            }

            #[test]
            fn a_refused_event_and_a_stale_head_change_nothing() {
                super::a_refused_event_and_a_stale_head_change_nothing::<$kind>();
            }

            #[test]
            fn notes_are_listed_with_their_strays() {
                super::notes_are_listed_with_their_strays::<$kind>();
            }

            #[test]
            fn a_note_reaches_a_second_clone() {
                super::a_note_reaches_a_second_clone::<$kind>();
            }

            #[test]
            fn a_fetch_flags_a_state_changed_by_hand() {
                super::a_fetch_flags_a_state_changed_by_hand::<$kind>();
            }
        }
    )*};
}

per_type! {
    debt: Debt,
    defect: Defect,
    risk: Risk,
    note: Note,
    trap: Trap,
    alert: Alert,
}
