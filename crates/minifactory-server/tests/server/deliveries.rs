//! MIS-0177: the server judges deliveries and initiatives with the model's gates: any
//! role writes a draft, only the human moves it on, and an agent records a reading of a
//! measure.

use minifactory_model::{
    DecisionId, Delivery, DeliveryEvent, DeliveryId, DeliveryStatus, EntityId, HumanForm,
    Initiative, InitiativeEvent, InitiativeId, InitiativeStatus, Origin, Role, Timestamp,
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

fn sin() -> InitiativeId {
    InitiativeId::new(1)
}

fn delivery() -> Definition {
    Definition::Delivery(Delivery::new(dlv(), "Title", "Goal", Origin::Steward, None).unwrap())
}

fn initiative() -> Definition {
    let at = Timestamp::from_unix_seconds;
    Definition::Initiative(
        Initiative::new(sin(), "Title", "Why", "Minutes", 5, (at(1), at(2))).unwrap(),
    )
}

fn all_moves(definition: &Definition) -> Vec<Event> {
    let decision = DecisionId::new(3);
    match definition {
        Definition::Delivery(_) => vec![
            DeliveryEvent::Planned {
                delivery: dlv(),
                decision,
            },
            DeliveryEvent::Activated { delivery: dlv() },
            DeliveryEvent::ReviewRequested { delivery: dlv() },
            DeliveryEvent::Done { delivery: dlv() },
            DeliveryEvent::Abandoned { delivery: dlv() },
        ]
        .into_iter()
        .map(Event::Delivery)
        .collect(),
        Definition::Research(_) | Definition::Bench(_) => Vec::new(),
        Definition::Initiative(_) => vec![
            InitiativeEvent::Planned {
                initiative: sin(),
                decision,
            },
            InitiativeEvent::Activated { initiative: sin() },
            InitiativeEvent::ReviewRequested { initiative: sin() },
            InitiativeEvent::Achieved { initiative: sin() },
            InitiativeEvent::Dropped { initiative: sin() },
        ]
        .into_iter()
        .map(Event::Initiative)
        .collect(),
        Definition::Mission(_)
        | Definition::Milestone(_)
        | Definition::Fix(_)
        | Definition::Decision(_)
        | Definition::Drive(_)
        | Definition::Session(_)
        | Definition::Question(_)
        | Definition::Debt(_)
        | Definition::Defect(_)
        | Definition::Risk(_)
        | Definition::Note(_)
        | Definition::Trap(_)
        | Definition::Alert(_)
        | Definition::Ticket(_)
        | Definition::Product(_)
        | Definition::Architecture(_) => Vec::new(),
    }
}

/// Every move is refused with the gate's reason, not an out-of-order one: the gate is
/// judged before the life cycle.
fn refused_every_move(definition: &Definition, role: Role) {
    let draft = judge::create(definition, HUMAN).unwrap();
    for event in all_moves(definition) {
        let error = judge::append(&draft, &event, role).unwrap_err().to_string();
        assert!(
            error.contains("by the human alone"),
            "{role} {event:?}: {error}"
        );
    }
}

macro_rules! per_role {
    ($($name:ident: $role:expr),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                refused_every_move(&delivery(), $role);
                refused_every_move(&initiative(), $role);
            }
        )+
    };
}

per_role! {
    the_author_is_refused_every_move: Role::Author,
    the_coder_is_refused_every_move: Role::Coder,
    the_reviewer_is_refused_every_move: Role::Reviewer,
    the_fixer_is_refused_every_move: Role::Fixer,
    the_steward_is_refused_every_move: Role::Steward,
}

#[test]
fn an_agent_writes_a_draft_delivery_and_the_steward_no_initiative() {
    for role in AGENTS.into_iter().chain([HUMAN]) {
        assert!(judge::create(&delivery(), role).is_ok(), "{role}");
        assert_eq!(
            judge::create(&initiative(), role).is_ok(),
            role != Role::Steward,
            "{role}"
        );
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
        Event::Initiative(InitiativeEvent::Measured {
            initiative: sin(),
            value,
            at: Timestamp::from_unix_seconds(1),
        })
    };
    assert!(judge::append(&entity, &reading(9), Role::Coder).is_err());
    for event in [
        InitiativeEvent::Planned {
            initiative: sin(),
            decision: DecisionId::new(3),
        },
        InitiativeEvent::Activated { initiative: sin() },
    ] {
        entity = judge::append(&entity, &Event::Initiative(event), HUMAN).unwrap();
    }
    entity = judge::append(&entity, &reading(9), Role::Coder).unwrap();
    entity = judge::append(&entity, &reading(7), Role::Steward).unwrap();
    let Entity::Initiative(snapshot) = entity else {
        panic!("not a strategic initiative");
    };
    assert_eq!(snapshot.status, InitiativeStatus::Active);
    assert_eq!(snapshot.current(), Some(7));
    assert_eq!(snapshot.history.len(), 2);
}

#[test]
fn a_drive_of_scope_delivery_is_created_and_reads_back_with_its_delivery() {
    let drive = minifactory_model::Drive::for_delivery(minifactory_model::DriveId::new(1), dlv());
    let entity = judge::create(&Definition::Drive(drive.clone()), HUMAN).unwrap();
    let Entity::Drive(read) = entity else {
        panic!("not a drive");
    };
    assert_eq!(read.scope, minifactory_model::Scope::Delivery);
    assert_eq!(read.delivery, Some(dlv()));
    assert_eq!(read, drive);
    let text = serde_json::to_string(&read).unwrap();
    assert!(text.contains("\"scope\":\"delivery\""), "{text}");
}
