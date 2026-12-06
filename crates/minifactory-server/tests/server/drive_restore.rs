//! MIS-0275 milestone 2: `drive save` records the files a drive holds now, and `drive
//! restore` brings them back as ordinary changes, so the other holders follow and a file
//! someone else changed since is kept as a copy (DEC-0117).

use minifactory_model::{DriveId, SessionId};
use minifactory_protocol::{
    Definition, FileChange, FileResult, FilesAnswer, FilesBatch, FilesRestore, Refusal, SaveInfo,
};
use minifactory_server::{Done, Project, Work};

use crate::common::*;
use crate::writer::{create, human, opened};

const DRIVE: DriveId = DriveId::new(1);

fn change(path: &str, base: Option<u64>, content: Option<&str>) -> FileChange {
    FileChange {
        path: path.to_owned(),
        base,
        content: content.map(|text| text.as_bytes().to_vec()),
    }
}

fn batch(id: &str, session: u32, since: Option<u64>, changes: Vec<FileChange>) -> FilesBatch {
    FilesBatch {
        batch: id.to_owned(),
        drive: DRIVE,
        session: SessionId::new(session),
        actor: HUMAN,
        since,
        changes,
    }
}

async fn send(project: &Project, batch: FilesBatch) -> FilesAnswer {
    match project.write(human(), Work::Files(batch)).await.unwrap() {
        Done::Files(done) => done.answer,
        other => panic!("a batch answered {other:?}"),
    }
}

async fn save(project: &Project, message: &str) -> Result<SaveInfo, Refusal> {
    let work = Work::SaveFiles {
        drive: DRIVE,
        actor: HUMAN,
        message: message.to_owned(),
    };
    match project.write(human(), work).await? {
        Done::Saved(saved) => Ok(saved.save),
        other => panic!("a save answered {other:?}"),
    }
}

async fn restore(
    project: &Project,
    id: &str,
    session: u32,
    save: u64,
    since: u64,
) -> Result<FilesAnswer, Refusal> {
    let work = Work::RestoreFiles(FilesRestore {
        batch: id.to_owned(),
        drive: DRIVE,
        session: SessionId::new(session),
        actor: HUMAN,
        save,
        since,
    });
    match project.write(human(), work).await? {
        Done::Files(done) => Ok(done.answer),
        other => panic!("a restore answered {other:?}"),
    }
}

fn text(answer: &FilesAnswer, path: &str) -> Option<String> {
    answer
        .delta
        .files
        .iter()
        .find(|file| file.path == path)
        .and_then(|file| file.content.as_ref())
        .map(|bytes| String::from_utf8(bytes.clone()).unwrap())
}

fn version(answer: &FilesAnswer, path: &str) -> u64 {
    answer
        .delta
        .files
        .iter()
        .find(|file| file.path == path)
        .unwrap()
        .version
}

async fn with_drive() -> crate::writer::Opened {
    let opened = opened();
    create(&opened.project, Definition::Drive(drive(1)))
        .await
        .unwrap();
    opened
}

#[tokio::test]
async fn a_save_records_the_files_the_drive_holds_now_and_a_restore_brings_them_back() {
    let opened = with_drive().await;
    let project = &opened.project;
    let first = send(
        project,
        batch(
            "b1",
            1,
            None,
            vec![
                change("a.md", None, Some("one\n")),
                change("b.md", None, Some("keep\n")),
            ],
        ),
    )
    .await;
    // A second session holds the drive and has seen the first batch.
    let seen = send(project, batch("hold", 2, None, Vec::new())).await;
    assert_eq!(seen.delta.files.len(), 2);
    let saved = save(project, "before the rewrite").await.unwrap();
    assert_eq!((saved.save, saved.files), (1, 2));
    assert_eq!(saved.message, "before the rewrite");

    let a = version(&first, "a.md");
    let b = version(&first, "b.md");
    let edited = send(
        project,
        batch(
            "b2",
            1,
            Some(first.sync_id),
            vec![
                change("a.md", Some(a), Some("one\ntwo\n")),
                change("b.md", Some(b), None),
                change("c.md", None, Some("new\n")),
            ],
        ),
    )
    .await;
    let since = edited.sync_id;

    let restored = restore(project, "r1", 1, 1, since).await.unwrap();
    assert!(
        restored
            .results
            .iter()
            .all(|outcome| matches!(outcome.result, FileResult::Applied { .. })),
        "{:?}",
        restored.results
    );
    // What the other holder finds in its next delta: the restore is ordinary changes.
    let follow = send(project, batch("follow", 2, Some(seen.sync_id), Vec::new())).await;
    assert_eq!(text(&follow, "a.md").as_deref(), Some("one\n"));
    assert_eq!(text(&follow, "b.md").as_deref(), Some("keep\n"));
    let gone = follow
        .delta
        .files
        .iter()
        .find(|file| file.path == "c.md")
        .unwrap();
    assert_eq!(gone.content, None, "a file the snapshot lacks is deleted");
    assert!(follow.delta.conflicts.is_empty());
    // The snapshot itself is untouched, and restoring again changes nothing.
    assert_eq!(project.saves(DRIVE).await.unwrap().len(), 1);
    let again = restore(project, "r2", 1, 1, follow.sync_id).await.unwrap();
    assert!(again.results.is_empty());
}

#[tokio::test]
async fn a_restore_over_a_file_someone_else_changed_keeps_both_versions() {
    let opened = with_drive().await;
    let project = &opened.project;
    let first = send(
        project,
        batch("b1", 1, None, vec![change("plan.md", None, Some("one\n"))]),
    )
    .await;
    save(project, "start").await.unwrap();
    let v1 = version(&first, "plan.md");
    let second = send(
        project,
        batch(
            "b2",
            1,
            Some(first.sync_id),
            vec![change("plan.md", Some(v1), Some("two\n"))],
        ),
    )
    .await;
    let v2 = version(&second, "plan.md");
    // The restoring session has seen version v2; another session then rewrites the line.
    let other = send(
        project,
        batch(
            "b3",
            2,
            Some(second.sync_id),
            vec![change("plan.md", Some(v2), Some("three\n"))],
        ),
    )
    .await;
    let v3 = version(&other, "plan.md");

    let restored = restore(project, "r1", 1, 1, second.sync_id).await.unwrap();
    let copy = match &restored.results[0].result {
        FileResult::Conflict { version, copy } => {
            assert_eq!(*version, v3, "the newer version keeps its name");
            copy.clone().expect("the snapshot's text is kept as a copy")
        }
        other => panic!("a restore over a newer version answered {other:?}"),
    };
    assert!(copy.starts_with("plan.conflict-"), "{copy}");
    assert_eq!(text(&restored, "plan.md").as_deref(), Some("three\n"));
    assert_eq!(text(&restored, &copy).as_deref(), Some("one\n"));
    assert_eq!(restored.delta.conflicts.len(), 1);
}

#[tokio::test]
async fn a_file_someone_added_after_the_restorer_last_looked_is_left_alone() {
    let opened = with_drive().await;
    let project = &opened.project;
    let first = send(
        project,
        batch("b1", 1, None, vec![change("a.md", None, Some("one\n"))]),
    )
    .await;
    save(project, "start").await.unwrap();
    let added = send(
        project,
        batch(
            "b2",
            2,
            Some(first.sync_id),
            vec![change("theirs.md", None, Some("not yours\n"))],
        ),
    )
    .await;
    let restored = restore(project, "r1", 1, 1, first.sync_id).await.unwrap();
    assert!(restored.results.is_empty(), "{:?}", restored.results);
    let now = send(project, batch("read", 3, None, Vec::new())).await;
    assert_eq!(text(&now, "theirs.md").as_deref(), Some("not yours\n"));
    assert!(added.sync_id > first.sync_id);
}

#[tokio::test]
async fn a_restore_of_a_save_that_does_not_exist_is_refused() {
    let opened = with_drive().await;
    let refused = restore(&opened.project, "r1", 1, 7, 0).await.unwrap_err();
    assert!(matches!(refused, Refusal::NotFound { .. }), "{refused:?}");
}

#[tokio::test]
async fn a_restore_brings_back_a_file_deleted_before_it_and_keeps_a_copy_of_one_deleted_after_what_the_session_saw()
 {
    let opened = with_drive().await;
    let project = &opened.project;
    let first = send(
        project,
        batch(
            "b1",
            1,
            None,
            vec![
                change("a.md", None, Some("one\n")),
                change("b.md", None, Some("two\n")),
            ],
        ),
    )
    .await;
    save(project, "start").await.unwrap();
    let a = version(&first, "a.md");
    let b = version(&first, "b.md");
    // a.md is deleted and the restoring session sees it; b.md is deleted by someone else
    // after what the session saw.
    let seen = send(
        project,
        batch(
            "b2",
            1,
            Some(first.sync_id),
            vec![change("a.md", Some(a), None)],
        ),
    )
    .await;
    send(
        project,
        batch(
            "b3",
            2,
            Some(seen.sync_id),
            vec![change("b.md", Some(b), None)],
        ),
    )
    .await;
    let restored = restore(project, "r1", 1, 1, seen.sync_id).await.unwrap();
    let by_path = |path: &str| {
        restored
            .results
            .iter()
            .find(|outcome| outcome.path == path)
            .map(|outcome| outcome.result.clone())
    };
    assert!(matches!(by_path("a.md"), Some(FileResult::Applied { .. })));
    assert_eq!(text(&restored, "a.md").as_deref(), Some("one\n"));
    assert!(matches!(
        by_path("b.md"),
        Some(FileResult::Conflict { copy: Some(_), .. })
    ));
}
