//! MIS-0183 milestone 2: the server judges tickets with the model's gates. Any role writes
//! a ticket, the human alone leaves triage or says won't do, and no role, the human
//! included, sets planned, in progress or done by hand.

use minifactory_model::note::{
    Actor, Effort, Evidence, Level, NoteAuthor, NoteLink, NoteScope, Priority, Severity,
};
use minifactory_model::{
    EntityId, HumanForm, MissionId, Properties, Role, SessionId, Source, Ticket, TicketEvent,
    TicketId, TicketStatus, TicketType, Timestamp,
};
use minifactory_protocol::{Definition, Entity, Event, Kind};
use minifactory_server::judge;

use crate::writer::{create, opened};

const AGENTS: [Role; 5] = [
    Role::Author,
    Role::Coder,
    Role::Reviewer,
    Role::Fixer,
    Role::Triage,
];
const HUMAN: Role = Role::Human(HumanForm::Terminal);

fn tkt(ticket_type: TicketType) -> TicketId {
    TicketId::new(ticket_type, 1)
}

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn properties(ticket_type: TicketType) -> Properties {
    match ticket_type {
        TicketType::Bug => Properties::Bug {
            severity: Severity::High,
            effort: Effort::S,
            evidence: Evidence::Reproduced,
            actor: Actor::NormalUse,
        },
        TicketType::Incident => Properties::Incident {
            level: Level::Warning,
        },
        TicketType::Risk => Properties::Risk {
            severity: Severity::Low,
            actor: Actor::Crafted,
        },
        TicketType::Debt => Properties::Debt { effort: Effort::M },
        TicketType::Task => Properties::Task { effort: Effort::Xs },
        TicketType::Request => Properties::Request,
    }
}

fn ticket(ticket_type: TicketType, human: bool) -> Definition {
    let (author, source) = if human {
        (
            NoteAuthor {
                role: HUMAN,
                session: None,
            },
            Source::Human,
        )
    } else {
        (
            NoteAuthor {
                role: Role::Reviewer,
                session: Some(SessionId::new(3)),
            },
            Source::Agent {
                role: Role::Reviewer,
                session: SessionId::new(3),
            },
        )
    };
    Definition::Ticket(
        Ticket::write(
            tkt(ticket_type),
            "Title",
            "Body",
            NoteScope::Project,
            author,
            None,
            vec![NoteLink::Entity(EntityId::Mission(MissionId::new(9)))],
            Priority::High,
            source,
            properties(ticket_type),
            at(10),
        )
        .unwrap(),
    )
}

fn followed(to: TicketStatus) -> Event {
    Event::Ticket(TicketEvent::Followed {
        mission: MissionId::new(5),
        to,
        at: at(20),
    })
}

fn accepted(by: Role) -> Event {
    Event::Ticket(TicketEvent::Accepted { by, at: at(20) })
}

fn wont_do(by: Role) -> Event {
    Event::Ticket(TicketEvent::WontDo {
        by,
        at: at(20),
        reason: "duplicate".to_owned(),
    })
}

macro_rules! per_type {
    ($($name:ident: $ticket_type:expr),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                no_role_moves_it_by_hand($ticket_type);
            }
        )+
    };
}

/// Planned, in progress and done are refused to every role for this type, with the
/// reason of the rule and not an out-of-order one.
fn no_role_moves_it_by_hand(ticket_type: TicketType) {
    let entity = judge::create(&ticket(ticket_type, true), HUMAN).unwrap();
    for to in [
        TicketStatus::Planned,
        TicketStatus::InProgress,
        TicketStatus::Done,
    ] {
        for role in AGENTS.into_iter().chain([HUMAN]) {
            let error = judge::append(&entity, &followed(to), role)
                .unwrap_err()
                .to_string();
            assert!(error.contains("never set by hand"), "{role} {to}: {error}");
        }
    }
}

per_type! {
    a_bug_is_never_moved_by_hand: TicketType::Bug,
    an_incident_is_never_moved_by_hand: TicketType::Incident,
    a_risk_is_never_moved_by_hand: TicketType::Risk,
    a_debt_is_never_moved_by_hand: TicketType::Debt,
    a_task_is_never_moved_by_hand: TicketType::Task,
    a_request_is_never_moved_by_hand: TicketType::Request,
}

#[test]
fn any_role_writes_a_ticket_and_it_starts_where_its_author_puts_it() {
    for ticket_type in TicketType::ALL {
        for role in AGENTS.into_iter().chain([HUMAN]) {
            assert!(
                judge::create(&ticket(ticket_type, false), role).is_ok(),
                "{ticket_type} {role}"
            );
        }
        let Entity::Ticket(by_agent) = judge::create(&ticket(ticket_type, false), HUMAN).unwrap()
        else {
            panic!("not a ticket");
        };
        assert_eq!(by_agent.status, TicketStatus::Triage);
        let Entity::Ticket(by_human) = judge::create(&ticket(ticket_type, true), HUMAN).unwrap()
        else {
            panic!("not a ticket");
        };
        assert_eq!(by_human.status, TicketStatus::Backlog);
    }
}

#[test]
fn leaving_triage_and_wont_do_are_the_humans() {
    for ticket_type in TicketType::ALL {
        let entity = judge::create(&ticket(ticket_type, false), HUMAN).unwrap();
        // The triage agent passes it under the policy of the gate, which the writer reads and
        // the judge does not: see ticket_follow.rs.
        for role in AGENTS.into_iter().filter(|role| *role != Role::Triage) {
            for event in [accepted(role), wont_do(role)] {
                let error = judge::append(&entity, &event, role)
                    .unwrap_err()
                    .to_string();
                assert!(error.contains("the human's gate"), "{role}: {error}");
            }
        }
        let backlog = judge::append(&entity, &accepted(HUMAN), HUMAN).unwrap();
        let Entity::Ticket(backlog) = backlog else {
            panic!("not a ticket");
        };
        assert_eq!(backlog.status, TicketStatus::Backlog);
        let dismissed = judge::append(&entity, &wont_do(HUMAN), HUMAN).unwrap();
        let Entity::Ticket(dismissed) = dismissed else {
            panic!("not a ticket");
        };
        assert_eq!(dismissed.status, TicketStatus::WontDo);
    }
}

#[tokio::test]
async fn each_type_numbers_from_its_own_counter_under_its_own_prefix() {
    let opened = opened();
    let id = |written: &minifactory_protocol::Written| {
        written.entities.first().unwrap().entity.id().to_string()
    };
    let mut seen = Vec::new();
    for ticket_type in [
        TicketType::Bug,
        TicketType::Request,
        TicketType::Bug,
        TicketType::Debt,
        TicketType::Incident,
        TicketType::Risk,
        TicketType::Task,
        TicketType::Task,
    ] {
        let written = create(&opened.project, ticket(ticket_type, true))
            .await
            .unwrap();
        seen.push(id(&written));
    }
    assert_eq!(
        seen,
        [
            "DEF-0001", "REQ-0001", "DEF-0002", "DBT-0001", "ALR-0001", "RSK-0001", "TSK-0001",
            "TSK-0002"
        ]
    );
    let listed = opened.project.entities(Kind::Ticket).await.unwrap();
    assert_eq!(listed.len(), 8);
}

/// DEC-0109: the four note kinds were not migrated into tickets, so a project written
/// before them is refused with the schema message and no row of those kinds is ever read.
#[test]
fn a_project_of_the_schema_before_the_ticket_types_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    minifactory_server::Project::create(&path).unwrap();
    let state = rusqlite::Connection::open(path.join("state.sqlite")).unwrap();
    state.pragma_update(None, "user_version", 5).unwrap();
    drop(state);
    let refused = minifactory_server::Project::open("demo", &path)
        .err()
        .unwrap()
        .to_string();
    assert!(refused.contains("schema version 5"), "{refused}");
}
