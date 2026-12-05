//! MIS-0177: the strategic initiative, its measure and its human gates.

use super::*;
use crate::role::Role;
use crate::stored::{Record, Stored};

fn sin() -> StrategicInitiativeId {
    StrategicInitiativeId::new(1)
}

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn draft() -> StrategicInitiative {
    StrategicInitiative::new(
        sin(),
        "Faster builds",
        "Builds gate every merge.",
        "CI minutes per run",
        5,
        (at(100), at(200)),
    )
    .unwrap()
}

fn in_status(status: StrategicStatus) -> StrategicInitiative {
    StrategicInitiative { status, ..draft() }
}

fn moves() -> [StrategicEvent; 5] {
    [
        StrategicEvent::Planned {
            initiative: sin(),
            decision: DecisionId::new(7),
        },
        StrategicEvent::Activated { initiative: sin() },
        StrategicEvent::ReviewRequested { initiative: sin() },
        StrategicEvent::Achieved { initiative: sin() },
        StrategicEvent::Dropped { initiative: sin() },
    ]
}

fn reading(value: i64) -> StrategicEvent {
    StrategicEvent::Measured {
        initiative: sin(),
        value,
        at: at(150),
    }
}

#[test]
fn the_period_must_end_after_it_starts() {
    assert!(StrategicInitiative::new(sin(), "T", "W", "M", 1, (at(200), at(200))).is_err());
}

#[test]
fn only_the_life_cycle_pairs_are_allowed() {
    let path = [
        StrategicStatus::Draft,
        StrategicStatus::Planned,
        StrategicStatus::Active,
        StrategicStatus::Review,
        StrategicStatus::Achieved,
    ];
    for status in StrategicStatus::ALL {
        for event in moves() {
            let to = event.status().unwrap();
            let expected = match to {
                StrategicStatus::Dropped => {
                    !matches!(status, StrategicStatus::Achieved | StrategicStatus::Dropped)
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
fn readings_are_kept_in_order_and_the_last_is_current() {
    let active = in_status(StrategicStatus::Active);
    let after = active
        .apply(&reading(9))
        .unwrap()
        .apply(&reading(7))
        .unwrap();
    assert_eq!(after.current(), Some(7));
    assert_eq!(after.history.len(), 2);
    assert_eq!(draft().current(), None);
}

#[test]
fn a_reading_is_refused_unless_the_initiative_is_active() {
    for status in StrategicStatus::ALL {
        let result = in_status(status).apply(&reading(1));
        assert_eq!(
            result.is_ok(),
            status == StrategicStatus::Active,
            "{status}"
        );
    }
}

#[test]
fn creation_ignores_a_status_a_plan_and_readings_in_the_definition() {
    let created = <StrategicInitiative as Stored>::create(StrategicInitiative {
        status: StrategicStatus::Achieved,
        plan: Some(DecisionId::new(1)),
        history: vec![Reading {
            value: 1,
            at: at(1),
        }],
        ..draft()
    });
    assert_eq!(created, draft());
}

#[test]
fn each_move_is_refused_to_each_agent_role_but_a_reading_is_not() {
    for role in [
        Role::Author,
        Role::Coder,
        Role::Reviewer,
        Role::Fixer,
        Role::Steward,
    ] {
        assert_eq!(
            <StrategicInitiative as Stored>::refused_for(&Record::Created(draft()), role).is_some(),
            role == Role::Steward,
            "{role} creates a draft"
        );
        assert_eq!(
            <StrategicInitiative as Stored>::refused_for(&Record::Event(reading(1)), role),
            None,
            "{role} records a reading"
        );
        for event in moves() {
            assert!(
                <StrategicInitiative as Stored>::refused_for(&Record::Event(event.clone()), role)
                    .is_some(),
                "{role} sent {event:?}"
            );
        }
    }
    for event in moves() {
        assert_eq!(
            <StrategicInitiative as Stored>::refused_for(
                &Record::Event(event),
                Role::Human(crate::HumanForm::Terminal)
            ),
            None
        );
    }
}

// MIS-0178: the target is the human's to change; an agent only records readings.

fn retarget(target: i64) -> StrategicEvent {
    StrategicEvent::Retargeted {
        initiative: sin(),
        target,
    }
}

#[test]
fn a_target_change_is_refused_to_every_agent_and_open_to_the_human() {
    let record = Record::Event(retarget(9));
    for role in [
        Role::Author,
        Role::Coder,
        Role::Reviewer,
        Role::Fixer,
        Role::Steward,
    ] {
        assert!(
            StrategicInitiative::refused_for(&record, role).is_some(),
            "{role}"
        );
    }
    let human = Role::Human(crate::role::HumanForm::Terminal);
    assert!(StrategicInitiative::refused_for(&record, human).is_none());
    assert!(StrategicInitiative::refused_for(&Record::Event(reading(1)), Role::Coder).is_none());
}

#[test]
fn a_target_change_keeps_the_history_and_ends_with_the_initiative() {
    for status in StrategicStatus::ALL {
        let open = !matches!(status, StrategicStatus::Achieved | StrategicStatus::Dropped);
        let result = in_status(status).apply(&retarget(9));
        assert_eq!(result.is_ok(), open, "{status}");
    }
    let measured = in_status(StrategicStatus::Active)
        .apply(&reading(4))
        .unwrap();
    let after = measured.apply(&retarget(9)).unwrap();
    assert_eq!(after.target, 9);
    assert_eq!(after.history, measured.history);
    assert_eq!(after.status, StrategicStatus::Active);
}
