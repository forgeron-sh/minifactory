//! Milestone 3: tokens and the human gate. Only a token's hash is kept; no token, an
//! unknown or a revoked one is unauthorized; a token reaches only its projects; and only
//! a human or owner token writes a record whose actor is the human, alone or in a group.

use minifactory_model::{
    Change, DecisionEvent, DecisionId, EntityId, Group, MissionEvent, Role, TicketEvent, TicketId,
    TicketType,
};
use minifactory_protocol::{
    Allocate, Append, Command, Create, Definition, Event, GroupWrite, Kind, Minted, Numbering,
    Refusal, TokenKind,
};
use minifactory_server::{Done, Server, Work};
use tempfile::TempDir;

use crate::common::*;

struct Data {
    dir: TempDir,
    server: Server,
    owner: Minted,
}

fn data() -> Data {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("data");
    let owner = Server::init(&path).unwrap();
    let server = Server::open(&path).unwrap();
    server
        .create_project("demo", Some("forgeron-sh/demo"))
        .unwrap();
    server.create_project("other", None).unwrap();
    Data { dir, server, owner }
}

fn bearer(minted: &Minted) -> String {
    format!("Bearer {}", minted.token)
}

#[test]
fn a_token_is_kept_only_as_its_hash() {
    let data = data();
    let human = data
        .server
        .mint(
            TokenKind::Human,
            "ely",
            &["demo".to_owned()],
            Some(&data.owner.id),
        )
        .unwrap();
    assert!(data.owner.token.starts_with("mf_") && data.owner.token.len() == 67);
    for file in ["server.sqlite", "server.sqlite-wal"] {
        let path = data.dir.path().join("data").join(file);
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            !text.contains(&data.owner.token),
            "{file} holds the owner token"
        );
        assert!(!text.contains(&human.token), "{file} holds a token");
    }
}

#[test]
fn no_token_an_unknown_one_or_a_revoked_one_is_unauthorized() {
    let data = data();
    let server = &data.server;
    for authorization in [
        None,
        Some("Bearer "),
        Some("Bearer mf_unknown"),
        Some("Basic x"),
    ] {
        let refused = server.authorize(authorization, "demo").unwrap_err();
        assert!(
            matches!(refused, Refusal::Unauthorized { .. }),
            "{authorization:?}: {refused:?}"
        );
    }
    let human = server
        .mint(TokenKind::Human, "ely", &["demo".to_owned()], None)
        .unwrap();
    assert_eq!(
        server.authorize(Some(&bearer(&human)), "demo").unwrap().id,
        human.id
    );
    server.revoke(&human.id).unwrap();
    let refused = server.authorize(Some(&bearer(&human)), "demo").unwrap_err();
    assert_eq!(
        refused,
        Refusal::unauthorized(format!("token {} is revoked", human.id))
    );
    assert!(matches!(
        server.revoke(&human.id).unwrap_err(),
        Refusal::NotFound { .. }
    ));
}

#[test]
fn a_token_reaches_only_the_projects_it_was_minted_for() {
    let data = data();
    let server = &data.server;
    let runner = server
        .mint(TokenKind::Runner, "laptop", &["demo".to_owned()], None)
        .unwrap();
    server.authorize(Some(&bearer(&runner)), "demo").unwrap();
    let refused = server
        .authorize(Some(&bearer(&runner)), "other")
        .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    // The owner reaches every project, and alone creates projects and mints tokens.
    server
        .authorize(Some(&bearer(&data.owner)), "other")
        .unwrap();
    server.authorize_owner(Some(&bearer(&data.owner))).unwrap();
    let refused = server.authorize_owner(Some(&bearer(&runner))).unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    // A token for a project that does not exist is not minted.
    let refused = server
        .mint(TokenKind::Human, "x", &["nowhere".to_owned()], None)
        .unwrap_err();
    assert!(matches!(refused, Refusal::NotFound { .. }), "{refused:?}");
}

#[test]
fn owner_reset_revokes_the_old_owner_token() {
    let data = data();
    let server = &data.server;
    let new = server.owner_reset().unwrap();
    assert!(matches!(
        server.authenticate(Some(&bearer(&data.owner))).unwrap_err(),
        Refusal::Unauthorized { .. }
    ));
    assert_eq!(
        server.authenticate(Some(&bearer(&new))).unwrap().kind,
        TokenKind::Owner
    );
}

#[test]
fn init_on_a_directory_that_is_not_empty_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("keep.txt"), "mine").unwrap();
    let refused = Server::init(dir.path()).unwrap_err();
    assert!(refused.to_string().contains("is not empty"), "{refused}");
    let entries: Vec<_> = std::fs::read_dir(dir.path()).unwrap().collect();
    assert_eq!(entries.len(), 1);
    assert!(Server::open(dir.path()).is_err());
}

#[test]
fn a_project_name_is_checked_and_created_once() {
    let data = data();
    for bad in ["", "Demo", "-demo", "de mo", "../x"] {
        assert!(matches!(
            data.server.create_project(bad, None).unwrap_err(),
            Refusal::BadRequest { .. }
        ));
    }
    assert!(matches!(
        data.server.create_project("demo", None).unwrap_err(),
        Refusal::BadRequest { .. }
    ));
    assert!(matches!(
        data.server.project("nowhere").err().unwrap(),
        Refusal::NotFound { .. }
    ));
}

fn create_command(actor: Role) -> Work {
    Work::Command(Command::Create(Create {
        actor,
        numbering: Numbering::Next,
        definition: Definition::Decision(decision(1)),
    }))
}

#[tokio::test]
async fn a_runner_token_never_writes_as_the_human_alone_or_in_a_group() {
    let data = data();
    let server = &data.server;
    let runner = server
        .mint(TokenKind::Runner, "laptop", &["demo".to_owned()], None)
        .unwrap();
    let human = server
        .mint(TokenKind::Human, "ely", &["demo".to_owned()], None)
        .unwrap();
    let as_runner = server
        .authorize(Some(&bearer(&runner)), "demo")
        .unwrap()
        .caller();
    let as_human = server
        .authorize(Some(&bearer(&human)), "demo")
        .unwrap()
        .caller();
    let project = server.project("demo").unwrap();

    let refused = project
        .write(as_runner.clone(), create_command(HUMAN))
        .await
        .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    assert_eq!(project.sync_id().await.unwrap(), 0);

    // The same runner writes as an agent role.
    project
        .write(as_runner.clone(), create_command(Role::Author))
        .await
        .unwrap();

    // A mission validated by the human: the runner's group is refused, the human's taken.
    for kind in [Kind::Mission, Kind::Milestone] {
        project
            .write(
                as_human.clone(),
                Work::Command(Command::Allocate(Allocate {
                    kind,
                    ticket_type: None,
                })),
            )
            .await
            .unwrap();
    }
    for definition in [
        Definition::Mission(mission(1, &[1])),
        Definition::Milestone(milestone(1, 1)),
    ] {
        project
            .write(
                as_runner.clone(),
                Work::Command(Command::Create(Create {
                    actor: Role::Author,
                    numbering: Numbering::Allocated,
                    definition,
                })),
            )
            .await
            .unwrap();
    }
    let validate = || {
        Work::Command(Command::Group(GroupWrite {
            actor: HUMAN,
            mission: mis(1),
            changes: Group::new(vec![Change::Mission(MissionEvent::Validated {
                mission: mis(1),
            })]),
            read: Vec::new(),
        }))
    };
    let before = project.sync_id().await.unwrap();
    let refused = project.write(as_runner, validate()).await.unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    assert_eq!(project.sync_id().await.unwrap(), before);
    let Done::Written(written) = project.write(as_human, validate()).await.unwrap() else {
        panic!("not written");
    };
    assert_eq!(written.sync_id, before + 1);

    // The event keeps the id of the token that wrote it.
    let history = project.history(EntityId::Mission(mis(1))).await.unwrap();
    assert_eq!(history.last().unwrap().token, human.id);
    assert_eq!(history.first().unwrap().token, runner.id);
}

#[tokio::test]
async fn the_owner_token_writes_as_the_human() {
    let data = data();
    let owner = data
        .server
        .authorize(Some(&bearer(&data.owner)), "demo")
        .unwrap()
        .caller();
    let project = data.server.project("demo").unwrap();
    project.write(owner, create_command(HUMAN)).await.unwrap();
}

#[tokio::test]
async fn a_runner_cannot_pass_a_human_gate_by_naming_an_agent_role() {
    let data = data();
    let server = &data.server;
    let runner = server
        .mint(TokenKind::Runner, "laptop", &["demo".to_owned()], None)
        .unwrap();
    let as_runner = server
        .authorize(Some(&bearer(&runner)), "demo")
        .unwrap()
        .caller();
    let project = server.project("demo").unwrap();
    project
        .write(as_runner.clone(), create_command(Role::Author))
        .await
        .unwrap();
    let before = project.sync_id().await.unwrap();

    let accept = Work::Command(Command::Append(Append {
        actor: Role::Author,
        id: EntityId::Decision(DecisionId::new(1)),
        sequence: 1,
        event: Event::Decision(DecisionEvent::Accepted {
            decision: DecisionId::new(1),
        }),
    }));
    let refused = project.write(as_runner.clone(), accept).await.unwrap_err();
    assert!(
        refused.to_string().contains("by the human alone"),
        "{refused}"
    );

    // A step that names the human inside the record, written as a reviewer.
    project
        .write(
            as_runner.clone(),
            Work::Command(Command::Create(Create {
                actor: Role::Reviewer,
                numbering: Numbering::Next,
                definition: Definition::Ticket(ticket(1)),
            })),
        )
        .await
        .unwrap();
    let accepted_ticket = Work::Command(Command::Append(Append {
        actor: Role::Reviewer,
        id: EntityId::Ticket(TicketId::new(TicketType::Debt, 1)),
        sequence: 1,
        event: Event::Ticket(TicketEvent::Accepted {
            by: HUMAN,
            at: t(1),
        }),
    }));
    let refused = project
        .write(as_runner.clone(), accepted_ticket)
        .await
        .unwrap_err();
    assert!(
        refused.to_string().contains("the human's gate"),
        "{refused}"
    );

    // A mission validated in a group declared by an agent role.
    for kind in [Kind::Mission, Kind::Milestone] {
        project
            .write(
                as_runner.clone(),
                Work::Command(Command::Allocate(Allocate {
                    kind,
                    ticket_type: None,
                })),
            )
            .await
            .unwrap();
    }
    for definition in [
        Definition::Mission(mission(1, &[1])),
        Definition::Milestone(milestone(1, 1)),
    ] {
        project
            .write(
                as_runner.clone(),
                Work::Command(Command::Create(Create {
                    actor: Role::Author,
                    numbering: Numbering::Allocated,
                    definition,
                })),
            )
            .await
            .unwrap();
    }
    let after_setup = project.sync_id().await.unwrap();
    let validate = Work::Command(Command::Group(GroupWrite {
        actor: Role::Author,
        mission: mis(1),
        changes: Group::new(vec![Change::Mission(MissionEvent::Validated {
            mission: mis(1),
        })]),
        read: Vec::new(),
    }));
    let refused = project.write(as_runner, validate).await.unwrap_err();
    assert!(
        refused.to_string().contains("by the human alone"),
        "{refused}"
    );
    assert_eq!(project.sync_id().await.unwrap(), after_setup);
    assert_eq!(
        project
            .history(EntityId::Decision(DecisionId::new(1)))
            .await
            .unwrap()
            .len(),
        1
    );
    assert!(after_setup > before);
}
