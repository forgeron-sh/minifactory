//! MIS-0251 milestone 1: what is due, and nothing twice.

use super::*;
use crate::progress::Snapshot;
use crate::schedule::LEASE_SECONDS;
use crate::{MissionId, Policy, SessionId};

const DAY: u64 = 86_400;
const NOW: u64 = 10 * DAY;

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn asked(number: u32, ago: u64, blocking: bool, assumption: bool) -> Question {
    let question = Question::ask(
        QuestionId::new(number),
        MissionId::new(1),
        SessionId::new(1),
        Role::Coder,
        "Keep the flag?",
        Vec::new(),
        at(NOW - ago),
    )
    .unwrap();
    let question = Question {
        blocking: false,
        ..question
    };
    let question = if assumption {
        question.assuming("keep it").unwrap()
    } else {
        question
    };
    Question {
        blocking,
        ..question
    }
}

fn settings() -> Settings {
    let mut settings = Settings::default();
    settings.flow.question_delay_days = 2;
    settings
}

fn assumed_at(write: &Due) -> QuestionEvent {
    match write {
        Due::AssumeQuestion { at, .. } => assumed(*at),
        Due::PassGate { .. } => unreachable!("no gate is open"),
    }
}

fn ids(due: &[Due]) -> Vec<QuestionId> {
    due.iter()
        .map(|due| match due {
            Due::AssumeQuestion { question, .. } => *question,
            Due::PassGate { .. } => unreachable!("no gate is open"),
        })
        .collect()
}

#[test]
fn only_the_questions_past_the_delay_are_due() {
    let questions = [
        asked(1, 3 * DAY, false, true),
        asked(2, DAY, false, true),
        asked(3, 3600, false, true),
    ];
    assert_eq!(
        ids(&due(&questions, &settings(), at(NOW))),
        [QuestionId::new(1)]
    );
    assert_eq!(
        ids(&due(&questions, &settings(), at(NOW + DAY))),
        [QuestionId::new(1), QuestionId::new(2)]
    );
}

#[test]
fn a_blocking_an_answered_and_a_declined_question_are_never_due() {
    let blocking = asked(1, 9 * DAY, true, true);
    let no_assumption = asked(2, 9 * DAY, false, false);
    let answered = asked(3, 9 * DAY, false, true)
        .apply(&QuestionEvent::Answered {
            at: at(NOW - DAY),
            text: "yes".to_owned(),
        })
        .unwrap();
    let declined = asked(4, 9 * DAY, false, true)
        .apply(&QuestionEvent::Declined {
            at: at(NOW - DAY),
            reason: "no record".to_owned(),
        })
        .unwrap();
    assert!(
        due(
            &[blocking, no_assumption, answered, declined],
            &settings(),
            at(NOW)
        )
        .is_empty()
    );
}

#[test]
fn applied_writes_are_not_due_again() {
    let mut questions = vec![asked(1, 3 * DAY, false, true)];
    let first = due(&questions, &settings(), at(NOW));
    assert_eq!(first.len(), 1);
    for write in &first {
        assert_eq!(write.actor(), Role::Policy);
        questions = questions
            .iter()
            .map(|question| question.apply(&assumed_at(write)).unwrap())
            .collect();
    }
    assert!(due(&questions, &settings(), at(NOW + 1)).is_empty());
}

fn waiting(gate: Gate, target: EntityId, opened: u64) -> Open {
    Open {
        gate,
        target,
        opened: at(opened),
    }
}

fn with_policy(gate: Gate, policy: Policy) -> Settings {
    let mut settings = Settings::default();
    settings.gates.insert(gate, policy);
    settings
}

#[test]
fn a_gate_passes_by_its_policy_at_the_time_it_became_due() {
    let mission = EntityId::Mission(MissionId::new(1));
    let open = [waiting(Gate::ValidateMission, mission, 1_000)];
    // `human` waits whatever the time.
    assert!(gates_due(&open, &Settings::default(), at(1_000 + 90 * DAY)).is_empty());
    // `auto` passes at once, at `now`.
    let auto = with_policy(Gate::ValidateMission, Policy::Auto);
    assert_eq!(
        gates_due(&open, &auto, at(1_000)),
        [Due::PassGate {
            gate: Gate::ValidateMission,
            target: mission,
            at: at(1_000)
        }]
    );
    // `veto` passes at the deadline, recorded with the deadline and not the read time.
    let veto = with_policy(Gate::ValidateMission, Policy::Veto { delay: 3_600 });
    assert!(gates_due(&open, &veto, at(1_000 + 3_599)).is_empty());
    assert_eq!(
        gates_due(&open, &veto, at(1_000 + 5_000)),
        [Due::PassGate {
            gate: Gate::ValidateMission,
            target: mission,
            at: at(1_000 + 3_600)
        }]
    );
}

#[test]
fn a_fixed_gate_is_never_due_and_the_policy_is_never_the_human() {
    let decision = EntityId::Decision(crate::DecisionId::new(1));
    let open = [waiting(Gate::AcceptDecision, decision, 0)];
    let loose = with_policy(Gate::AcceptDecision, Policy::Auto);
    assert!(gates_due(&open, &loose, at(NOW)).is_empty());
    let delivery = EntityId::Delivery(crate::DeliveryId::new(1));
    let start = with_policy(Gate::StartDelivery, Policy::Auto);
    let due = gates_due(&[waiting(Gate::StartDelivery, delivery, 0)], &start, at(5));
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].actor(), Role::Policy);
    assert!(!due[0].actor().is_human());
}

fn seen(key: &str, ago: u64, holds_lease: bool) -> PoolSeen {
    PoolSeen {
        key: key.to_owned(),
        seen: at(NOW - ago),
        holds_lease,
    }
}

/// MIS-0278 milestone 1: a pool is dropped once unseen for the lease expiry plus the margin.
#[test]
fn a_pool_unseen_past_the_lease_and_the_margin_is_dropped_and_others_are_not() {
    let margin = 600;
    let pools = [
        seen("old", LEASE_SECONDS + margin, false),
        seen("recent", LEASE_SECONDS + margin - 1, false),
        seen("fresh", 0, false),
    ];
    assert_eq!(
        lapsed_pools(&pools, at(NOW), margin),
        vec!["old".to_owned()]
    );
}

#[test]
fn a_pool_whose_runner_holds_a_live_lease_is_never_dropped() {
    let pools = [seen("busy", 5 * DAY, true)];
    assert!(lapsed_pools(&pools, at(NOW), 600).is_empty());
}
