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
const SCHEMA: u32 = 13;

pub(crate) fn started() -> (tempfile::TempDir, Arc<Project>) {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    Server::init(&data).unwrap();
    let server = Server::open(&data).unwrap();
    server.create_project("demo", None).unwrap();
    let project = server.project("demo").unwrap();
    (dir, project)
}

pub(crate) fn owner() -> Caller {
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
        drive_files: 0,
        settings: 0,
        settings_record: Default::default(),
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

pub(crate) async fn import(
    project: &Project,
    caller: Caller,
    step: Import,
) -> Result<Done, Refusal> {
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

/// A project with three Settings changes: a role model, a gate policy and the budget.
async fn project_with_settings() -> (tempfile::TempDir, Arc<Project>) {
    use minifactory_model::{AgentRole, Gate, ModelName, Policy, Setting};
    use minifactory_protocol::ChangeSettings;
    let (dir, project) = started();
    let human = Caller::new("tok-human", TokenKind::Human);
    for setting in [
        Setting::Model(AgentRole::Coder, "opus".parse::<ModelName>().unwrap()),
        Setting::Gate(Gate::TriageTicket, Policy::Auto),
        Setting::MonthlyBudget(Some(5000)),
    ] {
        let work = Work::Command(Command::ChangeSettings(ChangeSettings {
            actor: HUMAN,
            setting,
        }));
        project.write(human.clone(), work).await.unwrap();
    }
    (dir, project)
}

/// What the export of `project` says about its Settings, and the events it holds.
async fn exported_settings(
    project: &Project,
) -> (ExportManifest, Vec<minifactory_protocol::ExportedSetting>) {
    let state = project.export_state().await.unwrap();
    let rows = project
        .export_settings(state.manifest.last_sync_id)
        .await
        .unwrap();
    (state.manifest, rows)
}

#[tokio::test]
async fn settings_travel_with_an_export_and_read_back_the_same() {
    let (_source_dir, source) = project_with_settings().await;
    let (manifest, rows) = exported_settings(&source).await;
    assert_eq!(manifest.settings, 3);
    let (_dir, target) = started();
    import(&target, owner(), Import::Begin(manifest))
        .await
        .unwrap();
    import(&target, owner(), Import::Settings(rows.clone()))
        .await
        .unwrap();
    import(&target, owner(), Import::Finish(Vec::new()))
        .await
        .unwrap();
    assert_eq!(
        target.settings().await.unwrap(),
        source.settings().await.unwrap()
    );
    assert_eq!(
        exported_settings(&target).await.1,
        rows,
        "the events keep their sequence, actor, token and time"
    );
}

#[tokio::test]
async fn a_project_with_no_settings_exports_a_count_of_zero_and_imports_the_defaults() {
    let (_source_dir, source) = started();
    let (manifest, rows) = exported_settings(&source).await;
    assert_eq!(manifest.settings, 0);
    assert!(rows.is_empty());
    let (_dir, target) = started();
    import(&target, owner(), Import::Begin(manifest))
        .await
        .unwrap();
    import(&target, owner(), Import::Settings(rows))
        .await
        .unwrap();
    import(&target, owner(), Import::Finish(Vec::new()))
        .await
        .unwrap();
    assert_eq!(target.settings().await.unwrap().sequence, 0);
}

#[tokio::test]
async fn settings_altered_after_the_export_are_refused_and_the_project_stays_importing() {
    let (_source_dir, source) = project_with_settings().await;
    let (manifest, mut rows) = exported_settings(&source).await;
    rows[2].event = rows[2].event.replace("5000", "9000");
    assert_ne!(rows[2].event, exported_settings(&source).await.1[2].event);
    let (_dir, target) = started();
    import(&target, owner(), Import::Begin(manifest))
        .await
        .unwrap();
    import(&target, owner(), Import::Settings(rows))
        .await
        .unwrap();
    let refused = import(&target, owner(), Import::Finish(Vec::new()))
        .await
        .unwrap_err();
    assert!(refused.to_string().contains("settings"), "{refused}");
    // Still importing: a write other than an import step is refused.
    let write = Work::Command(Command::ChangeSettings(
        minifactory_protocol::ChangeSettings {
            actor: HUMAN,
            setting: minifactory_model::Setting::FixRounds(1),
        },
    ));
    let human = Caller::new("tok-human", TokenKind::Human);
    let refused = target.write(human, write).await.unwrap_err();
    assert!(refused.to_string().contains("importing"), "{refused}");
}

#[test]
fn a_manifest_written_before_settings_travelled_reads_as_no_settings() {
    let old = r#"{"schema":5,"last_sync_id":0,"counters":{},"events":0,"entities":0,"saves":0}"#;
    let manifest: ExportManifest = serde_json::from_str(old).unwrap();
    assert_eq!(manifest.settings, 0);
    assert_eq!(
        manifest.settings_record,
        minifactory_model::Settings::default()
    );
}
