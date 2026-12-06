//! MIS-0275 milestone 1: the files of a drive, with their versions, are in the export of
//! a project and come back from an import (DEC-0109, DEC-0117).

use minifactory_model::{DriveId, EntityId, SessionId};
use minifactory_protocol::{
    Definition, ExportedFile, FileChange, FileState, FilesBatch, Versioned,
};
use minifactory_server::{Done, Import, Project, Work};

use crate::common::*;
use crate::import::{import, owner, started};
use crate::writer::human;

const DRIVE: DriveId = DriveId::new(1);

fn change(path: &str, base: Option<u64>, content: Option<&str>) -> FileChange {
    FileChange {
        path: path.to_owned(),
        base,
        content: content.map(|text| text.as_bytes().to_vec()),
    }
}

async fn send(project: &Project, id: &str, since: Option<u64>, changes: Vec<FileChange>) {
    let batch = FilesBatch {
        batch: id.to_owned(),
        drive: DRIVE,
        session: SessionId::new(1),
        actor: HUMAN,
        since,
        changes,
    };
    match project.write(human(), Work::Files(batch)).await.unwrap() {
        Done::Files(_) => {}
        other => panic!("a batch answered {other:?}"),
    }
}

/// The live files of the drive with their versions, as a holder reads them.
async fn held(project: &Project) -> Vec<FileState> {
    let batch = FilesBatch {
        batch: format!("read-{}", project.sync_id().await.unwrap()),
        drive: DRIVE,
        session: SessionId::new(9),
        actor: HUMAN,
        since: None,
        changes: Vec::new(),
    };
    match project.write(human(), Work::Files(batch)).await.unwrap() {
        Done::Files(done) => done.answer.delta.files,
        other => panic!("a batch answered {other:?}"),
    }
}

/// A project with a drive of ten files, the third edited twice and the fourth deleted
/// after it was written, so the versions are not simply 1 to 10.
async fn with_ten_files() -> (tempfile::TempDir, std::sync::Arc<Project>) {
    let (dir, project) = started();
    let human = human();
    let work = Work::Command(minifactory_protocol::Command::Create(
        minifactory_protocol::Create {
            actor: HUMAN,
            numbering: minifactory_protocol::Numbering::Next,
            definition: Definition::Drive(drive(1)),
        },
    ));
    project.write(human, work).await.unwrap();
    let first: Vec<FileChange> = (0..10)
        .map(|n| {
            change(
                &format!("notes/file-{n}.md"),
                None,
                Some(&format!("text {n}\n")),
            )
        })
        .collect();
    send(&project, "b1", None, first).await;
    let held_now = held(&project).await;
    let third = held_now
        .iter()
        .find(|file| file.path == "notes/file-2.md")
        .unwrap()
        .version;
    send(
        &project,
        "b2",
        None,
        vec![change(
            "notes/file-2.md",
            Some(third),
            Some("text 2\nedited\n"),
        )],
    )
    .await;
    let fourth = held_now
        .iter()
        .find(|file| file.path == "notes/file-3.md")
        .unwrap()
        .version;
    send(
        &project,
        "b3",
        None,
        vec![change("notes/file-3.md", Some(fourth), None)],
    )
    .await;
    (dir, project)
}

/// Everything an export holds, read the way `project export` reads it.
async fn exported(
    project: &Project,
) -> (
    minifactory_protocol::ExportManifest,
    Vec<minifactory_protocol::ExportedEvent>,
    Vec<Versioned>,
    Vec<ExportedFile>,
) {
    let state = project.export_state().await.unwrap();
    let until = state.manifest.last_sync_id;
    let mut events = Vec::new();
    let mut after = 0;
    loop {
        let page = project.export_events(after, until, 100).await.unwrap();
        events.extend(page.events);
        after = page.next;
        if page.done {
            break;
        }
    }
    let files = project.export_files(until).await.unwrap();
    (state.manifest, events, state.entities, files)
}

async fn import_all(
    source: &Project,
    target: &Project,
    skip_files: bool,
) -> Result<Done, minifactory_protocol::Refusal> {
    let (manifest, events, snapshots, files) = exported(source).await;
    import(target, owner(), Import::Begin(manifest)).await?;
    import(target, owner(), Import::Events(events)).await?;
    import(target, owner(), Import::Settings(Vec::new())).await?;
    if !skip_files {
        let until = source.sync_id().await.unwrap();
        for drive in drives_of(&files) {
            let bundle = source.export_file_bundle(drive, until).await.unwrap();
            let own: Vec<ExportedFile> = files
                .iter()
                .filter(|file| file.drive == drive)
                .cloned()
                .collect();
            import(
                target,
                owner(),
                Import::Files {
                    drive,
                    files: own,
                    bundle,
                },
            )
            .await?;
        }
    }
    import(target, owner(), Import::Finish(snapshots)).await
}

fn drives_of(files: &[ExportedFile]) -> Vec<DriveId> {
    let mut drives: Vec<DriveId> = files.iter().map(|file| file.drive).collect();
    drives.dedup();
    drives
}

#[tokio::test]
async fn a_drive_of_ten_files_exports_and_imports_with_the_same_files_and_versions() {
    let (_source_dir, source) = with_ten_files().await;
    let (manifest, _, _, files) = exported(&source).await;
    // Ten files were written, one was deleted: nine are live.
    assert_eq!(manifest.drive_files, 9);
    assert_eq!(files.len(), 9);
    let before = held(&source).await;
    let (_dir, target) = started();
    import_all(&source, &target, false).await.unwrap();
    assert_eq!(held(&target).await, before);
    let edited = before
        .iter()
        .find(|file| file.path == "notes/file-2.md")
        .unwrap();
    assert_eq!(edited.content.as_deref(), Some(&b"text 2\nedited\n"[..]));
    assert!(
        before.iter().all(|file| file.path != "notes/file-3.md"),
        "a deleted file is not exported"
    );
}

#[tokio::test]
async fn a_project_that_travelled_takes_the_next_change_from_the_version_it_had() {
    let (_source_dir, source) = with_ten_files().await;
    let (_dir, target) = started();
    import_all(&source, &target, false).await.unwrap();
    let file = held(&target)
        .await
        .into_iter()
        .find(|file| file.path == "notes/file-0.md")
        .unwrap();
    send(
        &target,
        "after-import",
        None,
        vec![change(
            "notes/file-0.md",
            Some(file.version),
            Some("text 0\nmore\n"),
        )],
    )
    .await;
    let now = held(&target)
        .await
        .into_iter()
        .find(|file| file.path == "notes/file-0.md")
        .unwrap();
    assert!(now.version > file.version);
    assert!(
        !held(&target)
            .await
            .iter()
            .any(|file| file.path.contains("conflict")),
        "the change applied: the imported version was the file's version"
    );
}

#[tokio::test]
async fn an_import_with_a_drive_missing_its_files_is_refused_and_the_project_stays_importing() {
    let (_source_dir, source) = with_ten_files().await;
    let (_dir, target) = started();
    let refused = import_all(&source, &target, true).await.unwrap_err();
    assert!(refused.to_string().contains("drive files"), "{refused}");
    let write = Work::Command(minifactory_protocol::Command::ChangeSettings(
        minifactory_protocol::ChangeSettings {
            actor: HUMAN,
            setting: minifactory_model::Setting::FixRounds(1),
        },
    ));
    let still = target.write(human(), write).await.unwrap_err();
    assert!(still.to_string().contains("importing"), "{still}");
}

#[tokio::test]
async fn a_file_whose_content_is_missing_or_whose_version_is_too_new_is_refused() {
    let (_source_dir, source) = with_ten_files().await;
    let (manifest, events, _, files) = exported(&source).await;
    let until = manifest.last_sync_id;
    let bundle = source.export_file_bundle(DRIVE, until).await.unwrap();
    let (_dir, target) = started();
    import(&target, owner(), Import::Begin(manifest))
        .await
        .unwrap();
    import(&target, owner(), Import::Events(events))
        .await
        .unwrap();
    let mut short = bundle.clone();
    short.files.pop();
    let refused = import(
        &target,
        owner(),
        Import::Files {
            drive: DRIVE,
            files: files.clone(),
            bundle: short,
        },
    )
    .await
    .unwrap_err();
    assert!(refused.to_string().contains("bundle"), "{refused}");
    let mut future = files.clone();
    future[0].version = until + 5;
    let refused = import(
        &target,
        owner(),
        Import::Files {
            drive: DRIVE,
            files: future,
            bundle,
        },
    )
    .await
    .unwrap_err();
    assert!(refused.to_string().contains("version"), "{refused}");
}

#[tokio::test]
async fn files_for_a_drive_the_export_does_not_hold_are_refused() {
    let (_source_dir, source) = with_ten_files().await;
    let (manifest, _, _, files) = exported(&source).await;
    let bundle = source
        .export_file_bundle(DRIVE, manifest.last_sync_id)
        .await
        .unwrap();
    let (_dir, target) = started();
    import(&target, owner(), Import::Begin(manifest))
        .await
        .unwrap();
    let refused = import(
        &target,
        owner(),
        Import::Files {
            drive: DRIVE,
            files,
            bundle,
        },
    )
    .await
    .unwrap_err();
    assert!(
        refused
            .to_string()
            .contains(&EntityId::Drive(DRIVE).to_string()),
        "{refused}"
    );
}
