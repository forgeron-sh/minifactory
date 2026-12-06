//! Milestone 1 of MIS-0269: a drive's files have versions, the server merges the changes
//! that started from an older one and keeps both sides when it cannot (DEC-0117).

use minifactory_model::{DriveId, SessionId};
use minifactory_protocol::{Definition, FileChange, FileResult, FilesAnswer, FilesBatch, Refusal};
use minifactory_server::{Done, Project, Work};

use crate::common::*;
use crate::writer::{create, human, opened};

const DRIVE: DriveId = DriveId::new(1);

fn text(path: &str, base: Option<u64>, content: &str) -> FileChange {
    FileChange {
        path: path.to_owned(),
        base,
        content: Some(content.as_bytes().to_vec()),
    }
}

fn delete(path: &str, base: Option<u64>) -> FileChange {
    FileChange {
        path: path.to_owned(),
        base,
        content: None,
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

async fn send(project: &Project, batch: FilesBatch) -> Result<FilesAnswer, Refusal> {
    match project.write(human(), Work::Files(batch)).await? {
        Done::Files(done) => Ok(done.answer),
        other => panic!("a batch answered {other:?}"),
    }
}

async fn with_drive() -> crate::writer::Opened {
    let opened = opened();
    create(&opened.project, Definition::Drive(drive(1)))
        .await
        .unwrap();
    opened
}

fn version_of(answer: &FilesAnswer, index: usize) -> u64 {
    match &answer.results[index].result {
        FileResult::Applied { version }
        | FileResult::Merged { version }
        | FileResult::Unchanged { version } => *version,
        other => panic!("no version in {other:?}"),
    }
}

fn content_of(answer: &FilesAnswer, path: &str) -> Option<String> {
    answer
        .delta
        .files
        .iter()
        .find(|file| file.path == path)
        .and_then(|file| file.content.as_ref())
        .map(|bytes| String::from_utf8(bytes.clone()).unwrap())
}

#[tokio::test]
async fn a_change_on_an_unchanged_file_applies_under_the_next_version() {
    let opened = with_drive().await;
    let project = &opened.project;
    let first = send(
        project,
        batch("b1", 1, None, vec![text("plan.md", None, "one\n")]),
    )
    .await
    .unwrap();
    let v1 = version_of(&first, 0);
    assert_eq!(v1, first.sync_id);
    let second = send(
        project,
        batch(
            "b2",
            1,
            Some(v1),
            vec![text("plan.md", Some(v1), "one\ntwo\n")],
        ),
    )
    .await
    .unwrap();
    let v2 = version_of(&second, 0);
    assert!(v2 > v1);
    assert!(matches!(
        second.results[0].result,
        FileResult::Applied { .. }
    ));
    assert_eq!(
        content_of(&second, "plan.md").as_deref(),
        Some("one\ntwo\n")
    );
}

#[tokio::test]
async fn two_text_changes_that_do_not_overlap_merge_into_one_version() {
    let opened = with_drive().await;
    let project = &opened.project;
    let base = "a\nb\nc\nd\n";
    let first = send(
        project,
        batch("b1", 1, None, vec![text("plan.md", None, base)]),
    )
    .await
    .unwrap();
    let v1 = version_of(&first, 0);
    send(
        project,
        batch(
            "b2",
            1,
            Some(v1),
            vec![text("plan.md", Some(v1), "A\nb\nc\nd\n")],
        ),
    )
    .await
    .unwrap();
    let merged = send(
        project,
        batch(
            "b3",
            2,
            Some(v1),
            vec![text("plan.md", Some(v1), "a\nb\nc\nD\n")],
        ),
    )
    .await
    .unwrap();
    assert!(matches!(
        merged.results[0].result,
        FileResult::Merged { .. }
    ));
    assert_eq!(
        content_of(&merged, "plan.md").as_deref(),
        Some("A\nb\nc\nD\n")
    );
    assert!(merged.delta.conflicts.is_empty());
}

#[tokio::test]
async fn two_overlapping_changes_keep_the_servers_file_and_write_a_copy() {
    let opened = with_drive().await;
    let project = &opened.project;
    let first = send(
        project,
        batch(
            "b1",
            1,
            None,
            vec![text("notes/plan.md", None, "a\nb\nc\n")],
        ),
    )
    .await
    .unwrap();
    let v1 = version_of(&first, 0);
    send(
        project,
        batch(
            "b2",
            1,
            Some(v1),
            vec![text("notes/plan.md", Some(v1), "a\nX\nc\n")],
        ),
    )
    .await
    .unwrap();
    let conflict = send(
        project,
        batch(
            "b3",
            2,
            Some(v1),
            vec![text("notes/plan.md", Some(v1), "a\nY\nc\n")],
        ),
    )
    .await
    .unwrap();
    let FileResult::Conflict { copy, .. } = &conflict.results[0].result else {
        panic!("{:?}", conflict.results);
    };
    assert_eq!(copy.as_deref(), Some("notes/plan.conflict-SES-0002.md"));
    assert_eq!(
        content_of(&conflict, "notes/plan.conflict-SES-0002.md").as_deref(),
        Some("a\nY\nc\n")
    );
    // The server's file stays as the first session left it.
    assert_eq!(
        content_of(&conflict, "notes/plan.md").as_deref(),
        Some("a\nX\nc\n")
    );
    let again = send(project, batch("b4", 2, None, vec![])).await.unwrap();
    assert_eq!(
        content_of(&again, "notes/plan.md").as_deref(),
        Some("a\nX\nc\n")
    );
    assert_eq!(conflict.delta.conflicts.len(), 1);
    assert_eq!(conflict.delta.conflicts[0].path, "notes/plan.md");
}

#[tokio::test]
async fn a_binary_file_changed_twice_keeps_both() {
    let opened = with_drive().await;
    let project = &opened.project;
    let png = |tail: &[u8]| {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend_from_slice(tail);
        bytes
    };
    let change = |base, tail: &[u8]| FileChange {
        path: "logo.png".to_owned(),
        base,
        content: Some(png(tail)),
    };
    let first = send(project, batch("b1", 1, None, vec![change(None, b"zero")]))
        .await
        .unwrap();
    let v1 = version_of(&first, 0);
    send(
        project,
        batch("b2", 1, Some(v1), vec![change(Some(v1), b"one")]),
    )
    .await
    .unwrap();
    let conflict = send(
        project,
        batch("b3", 2, Some(v1), vec![change(Some(v1), b"two")]),
    )
    .await
    .unwrap();
    let FileResult::Conflict { copy, .. } = &conflict.results[0].result else {
        panic!("{:?}", conflict.results);
    };
    assert_eq!(copy.as_deref(), Some("logo.conflict-SES-0002.png"));
    let copied = conflict
        .delta
        .files
        .iter()
        .find(|file| file.path == "logo.conflict-SES-0002.png")
        .unwrap();
    assert_eq!(copied.content, Some(png(b"two")));
}

#[tokio::test]
async fn a_file_deleted_by_one_side_and_changed_by_the_other_keeps_both() {
    let opened = with_drive().await;
    let project = &opened.project;
    let first = send(
        project,
        batch(
            "b1",
            1,
            None,
            vec![text("a.md", None, "a\n"), text("b.md", None, "b\n")],
        ),
    )
    .await
    .unwrap();
    let (a1, b1) = (version_of(&first, 0), version_of(&first, 1));
    // The server deletes a.md and changes b.md; the other session does the opposite.
    send(
        project,
        batch(
            "b2",
            1,
            Some(a1),
            vec![delete("a.md", Some(a1)), text("b.md", Some(b1), "b2\n")],
        ),
    )
    .await
    .unwrap();
    let answer = send(
        project,
        batch(
            "b3",
            2,
            Some(a1),
            vec![
                text("a.md", Some(a1), "a edited\n"),
                delete("b.md", Some(b1)),
            ],
        ),
    )
    .await
    .unwrap();
    let FileResult::Conflict { copy, .. } = &answer.results[0].result else {
        panic!("{:?}", answer.results);
    };
    assert_eq!(copy.as_deref(), Some("a.conflict-SES-0002.md"));
    assert_eq!(
        content_of(&answer, "a.conflict-SES-0002.md").as_deref(),
        Some("a edited\n")
    );
    // The file the other side deleted is still there, with the server's change.
    let FileResult::Conflict { copy, .. } = &answer.results[1].result else {
        panic!("{:?}", answer.results);
    };
    assert_eq!(copy, &None);
    let latest = send(project, batch("b4", 2, None, vec![])).await.unwrap();
    assert_eq!(content_of(&latest, "b.md").as_deref(), Some("b2\n"));
    assert_eq!(content_of(&latest, "a.md"), None);
}

#[tokio::test]
async fn a_file_over_the_cap_and_a_file_with_a_secret_are_refused_and_the_rest_applies() {
    let opened = with_drive().await;
    let project = &opened.project;
    let answer = send(
        project,
        batch(
            "b1",
            1,
            None,
            vec![
                text("good.md", None, "fine\n"),
                FileChange {
                    path: "big.md".to_owned(),
                    base: None,
                    content: Some(vec![b'a'; 10 * 1024 * 1024 + 1]),
                },
                text(".env", None, "KEY=1\n"),
                text("../escape.md", None, "no\n"),
                text("also-good.md", None, "fine\n"),
            ],
        ),
    )
    .await
    .unwrap();
    let reasons: Vec<Option<&str>> = answer
        .results
        .iter()
        .map(|outcome| match &outcome.result {
            FileResult::Refused { reason } => Some(reason.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(reasons[0], None);
    assert!(reasons[1].unwrap().contains("over the cap of 10485760"));
    assert!(reasons[2].unwrap().contains("named like a secret"));
    assert!(reasons[3].unwrap().contains("'..'"));
    assert_eq!(reasons[4], None);
    assert!(content_of(&answer, "good.md").is_some());
    assert!(content_of(&answer, "also-good.md").is_some());
    assert!(content_of(&answer, "big.md").is_none());
}

#[tokio::test]
async fn a_conflict_copy_edited_and_sent_again_is_not_a_copy_of_a_copy() {
    let opened = with_drive().await;
    let project = &opened.project;
    let first = send(
        project,
        batch("b1", 1, None, vec![text("plan.md", None, "a\nb\nc\n")]),
    )
    .await
    .unwrap();
    let v1 = version_of(&first, 0);
    send(
        project,
        batch(
            "b2",
            1,
            Some(v1),
            vec![text("plan.md", Some(v1), "a\nX\nc\n")],
        ),
    )
    .await
    .unwrap();
    let conflict = send(
        project,
        batch(
            "b3",
            2,
            Some(v1),
            vec![text("plan.md", Some(v1), "a\nY\nc\n")],
        ),
    )
    .await
    .unwrap();
    let copy_version = conflict
        .delta
        .files
        .iter()
        .find(|file| file.path == "plan.conflict-SES-0002.md")
        .unwrap()
        .version;
    // Session 3 edits the copy from the version it saw, while session 2 edited it too.
    send(
        project,
        batch(
            "b4",
            2,
            Some(conflict.sync_id),
            vec![text(
                "plan.conflict-SES-0002.md",
                Some(copy_version),
                "a\nY\nZ\n",
            )],
        ),
    )
    .await
    .unwrap();
    let again = send(
        project,
        batch(
            "b5",
            3,
            Some(conflict.sync_id),
            vec![text(
                "plan.conflict-SES-0002.md",
                Some(copy_version),
                "a\nQ\nc\n",
            )],
        ),
    )
    .await
    .unwrap();
    let FileResult::Conflict { copy, .. } = &again.results[0].result else {
        panic!("{:?}", again.results);
    };
    let copy = copy.as_deref().unwrap();
    assert_eq!(copy, "plan.conflict-SES-0003.md");
    assert_eq!(copy.matches(".conflict-").count(), 1);
}

#[tokio::test]
async fn a_batch_sent_again_writes_once_and_gets_its_first_answer() {
    let opened = with_drive().await;
    let project = &opened.project;
    let first = send(
        project,
        batch("b1", 1, None, vec![text("a.md", None, "a\n")]),
    )
    .await
    .unwrap();
    let before = project.sync_id().await.unwrap();
    let again = send(
        project,
        batch("b1", 1, None, vec![text("a.md", None, "a\n")]),
    )
    .await
    .unwrap();
    assert_eq!(again, first);
    assert_eq!(project.sync_id().await.unwrap(), before);
}

#[tokio::test]
async fn two_sessions_that_hold_a_file_both_find_its_conflict_in_their_next_delta() {
    let opened = with_drive().await;
    let project = &opened.project;
    let first = send(
        project,
        batch("b1", 1, None, vec![text("plan.md", None, "a\nb\nc\n")]),
    )
    .await
    .unwrap();
    let v1 = version_of(&first, 0);
    // Both sessions hold the drive, as of the first version.
    send(project, batch("h1", 2, None, vec![])).await.unwrap();
    send(project, batch("h2", 3, None, vec![])).await.unwrap();
    send(
        project,
        batch(
            "b2",
            2,
            Some(v1),
            vec![text("plan.md", Some(v1), "a\nX\nc\n")],
        ),
    )
    .await
    .unwrap();
    let conflict = send(
        project,
        batch(
            "b3",
            3,
            Some(v1),
            vec![text("plan.md", Some(v1), "a\nY\nc\n")],
        ),
    )
    .await
    .unwrap();
    // Session 3 learns of it in the answer, session 2 in its next delta, and a session that
    // asks from before the conflict finds it too.
    assert_eq!(conflict.delta.conflicts.len(), 1);
    let next = send(project, batch("n2", 2, Some(first.sync_id), vec![]))
        .await
        .unwrap();
    assert_eq!(next.delta.conflicts, conflict.delta.conflicts);
    assert_eq!(next.delta.conflicts[0].session, SessionId::new(3));
}

#[tokio::test]
async fn the_server_keeps_enough_versions_to_find_a_common_ancestor_and_no_more() {
    let opened = with_drive().await;
    let project = &opened.project;
    let mut lines = String::from("start\n");
    let first = send(
        project,
        batch("b0", 1, None, vec![text("log.md", None, &lines)]),
    )
    .await
    .unwrap();
    let v0 = version_of(&first, 0);
    let mut last = v0;
    for n in 1..=20 {
        lines.push_str(&format!("line {n}\n"));
        let answer = send(
            project,
            batch(
                &format!("b{n}"),
                1,
                None,
                vec![text("log.md", Some(last), &lines)],
            ),
        )
        .await
        .unwrap();
        last = version_of(&answer, 0);
    }
    // A change from a version still kept merges; one from the first version, long gone,
    // is kept as a copy instead of merged.
    let recent = send(
        project,
        batch(
            "r",
            2,
            None,
            vec![text("log.md", Some(last), &format!("{lines}tail\n"))],
        ),
    )
    .await
    .unwrap();
    assert!(matches!(
        recent.results[0].result,
        FileResult::Applied { .. }
    ));
    let old = send(
        project,
        batch(
            "o",
            3,
            None,
            vec![text("log.md", Some(v0), "start\nother\n")],
        ),
    )
    .await
    .unwrap();
    assert!(matches!(old.results[0].result, FileResult::Conflict { .. }));
}

#[tokio::test]
async fn a_batch_id_used_by_another_session_is_refused_and_leaks_nothing() {
    let opened = with_drive().await;
    let project = &opened.project;
    send(
        project,
        batch("b1", 1, None, vec![text("a.md", None, "secret\n")]),
    )
    .await
    .unwrap();
    let refused = send(project, batch("b1", 2, None, vec![]))
        .await
        .unwrap_err();
    assert!(refused.to_string().contains("used already"), "{refused}");
}
