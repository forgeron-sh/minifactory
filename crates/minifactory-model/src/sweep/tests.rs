//! MIS-0251 milestone 1: what is due, and nothing twice.

use super::*;
use crate::note::{NoteAuthor, NoteLink, NoteScope, Priority};
use crate::progress::Snapshot;
use crate::schedule::LEASE_SECONDS;
use crate::{
    Advice, MissionId, Policy, Properties, SessionId, Source, Ticket, TicketEvent, TicketId,
    TicketType,
};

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
        Due::PassGate { .. } | Due::AcceptTicket { .. } => unreachable!("no gate is open"),
    }
}

fn ids(due: &[Due]) -> Vec<QuestionId> {
    due.iter()
        .map(|due| match due {
            Due::AssumeQuestion { question, .. } => *question,
            Due::PassGate { .. } | Due::AcceptTicket { .. } => unreachable!("no gate is open"),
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
            destination: crate::Destination::Local,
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

const RECOMMENDED: u64 = 5_000;

fn ticket_of(ticket_type: TicketType, number: u32) -> Ticket {
    let properties = match ticket_type {
        TicketType::Risk => Properties::Risk {
            severity: crate::note::Severity::Low,
            actor: crate::note::Actor::Crafted,
        },
        TicketType::Task => Properties::Task {
            effort: crate::note::Effort::S,
        },
        TicketType::Request => Properties::Request,
        TicketType::Bug | TicketType::Incident | TicketType::Debt => {
            unreachable!("the tests use risk, task and request")
        }
    };
    Ticket::write(
        TicketId::new(ticket_type, number),
        "Title",
        "Body",
        NoteScope::Project,
        NoteAuthor {
            role: Role::Reviewer,
            session: Some(SessionId::new(3)),
        },
        None,
        vec![NoteLink::Entity(EntityId::Mission(MissionId::new(9)))],
        Priority::High,
        Source::Agent {
            role: Role::Reviewer,
            session: SessionId::new(3),
        },
        properties,
        at(1_000),
    )
    .unwrap()
}

fn recommended(ticket_type: TicketType, number: u32, advice: Advice) -> Ticket {
    ticket_of(ticket_type, number)
        .apply(&TicketEvent::Recommended {
            by: Role::Triage,
            at: at(RECOMMENDED),
            advice,
        })
        .unwrap()
}

fn accept_low() -> Advice {
    Advice::Accept {
        priority: Priority::Low,
    }
}

fn triage_policy(policy: Policy) -> Settings {
    with_policy(Gate::TriageTicket, policy)
}

fn accepted(due: &[Due]) -> Vec<(TicketId, Timestamp)> {
    due.iter()
        .map(|due| match due {
            Due::AcceptTicket { ticket, at, .. } => (*ticket, *at),
            Due::AssumeQuestion { .. } | Due::PassGate { .. } => unreachable!("only tickets"),
        })
        .collect()
}

#[test]
fn under_auto_a_recommended_ticket_is_due_at_once() {
    let ticket = recommended(TicketType::Task, 1, accept_low());
    let due = tickets_due(
        std::slice::from_ref(&ticket),
        &triage_policy(Policy::Auto),
        at(RECOMMENDED + 1),
    );
    assert_eq!(accepted(&due), [(ticket.id, at(RECOMMENDED + 1))]);
    assert_eq!(due[0].actor(), Role::Policy);
}

#[test]
fn under_veto_a_recommended_ticket_is_due_at_its_deadline_and_not_before() {
    let ticket = recommended(TicketType::Task, 1, accept_low());
    let settings = triage_policy(Policy::Veto { delay: 3_600 });
    assert!(
        tickets_due(
            std::slice::from_ref(&ticket),
            &settings,
            at(RECOMMENDED + 3_599)
        )
        .is_empty()
    );
    let due = tickets_due(
        std::slice::from_ref(&ticket),
        &settings,
        at(RECOMMENDED + 9_000),
    );
    assert_eq!(accepted(&due), [(ticket.id, at(RECOMMENDED + 3_600))]);
}

#[test]
fn under_human_the_sweep_never_accepts() {
    let ticket = recommended(TicketType::Task, 1, accept_low());
    assert!(
        tickets_due(
            std::slice::from_ref(&ticket),
            &Settings::default(),
            at(RECOMMENDED + 90 * DAY)
        )
        .is_empty()
    );
    assert!(
        tickets_due(
            &[ticket],
            &triage_policy(Policy::Human),
            at(RECOMMENDED + 90 * DAY)
        )
        .is_empty()
    );
}

#[test]
fn a_risk_is_never_due_whatever_the_policy() {
    let risk = recommended(TicketType::Risk, 1, accept_low());
    for policy in [Policy::Human, Policy::Auto, Policy::Veto { delay: 1 }] {
        let due = tickets_due(
            std::slice::from_ref(&risk),
            &triage_policy(policy),
            at(RECOMMENDED + 90 * DAY),
        );
        assert!(due.is_empty(), "{policy}");
    }
}

#[test]
fn a_ticket_with_no_recommendation_or_out_of_triage_is_not_due() {
    let plain = ticket_of(TicketType::Task, 1);
    let accepted_already = recommended(TicketType::Task, 2, accept_low())
        .apply(&TicketEvent::Accepted {
            by: Role::Policy,
            at: at(RECOMMENDED + 1),
        })
        .unwrap();
    let due = tickets_due(
        &[plain, accepted_already],
        &triage_policy(Policy::Auto),
        at(RECOMMENDED + 9),
    );
    assert!(due.is_empty());
}

#[test]
fn each_advice_becomes_the_event_that_passes_it_as_the_policy() {
    let of = TicketId::new(TicketType::Request, 7);
    for (advice, expected) in [
        (
            accept_low(),
            TicketEvent::Accepted {
                by: Role::Policy,
                at: at(RECOMMENDED + 1),
            },
        ),
        (
            Advice::WontDo {
                reason: "out of scope".to_owned(),
            },
            TicketEvent::WontDo {
                by: Role::Policy,
                at: at(RECOMMENDED + 1),
                reason: "out of scope".to_owned(),
            },
        ),
        (
            Advice::Duplicate { of },
            TicketEvent::Duplicated {
                by: Role::Policy,
                at: at(RECOMMENDED + 1),
                of,
            },
        ),
    ] {
        let ticket = recommended(TicketType::Request, 1, advice);
        let due = tickets_due(
            std::slice::from_ref(&ticket),
            &triage_policy(Policy::Auto),
            at(RECOMMENDED + 1),
        );
        let event = due[0].ticket_event().unwrap();
        assert_eq!(event, expected);
        // Applied, the ticket is no longer due: a sweep that runs twice writes it once.
        let next = ticket.apply(&event).unwrap();
        assert!(tickets_due(&[next], &triage_policy(Policy::Auto), at(RECOMMENDED + 2)).is_empty());
    }
}

#[test]
fn a_ticket_the_human_refused_is_not_due_under_veto() {
    let ticket = recommended(TicketType::Task, 1, accept_low())
        .apply(&TicketEvent::Refused {
            by: Role::Human(crate::role::HumanForm::Terminal),
            at: at(RECOMMENDED + 10),
        })
        .unwrap();
    let settings = triage_policy(Policy::Veto { delay: 3_600 });
    assert!(tickets_due(&[ticket], &settings, at(RECOMMENDED + 9_000)).is_empty());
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
