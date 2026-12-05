//! Milestone 2: one writer per project. Numbers are handed out once, an append that read
//! a moved entity is refused, a group is all or none, `syncId` moves once per accepted
//! write, and a drive save is judged against its caps before a file is written.

use std::sync::Arc;

use minifactory_model::{
    Change, DecisionEvent, DecisionId, DriveId, EntityId, FixId, Group, MilestoneEvent, Role,
    SessionEvent, SessionId,
};
use minifactory_protocol::{
    Allocate, Append, Bundle, BundleFile, Command, Create, Definition, Entity, Event, GroupWrite,
    Kind, Numbering, Recorded, Refusal, TokenKind, Version, Written,
};
use minifactory_server::{Caller, Done, Project, Work};
use tempfile::TempDir;

use crate::common::*;

pub struct Opened {
    pub dir: TempDir,
    pub project: Arc<Project>,
}

pub fn opened() -> Opened {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    let project = Arc::new(Project::open("demo", &path).unwrap());
    Opened { dir, project }
}

pub fn human() -> Caller {
    Caller::new("tok-human", TokenKind::Human)
}

pub async fn create(project: &Project, definition: Definition) -> Result<Written, Refusal> {
    create_as(project, human(), HUMAN, definition).await
}

pub async fn create_as(
    project: &Project,
    caller: Caller,
    actor: Role,
    definition: Definition,
) -> Result<Written, Refusal> {
    let work = Work::Command(Command::Create(Create {
        actor,
        numbering: Numbering::Next,
        definition,
    }));
    match project.write(caller, work).await? {
        Done::Written(written) => Ok(written),
        other => panic!("a creation answered {other:?}"),
    }
}

pub async fn append(
    project: &Project,
    id: EntityId,
    sequence: u64,
    event: Event,
) -> Result<Written, Refusal> {
    let work = Work::Command(Command::Append(Append {
        actor: HUMAN,
        id,
        sequence,
        event,
    }));
    match project.write(human(), work).await? {
        Done::Written(written) => Ok(written),
        other => panic!("an append answered {other:?}"),
    }
}

async fn allocate(project: &Project, kind: Kind) -> EntityId {
    match project
        .write(
            human(),
            Work::Command(Command::Allocate(Allocate {
                kind,
                ticket_type: None,
            })),
        )
        .await
        .unwrap()
    {
        Done::Allocated(allocated) => allocated.id,
        other => panic!("an allocation answered {other:?}"),
    }
}

fn accepted() -> Event {
    Event::Decision(DecisionEvent::Accepted {
        decision: DecisionId::new(1),
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn fifty_creations_at_once_get_the_numbers_one_to_fifty() {
    let opened = opened();
    let mut tasks = Vec::new();
    for _ in 0..50 {
        let project = Arc::clone(&opened.project);
        tasks.push(tokio::spawn(async move {
            // Every definition names number 1: the writer numbers them.
            create(&project, Definition::Decision(decision(1)))
                .await
                .unwrap()
        }));
    }
    let mut numbers = Vec::new();
    let mut sync_ids = Vec::new();
    for task in tasks {
        let written = task.await.unwrap();
        sync_ids.push(written.sync_id);
        let entity = &written.entities.first().unwrap().entity;
        numbers.push(entity.id());
    }
    numbers.sort();
    let expected: Vec<EntityId> = (1..=50)
        .map(|n| EntityId::Decision(DecisionId::new(n)))
        .collect();
    assert_eq!(numbers, expected);
    sync_ids.sort_unstable();
    assert_eq!(sync_ids, (1..=50).collect::<Vec<u64>>());
    let listed = opened.project.entities(Kind::Decision).await.unwrap();
    assert_eq!(listed.len(), 50);
}

#[tokio::test]
async fn an_append_that_read_a_moved_entity_is_refused_and_writes_nothing() {
    let opened = opened();
    let project = &opened.project;
    let id = EntityId::Decision(DecisionId::new(1));
    create(project, Definition::Decision(decision(1)))
        .await
        .unwrap();
    append(project, id, 1, accepted()).await.unwrap();
    let before = project.sync_id().await.unwrap();

    let refused = append(
        project,
        id,
        1,
        Event::Decision(DecisionEvent::Rejected {
            decision: DecisionId::new(1),
        }),
    )
    .await
    .unwrap_err();
    assert_eq!(
        refused,
        Refusal::Moved {
            id,
            expected: 1,
            current: 2
        }
    );
    assert!(refused.to_string().contains("now at 2"), "{refused}");
    assert_eq!(project.sync_id().await.unwrap(), before);
    assert_eq!(project.history(id).await.unwrap().len(), 2);
    assert_eq!(project.entity(id).await.unwrap().unwrap().sequence, 2);
}

#[tokio::test]
async fn sync_id_moves_by_one_per_accepted_write_and_not_on_a_refusal() {
    let opened = opened();
    let project = &opened.project;
    let id = EntityId::Decision(DecisionId::new(1));
    assert_eq!(project.sync_id().await.unwrap(), 0);
    let created = create(project, Definition::Decision(decision(1)))
        .await
        .unwrap();
    assert_eq!(created.sync_id, 1);
    assert_eq!(project.sync_id().await.unwrap(), 1);
    let fix = allocate(project, Kind::Fix).await;
    assert_eq!(fix, EntityId::Fix(FixId::new(1)));
    assert_eq!(project.sync_id().await.unwrap(), 2);

    // Refused by the model: a decision accepted twice.
    append(project, id, 1, accepted()).await.unwrap();
    assert_eq!(project.sync_id().await.unwrap(), 3);
    let refused = append(project, id, 2, accepted()).await.unwrap_err();
    assert!(matches!(refused, Refusal::Model { .. }), "{refused:?}");
    assert_eq!(project.sync_id().await.unwrap(), 3);

    // Refused before the model: an entity that does not exist.
    let missing = append(
        project,
        EntityId::Decision(DecisionId::new(9)),
        1,
        accepted(),
    )
    .await
    .unwrap_err();
    assert!(matches!(missing, Refusal::NotFound { .. }), "{missing:?}");
    assert_eq!(project.sync_id().await.unwrap(), 3);

    // The history keeps each record with its syncId, actor and token.
    let history = project.history(id).await.unwrap();
    assert_eq!(
        history
            .iter()
            .map(|logged| (logged.sync_id, logged.sequence))
            .collect::<Vec<_>>(),
        vec![(1, 1), (3, 2)]
    );
    assert!(matches!(
        history.first().unwrap().record,
        Recorded::Created(_)
    ));
    assert!(history.iter().all(|logged| logged.token == "tok-human"));
    assert!(history.iter().all(|logged| logged.actor == HUMAN));
}

/// MIS-0001 with MIL-0001 and MIL-0002, its numbers allocated first since the mission
/// names its milestones.
async fn mission_with_plan(project: &Project) {
    for kind in [Kind::Mission, Kind::Milestone, Kind::Milestone] {
        allocate(project, kind).await;
    }
    for definition in [
        Definition::Mission(mission(1, &[1, 2])),
        Definition::Milestone(milestone(1, 1)),
        Definition::Milestone(milestone(2, 1)),
    ] {
        let work = Work::Command(Command::Create(Create {
            actor: HUMAN,
            numbering: Numbering::Allocated,
            definition,
        }));
        project.write(human(), work).await.unwrap();
    }
}

async fn group(
    project: &Project,
    changes: Vec<Change>,
    read: Vec<Version>,
) -> Result<Written, Refusal> {
    let work = Work::Command(Command::Group(GroupWrite {
        actor: HUMAN,
        mission: mis(1),
        changes: Group::new(changes),
        read,
    }));
    match project.write(human(), work).await? {
        Done::Written(written) => Ok(written),
        other => panic!("a group answered {other:?}"),
    }
}

#[tokio::test]
async fn a_group_with_one_refused_change_writes_none_of_its_changes() {
    let opened = opened();
    let project = &opened.project;
    mission_with_plan(project).await;
    let validated = group(
        project,
        vec![Change::Mission(
            minifactory_model::MissionEvent::Validated { mission: mis(1) },
        )],
        Vec::new(),
    )
    .await
    .unwrap();
    assert_eq!(validated.entities.len(), 1);

    let before_sync = project.sync_id().await.unwrap();
    let before: Vec<_> = [
        EntityId::Mission(mis(1)),
        EntityId::Milestone(mil(1)),
        EntityId::Milestone(mil(2)),
    ]
    .into_iter()
    .map(|id| (id, ()))
    .collect();
    let mut snapshots = Vec::new();
    for (id, ()) in &before {
        snapshots.push(project.entity(*id).await.unwrap());
    }

    // The start of MIL-0001 is valid alone; MIL-0002 cannot start before it is done.
    let refused = group(
        project,
        vec![
            Change::Mission(minifactory_model::MissionEvent::Started { mission: mis(1) }),
            Change::Milestone(MilestoneEvent::Started { milestone: mil(1) }),
            Change::Milestone(MilestoneEvent::Started { milestone: mil(2) }),
        ],
        Vec::new(),
    )
    .await
    .unwrap_err();
    assert!(matches!(refused, Refusal::Model { .. }), "{refused:?}");
    assert_eq!(project.sync_id().await.unwrap(), before_sync);
    for ((id, ()), snapshot) in before.iter().zip(&snapshots) {
        assert_eq!(&project.entity(*id).await.unwrap(), snapshot, "{id}");
    }

    // The same group without the refused change is written, under one syncId.
    let written = group(
        project,
        vec![
            Change::Mission(minifactory_model::MissionEvent::Started { mission: mis(1) }),
            Change::Milestone(MilestoneEvent::Started { milestone: mil(1) }),
        ],
        vec![Version {
            id: EntityId::Milestone(mil(1)),
            sequence: 1,
        }],
    )
    .await
    .unwrap();
    assert_eq!(written.sync_id, before_sync + 1);
    assert_eq!(written.entities.len(), 2);
    assert_eq!(project.sync_id().await.unwrap(), before_sync + 1);

    // A group that read an entity which moved since is refused.
    let moved = group(
        project,
        vec![Change::Milestone(MilestoneEvent::TestsWritten {
            milestone: mil(1),
            tests: "aa".parse().unwrap(),
        })],
        vec![Version {
            id: EntityId::Milestone(mil(1)),
            sequence: 1,
        }],
    )
    .await
    .unwrap_err();
    assert!(
        matches!(moved, Refusal::Moved { current: 2, .. }),
        "{moved:?}"
    );
    assert_eq!(project.sync_id().await.unwrap(), before_sync + 1);
}

#[tokio::test]
async fn a_flow_event_alone_and_a_creation_never_allocated_are_refused() {
    let opened = opened();
    let project = &opened.project;
    mission_with_plan(project).await;
    let alone = append(
        project,
        EntityId::Milestone(mil(1)),
        1,
        Event::Milestone(MilestoneEvent::Started { milestone: mil(1) }),
    )
    .await
    .unwrap_err();
    assert_eq!(
        alone.to_string(),
        "MIL-0001: a flow record is written with write_group, on its mission's board"
    );
    let work = Work::Command(Command::Create(Create {
        actor: HUMAN,
        numbering: Numbering::Allocated,
        definition: Definition::Decision(decision(4)),
    }));
    let never = project.write(human(), work).await.unwrap_err();
    assert_eq!(
        never.to_string(),
        "DEC-0004 was never allocated: its counter's last is nothing"
    );
}

fn text_file(path: &str, size: usize) -> BundleFile {
    BundleFile {
        path: path.to_owned(),
        bytes: vec![b'a'; size],
    }
}

async fn save(project: &Project, drive: DriveId, bundle: Bundle) -> Result<Done, Refusal> {
    project
        .write(
            human(),
            Work::Save {
                drive,
                actor: HUMAN,
                bundle,
                message: String::new(),
                expected: None,
            },
        )
        .await
}

fn saves_on_disk(opened: &Opened, drive: DriveId) -> usize {
    let dir = opened
        .dir
        .path()
        .join("demo/blobs/drives")
        .join(drive.to_string());
    std::fs::read_dir(dir).map_or(0, |entries| {
        entries
            .filter(|entry| {
                !entry
                    .as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with('.')
            })
            .count()
    })
}

#[tokio::test]
async fn a_save_above_its_drive_caps_is_refused_before_any_file_is_written() {
    let opened = opened();
    let project = &opened.project;
    let drive = DriveId::new(1);
    let notebook_drive = DriveId::new(2);
    create(project, Definition::Drive(super::common::drive(1)))
        .await
        .unwrap();
    create(project, Definition::Drive(notebook(2)))
        .await
        .unwrap();
    let before = project.sync_id().await.unwrap();

    let large = Bundle {
        files: vec![text_file("big.md", 10 * 1024 * 1024 + 1)],
    };
    let refused = save(project, drive, large.clone()).await.unwrap_err();
    assert!(
        refused.to_string().contains("over the cap of 10485760"),
        "{refused}"
    );
    let many = Bundle {
        files: (0..1001)
            .map(|n| text_file(&format!("n{n}.md"), 1))
            .collect(),
    };
    let refused = save(project, drive, many.clone()).await.unwrap_err();
    assert!(
        refused.to_string().contains("over the cap of 1000"),
        "{refused}"
    );
    assert_eq!(saves_on_disk(&opened, drive), 0);
    assert_eq!(project.sync_id().await.unwrap(), before);

    // The notebook's caps are larger, and refused above them in the same way.
    let Done::Saved(saved) = save(project, notebook_drive, large).await.unwrap() else {
        panic!("not a save");
    };
    assert_eq!(saved.save.save, 1);
    assert_eq!(saved.sync_id, before + 1);
    save(project, notebook_drive, many).await.unwrap();
    let too_large = Bundle {
        files: vec![text_file("big.md", 50 * 1024 * 1024 + 1)],
    };
    let refused = save(project, notebook_drive, too_large).await.unwrap_err();
    assert!(
        refused.to_string().contains("over the cap of 52428800"),
        "{refused}"
    );
    let too_many = Bundle {
        files: (0..10_001)
            .map(|n| text_file(&format!("n{n}.md"), 1))
            .collect(),
    };
    let refused = save(project, notebook_drive, too_many).await.unwrap_err();
    assert!(
        refused.to_string().contains("over the cap of 10000"),
        "{refused}"
    );
    assert_eq!(saves_on_disk(&opened, notebook_drive), 2);
    assert_eq!(project.saves(notebook_drive).await.unwrap().len(), 2);
}

#[tokio::test]
async fn a_save_reads_back_whole_and_a_bad_path_is_refused() {
    let opened = opened();
    let project = &opened.project;
    let drive = DriveId::new(1);
    create(project, Definition::Drive(super::common::drive(1)))
        .await
        .unwrap();
    let bundle = Bundle {
        files: vec![
            BundleFile {
                path: "a.md".to_owned(),
                bytes: b"# A\n".to_vec(),
            },
            BundleFile {
                path: "notes/b.md".to_owned(),
                bytes: b"# B\n".to_vec(),
            },
        ],
    };
    // A save left on disk by a process stopped before its commit does not hold its number.
    let orphan = opened.dir.path().join("demo/blobs/drives/DRV-0001/1");
    std::fs::create_dir_all(&orphan).unwrap();
    std::fs::write(orphan.join("stale.md"), "stale").unwrap();
    save(project, drive, bundle.clone()).await.unwrap();
    assert_eq!(project.save_files(drive, 1).await.unwrap(), Some(bundle));
    assert_eq!(project.save_files(drive, 2).await.unwrap(), None);

    let escape = Bundle {
        files: vec![text_file("../outside.md", 1)],
    };
    let refused = save(project, drive, escape).await.unwrap_err();
    assert!(refused.to_string().contains("'..'"), "{refused}");
    assert!(
        !opened
            .dir
            .path()
            .join("demo/blobs/drives/outside.md")
            .exists()
    );
}

#[tokio::test]
async fn a_session_log_is_appended_and_read_back() {
    let opened = opened();
    let project = &opened.project;
    let session_id = SessionId::new(1);
    create(project, Definition::Session(session(1)))
        .await
        .unwrap();
    for chunk in ["one\n", "two\n"] {
        project
            .write(
                human(),
                Work::Log {
                    session: session_id,
                    actor: Role::Coder,
                    bytes: chunk.as_bytes().to_vec(),
                },
            )
            .await
            .unwrap();
    }
    assert_eq!(
        project.log(session_id).await.unwrap(),
        Some(b"one\ntwo\n".to_vec())
    );
    let missing = project
        .write(
            human(),
            Work::Log {
                session: SessionId::new(2),
                actor: Role::Coder,
                bytes: b"x".to_vec(),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(missing, Refusal::NotFound { .. }), "{missing:?}");
    let heartbeat = append(
        project,
        EntityId::Session(session_id),
        1,
        Event::Session(SessionEvent::Heartbeat { at: t(10) }),
    )
    .await
    .unwrap();
    assert!(matches!(
        heartbeat.entities.first().unwrap().entity,
        Entity::Session(_)
    ));
}

#[tokio::test]
async fn a_project_reopened_keeps_its_state_and_its_counters() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    {
        let project = Project::open("demo", &path).unwrap();
        create(&project, Definition::Decision(decision(1)))
            .await
            .unwrap();
    }
    let project = Project::open("demo", &path).unwrap();
    let second = create(&project, Definition::Decision(decision(1)))
        .await
        .unwrap();
    assert_eq!(second.sync_id, 2);
    assert_eq!(
        second.entities.first().unwrap().entity.id(),
        EntityId::Decision(DecisionId::new(2))
    );
    assert!(Project::create(&path).is_err());
}
