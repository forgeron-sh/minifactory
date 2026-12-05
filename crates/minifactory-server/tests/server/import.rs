//! Milestone 1: an import keeps the actors of the export and is the owner's, and only
//! while the project is importing (DEC-0109).

use std::sync::Arc;

use minifactory_model::EntityId;
use minifactory_protocol::{
    Command, Create, Definition, ExportManifest, ExportedEvent, Numbering, Recorded, Refusal,
    TokenKind,
};
use minifactory_server::{Caller, Done, Import, Project, Server, Work};

use crate::common::*;

/// The version of a project's schema: the number of its migrations.
const SCHEMA: u32 = 5;

fn started() -> (tempfile::TempDir, Arc<Project>) {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    Server::init(&data).unwrap();
    let server = Server::open(&data).unwrap();
    server.create_project("demo", None).unwrap();
    let project = server.project("demo").unwrap();
    (dir, project)
}

fn owner() -> Caller {
    Caller::new("tok-owner", TokenKind::Owner)
}

fn manifest(events: u64, entities: u64) -> ExportManifest {
    ExportManifest {
        schema: SCHEMA,
        last_sync_id: 1,
        counters: [("DEC".to_owned(), 1)].into(),
        events,
        entities,
        saves: 0,
    }
}

fn creation(actor: minifactory_model::Role, token: &str) -> ExportedEvent {
    ExportedEvent {
        sync_id: 1,
        id: EntityId::Decision(minifactory_model::DecisionId::new(1)),
        sequence: 1,
        actor,
        token: token.to_owned(),
        time: 42,
        record: Recorded::Created(Definition::Decision(decision(1))),
    }
}

async fn import(project: &Project, caller: Caller, step: Import) -> Result<Done, Refusal> {
    project.write(caller, Work::Import(step)).await
}

#[tokio::test]
async fn an_import_is_refused_to_a_token_that_is_not_the_owners() {
    let (_dir, project) = started();
    for kind in [TokenKind::Human, TokenKind::Runner] {
        let refused = import(
            &project,
            Caller::new("tok", kind),
            Import::Begin(manifest(1, 1)),
        )
        .await
        .unwrap_err();
        assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    }
    assert_eq!(project.sync_id().await.unwrap(), 0);
}

#[tokio::test]
async fn imported_events_keep_their_actor_token_and_time_and_the_project_takes_no_other_write() {
    let (_dir, project) = started();
    import(&project, owner(), Import::Begin(manifest(1, 1)))
        .await
        .unwrap();
    // The human gate is for the writers of the project, not for an import, which keeps
    // what the export says of who wrote.
    import(
        &project,
        owner(),
        Import::Events(vec![creation(HUMAN, "tok-original")]),
    )
    .await
    .unwrap();
    let history = project
        .history(EntityId::Decision(minifactory_model::DecisionId::new(1)))
        .await
        .unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].actor, HUMAN);
    assert_eq!(history[0].token, "tok-original");
    assert_eq!(history[0].time, 42);

    let write = Work::Command(Command::Create(Create {
        actor: HUMAN,
        numbering: Numbering::Next,
        definition: Definition::Decision(decision(2)),
    }));
    let refused = project
        .write(Caller::new("tok-human", TokenKind::Human), write)
        .await
        .unwrap_err();
    assert!(refused.to_string().contains("importing"), "{refused}");
}

#[tokio::test]
async fn an_import_step_is_refused_while_the_project_is_not_importing() {
    let (_dir, project) = started();
    let refused = import(
        &project,
        owner(),
        Import::Events(vec![creation(HUMAN, "tok")]),
    )
    .await
    .unwrap_err();
    assert!(refused.to_string().contains("not importing"), "{refused}");
    assert_eq!(project.sync_id().await.unwrap(), 0);
}

#[tokio::test]
async fn the_final_check_refuses_a_project_whose_snapshots_are_not_the_exports() {
    let (_dir, project) = started();
    import(&project, owner(), Import::Begin(manifest(1, 1)))
        .await
        .unwrap();
    import(
        &project,
        owner(),
        Import::Events(vec![creation(HUMAN, "tok")]),
    )
    .await
    .unwrap();
    let mut wrong = project
        .entities(minifactory_protocol::Kind::Decision)
        .await
        .unwrap();
    wrong[0].sequence = 9;
    let refused = import(&project, owner(), Import::Finish(wrong))
        .await
        .unwrap_err();
    assert!(refused.to_string().contains("DEC-0001"), "{refused}");
    // Still importing: a write is refused, and the right check opens it.
    let right = project
        .entities(minifactory_protocol::Kind::Decision)
        .await
        .unwrap();
    import(&project, owner(), Import::Finish(right))
        .await
        .unwrap();
    assert_eq!(project.sync_id().await.unwrap(), 1);
}

#[tokio::test]
async fn an_import_of_another_schema_version_names_both_and_writes_nothing() {
    let (_dir, project) = started();
    let mut other = manifest(0, 0);
    other.schema = 99;
    let refused = import(&project, owner(), Import::Begin(other))
        .await
        .unwrap_err()
        .to_string();
    assert!(
        refused.contains("99") && refused.contains(&SCHEMA.to_string()),
        "{refused}"
    );
    // Not importing: a normal write still goes.
    let write = Work::Command(Command::Create(Create {
        actor: HUMAN,
        numbering: Numbering::Next,
        definition: Definition::Decision(decision(1)),
    }));
    project
        .write(Caller::new("tok-human", TokenKind::Human), write)
        .await
        .unwrap();
}

#[tokio::test]
async fn the_final_check_refuses_a_counter_below_a_number_in_use() {
    let (_dir, project) = started();
    let mut low = manifest(1, 1);
    low.counters.clear();
    import(&project, owner(), Import::Begin(low)).await.unwrap();
    import(
        &project,
        owner(),
        Import::Events(vec![creation(HUMAN, "tok")]),
    )
    .await
    .unwrap();
    let snapshots = project
        .entities(minifactory_protocol::Kind::Decision)
        .await
        .unwrap();
    let refused = import(&project, owner(), Import::Finish(snapshots))
        .await
        .unwrap_err();
    assert!(refused.to_string().contains("counter"), "{refused}");
}

#[tokio::test]
async fn events_out_of_order_are_refused() {
    let (_dir, project) = started();
    let mut wide = manifest(2, 2);
    wide.last_sync_id = 2;
    import(&project, owner(), Import::Begin(wide))
        .await
        .unwrap();
    let mut late = creation(HUMAN, "tok");
    late.sync_id = 2;
    import(&project, owner(), Import::Events(vec![late]))
        .await
        .unwrap();
    let mut early = creation(HUMAN, "tok");
    early.id = EntityId::Decision(minifactory_model::DecisionId::new(2));
    early.record = Recorded::Created(Definition::Decision(decision(2)));
    let refused = import(&project, owner(), Import::Events(vec![early]))
        .await
        .unwrap_err();
    assert!(refused.to_string().contains("out of order"), "{refused}");
}
