//! MIS-0177: the server judges deliveries and strategic initiatives with the model's
//! gates: any role writes a draft, only the human moves it on, and an agent records a
//! reading of a measure.

use minifactory_model::{
    DecisionId, Delivery, DeliveryEvent, DeliveryId, DeliveryStatus, EntityId, HumanForm, Origin,
    Role, StrategicEvent, StrategicInitiative, StrategicInitiativeId, StrategicStatus, Timestamp,
};
use minifactory_protocol::{Definition, Entity, Event};
use minifactory_server::judge;

const AGENTS: [Role; 5] = [
    Role::Author,
    Role::Coder,
    Role::Reviewer,
    Role::Fixer,
    Role::Steward,
];
const HUMAN: Role = Role::Human(HumanForm::Terminal);

fn dlv() -> DeliveryId {
    DeliveryId::new(1)
}

fn sin() -> StrategicInitiativeId {
    StrategicInitiativeId::new(1)
}

fn delivery() -> Definition {
    Definition::Delivery(Delivery::new(dlv(), "Title", "Goal", Origin::Steward, None).unwrap())
}

fn initiative() -> Definition {
    let at = Timestamp::from_unix_seconds;
    Definition::StrategicInitiative(
        StrategicInitiative::new(sin(), "Title", "Why", "Minutes", 5, (at(1), at(2))).unwrap(),
    )
}

#[test]
fn any_role_writes_a_draft_of_each_kind() {
    for role in AGENTS.into_iter().chain([HUMAN]) {
        for definition in [delivery(), initiative()] {
            assert!(judge::create(&definition, role).is_ok(), "{role}");
        }
    }
}

#[test]
fn each_agent_role_is_refused_each_move_of_each_kind() {
    let moves = |definition: &Definition| -> Vec<Event> {
        match definition {
            Definition::Delivery(_) => vec![
                Event::Delivery(DeliveryEvent::Planned {
                    delivery: dlv(),
                    decision: DecisionId::new(3),
                }),
                Event::Delivery(DeliveryEvent::Abandoned { delivery: dlv() }),
            ],
            Definition::StrategicInitiative(_) => vec![
                Event::StrategicInitiative(StrategicEvent::Planned {
                    initiative: sin(),
                    decision: DecisionId::new(3),
                }),
                Event::StrategicInitiative(StrategicEvent::Dropped { initiative: sin() }),
            ],
            _ => Vec::new(),
        }
    };
    for definition in [delivery(), initiative()] {
        let draft = judge::create(&definition, HUMAN).unwrap();
        for role in AGENTS {
            for event in moves(&definition) {
                assert!(
                    judge::append(&draft, &event, role).is_err(),
                    "{role} {event:?}"
                );
            }
        }
        for event in moves(&definition) {
            assert!(judge::append(&draft, &event, HUMAN).is_ok(), "{event:?}");
        }
    }
}

#[test]
fn a_delivery_goes_through_its_life_cycle_for_the_human() {
    let mut entity = judge::create(&delivery(), HUMAN).unwrap();
    for event in [
        DeliveryEvent::Planned {
            delivery: dlv(),
            decision: DecisionId::new(3),
        },
        DeliveryEvent::Activated { delivery: dlv() },
        DeliveryEvent::ReviewRequested { delivery: dlv() },
        DeliveryEvent::Done { delivery: dlv() },
    ] {
        entity = judge::append(&entity, &Event::Delivery(event), HUMAN).unwrap();
    }
    let Entity::Delivery(done) = entity else {
        panic!("not a delivery");
    };
    assert_eq!(done.status, DeliveryStatus::Done);
    assert_eq!(EntityId::Delivery(done.id).to_string(), "DLV-0001");
}

#[test]
fn an_agent_records_a_reading_of_an_active_initiative_and_the_history_grows() {
    let mut entity = judge::create(&initiative(), HUMAN).unwrap();
    let reading = |value| {
        Event::StrategicInitiative(StrategicEvent::Measured {
            initiative: sin(),
            value,
            at: Timestamp::from_unix_seconds(1),
        })
    };
    assert!(judge::append(&entity, &reading(9), Role::Coder).is_err());
    for event in [
        StrategicEvent::Planned {
            initiative: sin(),
            decision: DecisionId::new(3),
        },
        StrategicEvent::Activated { initiative: sin() },
    ] {
        entity = judge::append(&entity, &Event::StrategicInitiative(event), HUMAN).unwrap();
    }
    entity = judge::append(&entity, &reading(9), Role::Coder).unwrap();
    entity = judge::append(&entity, &reading(7), Role::Steward).unwrap();
    let Entity::StrategicInitiative(snapshot) = entity else {
        panic!("not a strategic initiative");
    };
    assert_eq!(snapshot.status, StrategicStatus::Active);
    assert_eq!(snapshot.current(), Some(7));
    assert_eq!(snapshot.history.len(), 2);
}
