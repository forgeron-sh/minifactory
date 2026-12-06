//! MIS-0177: the delivery, its life cycle and its human gates.

use super::*;
use crate::role::Role;
use crate::stored::{Record, Stored};

fn dlv() -> DeliveryId {
    DeliveryId::new(1)
}

fn draft() -> Delivery {
    Delivery::new(
        dlv(),
        "Typed notes",
        "Notes keep their kind.",
        Origin::Human,
        None,
    )
    .unwrap()
}

fn in_status(status: DeliveryStatus) -> Delivery {
    Delivery { status, ..draft() }
}

fn events() -> [DeliveryEvent; 5] {
    [
        DeliveryEvent::Planned {
            delivery: dlv(),
            decision: DecisionId::new(7),
        },
        DeliveryEvent::Activated { delivery: dlv() },
        DeliveryEvent::ReviewRequested { delivery: dlv() },
        DeliveryEvent::Done { delivery: dlv() },
        DeliveryEvent::Abandoned { delivery: dlv() },
    ]
}

#[test]
fn a_new_delivery_is_a_draft_with_its_origin_and_no_plan() {
    let delivery = Delivery::new(dlv(), "T", "G", Origin::Triage, None).unwrap();
    assert_eq!(delivery.status, DeliveryStatus::Draft);
    assert_eq!(delivery.origin, Origin::Triage);
    assert_eq!(delivery.plan, None);
}

#[test]
fn a_blank_goal_is_refused() {
    assert!(Delivery::new(dlv(), "T", " ", Origin::Human, None).is_err());
}

#[test]
fn only_the_life_cycle_pairs_are_allowed() {
    let path = [
        DeliveryStatus::Draft,
        DeliveryStatus::Planned,
        DeliveryStatus::Active,
        DeliveryStatus::Review,
        DeliveryStatus::Done,
    ];
    for status in DeliveryStatus::ALL {
        for event in events() {
            let expected = match event.status().unwrap() {
                DeliveryStatus::Abandoned => {
                    !matches!(status, DeliveryStatus::Done | DeliveryStatus::Abandoned)
                }
                to => path.windows(2).any(|pair| pair == [status, to]),
            };
            assert_eq!(
                in_status(status).apply(&event).is_ok(),
                expected,
                "{status} then {event:?}"
            );
        }
    }
}

#[test]
fn planning_keeps_the_decision_that_authorized_it() {
    let planned = draft().apply(&events()[0]).unwrap();
    assert_eq!(planned.plan, Some(DecisionId::new(7)));
    assert_eq!(
        planned.apply(&events()[1]).unwrap().plan,
        Some(DecisionId::new(7))
    );
}

#[test]
fn an_event_of_another_delivery_is_refused() {
    let other = DeliveryEvent::Planned {
        delivery: DeliveryId::new(2),
        decision: DecisionId::new(7),
    };
    assert!(matches!(
        draft().apply(&other),
        Err(Refusal::OtherEntity { .. })
    ));
}

#[test]
fn creation_ignores_a_status_and_a_plan_in_the_definition() {
    let created = <Delivery as Stored>::create(Delivery {
        status: DeliveryStatus::Done,
        plan: Some(DecisionId::new(1)),
        ..draft()
    });
    assert_eq!(created, draft());
}

/// Each agent role is refused each move; the human and the creation of a draft pass.
#[test]
fn each_move_is_refused_to_each_agent_role() {
    for role in [
        Role::Author,
        Role::Coder,
        Role::Reviewer,
        Role::Fixer,
        Role::Triage,
    ] {
        assert_eq!(
            <Delivery as Stored>::refused_for(&Record::Created(draft()), role),
            None,
            "{role} creates a draft"
        );
        for event in events() {
            assert!(
                <Delivery as Stored>::refused_for(&Record::Event(event.clone()), role).is_some(),
                "{role} sent {event:?}"
            );
        }
    }
    for event in events() {
        assert_eq!(
            <Delivery as Stored>::refused_for(
                &Record::Event(event),
                Role::Human(crate::HumanForm::Terminal)
            ),
            None
        );
    }
}

// MIS-0209: a delivery made by a bet, and the pitches added to an active one.

fn pit(n: u32) -> crate::id::PitchId {
    crate::id::PitchId::new(n)
}

#[test]
fn a_delivery_can_originate_in_a_pitch() {
    let delivery = Delivery::new(dlv(), "T", "G", Origin::Pitch(pit(3)), None).unwrap();
    assert_eq!(delivery.origin, Origin::Pitch(pit(3)));
    let text = serde_json::to_string(&delivery).unwrap();
    assert_eq!(serde_json::from_str::<Delivery>(&text).unwrap(), delivery);
    let human = serde_json::to_string(&draft()).unwrap();
    assert!(human.contains("\"human\""), "{human}");
}

#[test]
fn a_pitch_is_added_to_an_active_delivery_only() {
    let added = DeliveryEvent::PitchAdded {
        delivery: dlv(),
        pitch: pit(4),
    };
    assert_eq!(added.status(), None);
    for status in DeliveryStatus::ALL {
        let result = in_status(status).apply(&added);
        assert_eq!(result.is_ok(), status == DeliveryStatus::Active, "{status}");
    }
    let after = in_status(DeliveryStatus::Active).apply(&added).unwrap();
    assert_eq!(after.pitches, vec![pit(4)]);
    assert_eq!(after.status, DeliveryStatus::Active);
    // The same pitch is not added twice.
    assert!(after.apply(&added).is_err());
}

#[test]
fn adding_a_pitch_is_written_by_the_server_alone() {
    let added = DeliveryEvent::PitchAdded {
        delivery: dlv(),
        pitch: pit(4),
    };
    assert!(<Delivery as Stored>::refused_by_append(&Record::Event(added)).is_some());
}
