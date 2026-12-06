//! MIS-0284: the triage agent recommends on a ticket, the server's tick passes the
//! recommendation when the policy of the gate lets it, a risk is never passed by an agent
//! or by the tick, and a recommendation the human refused is not made again.

use minifactory_model::note::{Actor, Effort, Evidence, NoteAuthor, NoteScope, Priority, Severity};
use minifactory_model::{
    Advice, EntityId, Gate, HumanForm, Policy, Properties, Role, SessionId, Setting, Source,
    Ticket, TicketEvent, TicketId, TicketStatus, TicketType, Timestamp,
};
use minifactory_protocol::{
    Append, ChangeSettings, Command, Definition, Entity, Event, Refusal, TokenKind,
};
use minifactory_server::sweep::sweep;
use minifactory_server::{Caller, Project, Work};

use crate::writer::{create, human, opened};

const HUMAN: Role = Role::Human(HumanForm::Terminal);
const RECOMMENDED: u64 = 2_000_000;
const HOUR: u64 = 3_600;

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn agent() -> Caller {
    Caller::new("tok-triage", TokenKind::Runner)
}

fn written(ticket_type: TicketType, number: u32) -> Definition {
    let properties = match ticket_type {
        TicketType::Risk => Properties::Risk {
            severity: Severity::High,
            actor: Actor::Crafted,
        },
        _ => Properties::Bug {
            severity: Severity::High,
            effort: Effort::S,
            evidence: Evidence::Reproduced,
            actor: Actor::NormalUse,
        },
    };
    Definition::Ticket(
        Ticket::write(
            TicketId::new(ticket_type, number),
            "A ticket",
            "",
            NoteScope::Project,
            NoteAuthor {
                role: Role::Reviewer,
                session: Some(SessionId::new(3)),
            },
            None,
            vec![],
            Priority::High,
            Source::Agent {
                role: Role::Reviewer,
                session: SessionId::new(3),
            },
            properties,
            at(10),
        )
        .unwrap(),
    )
}

fn bug(number: u32) -> TicketId {
    TicketId::new(TicketType::Bug, number)
}

async fn ticket(project: &Project, id: TicketId) -> Ticket {
    match project.entity(EntityId::Ticket(id)).await.unwrap() {
        Some(versioned) => match versioned.entity {
            Entity::Ticket(ticket) => ticket,
            other => panic!("{other:?}"),
        },
        None => panic!("{id} does not exist"),
    }
}

async fn send(
    project: &Project,
    caller: Caller,
    actor: Role,
    id: TicketId,
    event: TicketEvent,
) -> Result<(), Refusal> {
    let sequence = project
        .entity(EntityId::Ticket(id))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let work = Work::Command(Command::Append(Append {
        actor,
        id: EntityId::Ticket(id),
        sequence,
        event: Event::Ticket(event),
    }));
    project.write(caller, work).await.map(|_| ())
}

async fn recommend(project: &Project, id: TicketId, advice: Advice) -> Result<(), Refusal> {
    let event = TicketEvent::Recommended {
        by: Role::Triage,
        at: at(RECOMMENDED),
        advice,
    };
    send(project, agent(), Role::Triage, id, event).await
}

async fn set_policy(project: &Project, policy: Policy) {
    let work = Work::Command(Command::ChangeSettings(ChangeSettings {
        actor: HUMAN,
        setting: Setting::Gate(Gate::TriageTicket, policy),
    }));
    project.write(human(), work).await.unwrap();
}

fn low() -> Advice {
    Advice::Accept {
        priority: Priority::Low,
    }
}

#[tokio::test]
async fn under_auto_the_tick_accepts_a_recommended_ticket_with_its_priority() {
    let opened = opened();
    create(&opened.project, written(TicketType::Bug, 1))
        .await
        .unwrap();
    recommend(&opened.project, bug(1), low()).await.unwrap();
    // Recommended, not accepted: the policy is `human`.
    assert_eq!(
        sweep(&opened.project, at(RECOMMENDED + 5)).await.unwrap(),
        0
    );
    assert_eq!(
        ticket(&opened.project, bug(1)).await.status,
        TicketStatus::Triage
    );

    set_policy(&opened.project, Policy::Auto).await;
    assert_eq!(
        sweep(&opened.project, at(RECOMMENDED + 5)).await.unwrap(),
        1
    );
    let accepted = ticket(&opened.project, bug(1)).await;
    assert_eq!(accepted.status, TicketStatus::Backlog);
    assert_eq!(accepted.priority, Priority::Low);
    // Once, however often the tick runs.
    assert_eq!(
        sweep(&opened.project, at(RECOMMENDED + 6)).await.unwrap(),
        0
    );
}

#[tokio::test]
async fn a_passed_duplicate_is_wont_do_linked_to_the_other_ticket() {
    let opened = opened();
    let project = &opened.project;
    create(project, written(TicketType::Bug, 1)).await.unwrap();
    create(project, written(TicketType::Bug, 2)).await.unwrap();
    set_policy(project, Policy::Auto).await;
    recommend(project, bug(2), Advice::Duplicate { of: bug(1) })
        .await
        .unwrap();
    assert_eq!(sweep(project, at(RECOMMENDED + 1)).await.unwrap(), 1);
    let duplicate = ticket(project, bug(2)).await;
    assert_eq!(duplicate.status, TicketStatus::WontDo);
    assert_eq!(duplicate.duplicate_of, Some(bug(1)));
    assert_eq!(duplicate.dismissal.unwrap().by, Role::Policy);
    assert_eq!(ticket(project, bug(1)).await.status, TicketStatus::Triage);
}

#[tokio::test]
async fn under_veto_the_tick_waits_for_the_deadline_of_the_recommendation() {
    let opened = opened();
    let project = &opened.project;
    create(project, written(TicketType::Bug, 1)).await.unwrap();
    set_policy(project, Policy::Veto { delay: HOUR }).await;
    recommend(project, bug(1), low()).await.unwrap();
    assert_eq!(sweep(project, at(RECOMMENDED + HOUR - 1)).await.unwrap(), 0);
    assert_eq!(sweep(project, at(RECOMMENDED + HOUR)).await.unwrap(), 1);
    assert_eq!(ticket(project, bug(1)).await.status, TicketStatus::Backlog);
}

#[tokio::test]
async fn a_risk_is_never_passed_by_the_tick_or_by_an_agent_under_any_policy() {
    for policy in [Policy::Human, Policy::Auto, Policy::Veto { delay: 1 }] {
        let opened = opened();
        let project = &opened.project;
        let risk = TicketId::new(TicketType::Risk, 1);
        create(project, written(TicketType::Risk, 1)).await.unwrap();
        set_policy(project, policy).await;
        // It can be recommended, and only recommended.
        recommend(project, risk, low()).await.unwrap();
        assert_eq!(
            sweep(project, at(RECOMMENDED + 9 * HOUR)).await.unwrap(),
            0,
            "{policy}"
        );
        for event in [
            TicketEvent::Accepted {
                by: Role::Triage,
                at: at(RECOMMENDED + 1),
            },
            TicketEvent::WontDo {
                by: Role::Triage,
                at: at(RECOMMENDED + 1),
                reason: "no".to_owned(),
            },
        ] {
            let refusal = send(project, agent(), Role::Triage, risk, event)
                .await
                .unwrap_err();
            assert!(refusal.to_string().contains("risk"), "{policy}: {refusal}");
        }
        assert_eq!(
            ticket(project, risk).await.status,
            TicketStatus::Triage,
            "{policy}"
        );
        // The human passes it.
        let accept = TicketEvent::Accepted {
            by: HUMAN,
            at: at(RECOMMENDED + 2),
        };
        send(project, human(), HUMAN, risk, accept).await.unwrap();
        assert_eq!(ticket(project, risk).await.status, TicketStatus::Backlog);
    }
}

#[tokio::test]
async fn a_refused_recommendation_is_not_made_again_and_the_reason_is_said() {
    let opened = opened();
    let project = &opened.project;
    create(project, written(TicketType::Bug, 1)).await.unwrap();
    recommend(project, bug(1), low()).await.unwrap();
    let refused = TicketEvent::Refused {
        by: HUMAN,
        at: at(RECOMMENDED + 1),
    };
    send(project, human(), HUMAN, bug(1), refused)
        .await
        .unwrap();
    let held = ticket(project, bug(1)).await;
    assert_eq!(held.recommendation, None);
    assert_eq!(held.refused, [low()]);

    let refusal = recommend(project, bug(1), low()).await.unwrap_err();
    assert!(refusal.to_string().contains("refused"), "{refusal}");
    // An agent cannot refuse in the human's place.
    recommend(
        project,
        bug(1),
        Advice::WontDo {
            reason: "stale".to_owned(),
        },
    )
    .await
    .unwrap();
    let by_agent = TicketEvent::Refused {
        by: Role::Triage,
        at: at(RECOMMENDED + 2),
    };
    assert!(
        send(project, agent(), Role::Triage, bug(1), by_agent)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn under_veto_the_tick_waits_for_the_deadline_and_the_human_can_refuse() {
    let opened = opened();
    let project = &opened.project;
    create(project, written(TicketType::Bug, 1)).await.unwrap();
    create(project, written(TicketType::Bug, 2)).await.unwrap();
    set_policy(project, Policy::Veto { delay: HOUR }).await;
    recommend(project, bug(1), low()).await.unwrap();
    recommend(project, bug(2), low()).await.unwrap();
    let refused = TicketEvent::Refused {
        by: HUMAN,
        at: at(RECOMMENDED + 60),
    };
    send(project, human(), HUMAN, bug(2), refused)
        .await
        .unwrap();

    assert_eq!(sweep(project, at(RECOMMENDED + HOUR - 1)).await.unwrap(), 0);
    assert_eq!(sweep(project, at(RECOMMENDED + HOUR)).await.unwrap(), 1);
    assert_eq!(ticket(project, bug(1)).await.status, TicketStatus::Backlog);
    assert_eq!(ticket(project, bug(2)).await.status, TicketStatus::Triage);
}
