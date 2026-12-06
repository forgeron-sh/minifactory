//! MIS-0274: a drive loads in pages and a file larger than a page crosses in chunks.

use minifactory_model::{DriveEvent, DriveId, EntityId, Role, SessionId};
use minifactory_protocol::{
    ChunkRequest, Event, FileChange, FilesBatch, FilesPage, FilesRequest, PAGE_BYTES, Refusal,
    Transfer, chunks_of, hash_of,
};
use minifactory_server::{Done, Project, Work};

use crate::common::*;
use crate::writer::{append, create, human, opened};

const DRIVE: DriveId = DriveId::new(1);
const SESSION: SessionId = SessionId::new(1);

async fn drive_with(files: Vec<(String, Vec<u8>)>) -> crate::writer::Opened {
    let opened = opened();
    create(
        &opened.project,
        minifactory_protocol::Definition::Drive(drive(1)),
    )
    .await
    .unwrap();
    // The drive's caps are those of DEC-0018: 10 MiB, which the files below fit.
    for (index, group) in files.chunks(200).enumerate() {
        let batch = FilesBatch {
            batch: format!("fill-{index}"),
            drive: DRIVE,
            session: SESSION,
            actor: HUMAN,
            since: None,
            changes: group
                .iter()
                .map(|(path, content)| FileChange {
                    path: path.clone(),
                    base: None,
                    content: Some(content.clone()),
                })
                .collect(),
        };
        match opened.project.write(human(), Work::Files(batch)).await {
            Ok(Done::Files(done)) => assert!(
                done.answer.results.iter().all(|outcome| !matches!(
                    outcome.result,
                    minifactory_protocol::FileResult::Refused { .. }
                )),
                "{:?}",
                done.answer.results
            ),
            other => panic!("filling the drive: {other:?}"),
        }
    }
    opened
}

fn request(after: Option<String>) -> FilesRequest {
    FilesRequest {
        drive: DRIVE,
        session: SESSION,
        actor: HUMAN,
        since: None,
        after,
    }
}

fn text(size: usize, seed: u8) -> Vec<u8> {
    (0..size)
        .map(|n| b'a' + u8::try_from((n / 7 + usize::from(seed)) % 26).unwrap())
        .collect()
}

async fn pages(project: &Project) -> Vec<FilesPage> {
    let mut found = Vec::new();
    let mut after = None;
    loop {
        let page = project.files_page(&human(), request(after)).await.unwrap();
        after = page.next.clone();
        found.push(page);
        if after.is_none() {
            return found;
        }
    }
}

#[tokio::test]
async fn a_drive_of_three_mebibytes_in_many_files_loads_in_pages_none_over_the_cap() {
    let files: Vec<(String, Vec<u8>)> = (0..300)
        .map(|n| {
            (
                format!("notes/n{n:04}.md"),
                text(10 * 1024, u8::try_from(n % 20).unwrap()),
            )
        })
        .collect();
    let opened = drive_with(files.clone()).await;
    let found = pages(&opened.project).await;
    assert!(found.len() > 5, "{} pages", found.len());
    let mut loaded = Vec::new();
    for page in &found {
        // The message is JSON with base64 content: well under the socket's 1 MiB.
        let wire = serde_json::to_vec(&minifactory_protocol::ServerMessage::FilesPage(
            page.clone(),
        ))
        .unwrap();
        assert!(wire.len() < 700 * 1024, "a page of {} bytes", wire.len());
        let held: usize = page
            .files
            .iter()
            .map(|file| file.content.as_ref().map_or(0, Vec::len))
            .sum();
        assert!(held <= PAGE_BYTES, "a page holding {held} bytes");
        loaded.extend(
            page.files
                .iter()
                .map(|file| (file.path.clone(), file.content.clone().unwrap())),
        );
    }
    loaded.sort();
    let mut expected = files;
    expected.sort();
    assert_eq!(loaded, expected);
}

#[tokio::test]
async fn a_file_of_five_mebibytes_crosses_in_chunks_with_the_same_hash() {
    let big = text(5 * 1024 * 1024, 3);
    let opened = drive_with(vec![
        ("big.md".to_owned(), big.clone()),
        ("small.md".to_owned(), b"hi\n".to_vec()),
    ])
    .await;
    let project = &opened.project;
    let found = pages(project).await;
    let large: Vec<_> = found.iter().flat_map(|page| page.large.clone()).collect();
    assert_eq!(large.len(), 1);
    assert_eq!(large[0].path, "big.md");
    assert_eq!(large[0].hash, hash_of(&big));
    assert_eq!(large[0].chunks, chunks_of(big.len() as u64));
    let mut transfer = Transfer::new(large[0].clone());
    for index in 0..large[0].chunks {
        let chunk = project
            .file_chunk(
                &human(),
                ChunkRequest {
                    drive: DRIVE,
                    session: SESSION,
                    actor: HUMAN,
                    path: "big.md".to_owned(),
                    version: large[0].version,
                    index,
                },
            )
            .await
            .unwrap();
        assert!(chunk.content.len() <= PAGE_BYTES);
        let wire = serde_json::to_vec(&minifactory_protocol::ServerMessage::FileChunk(
            chunk.clone(),
        ))
        .unwrap();
        assert!(wire.len() < 700 * 1024);
        transfer.accept(chunk.clone()).unwrap();
        // A repeated chunk is ignored.
        transfer.accept(chunk).unwrap();
    }
    assert_eq!(transfer.finish().unwrap(), big);
}

#[tokio::test]
async fn a_chunk_past_the_end_or_of_a_version_that_is_gone_is_refused() {
    let opened = drive_with(vec![("big.md".to_owned(), text(PAGE_BYTES * 2, 1))]).await;
    let ask = |index, version| ChunkRequest {
        drive: DRIVE,
        session: SESSION,
        actor: HUMAN,
        path: "big.md".to_owned(),
        version,
        index,
    };
    let version = pages(&opened.project).await[0].large[0].version;
    let past = opened.project.file_chunk(&human(), ask(2, version)).await;
    assert!(matches!(past, Err(Refusal::BadRequest { .. })), "{past:?}");
    let gone = opened.project.file_chunk(&human(), ask(0, 99)).await;
    assert!(matches!(gone, Err(Refusal::NotFound { .. })), "{gone:?}");
}

#[tokio::test]
async fn a_drive_over_its_caps_is_refused_before_any_page() {
    let opened = drive_with(vec![("a.md".to_owned(), text(4096, 1))]).await;
    append(
        &opened.project,
        EntityId::Drive(DRIVE),
        1,
        Event::Drive(DriveEvent::CapsChanged {
            bytes: 1024,
            files: 4,
        }),
    )
    .await
    .unwrap();
    let refused = opened.project.files_page(&human(), request(None)).await;
    match refused {
        Err(Refusal::Model { message }) => {
            assert!(message.contains("over its caps"), "{message}");
        }
        other => panic!("expected a refusal with the reason, got {other:?}"),
    }
}

#[tokio::test]
async fn only_what_changed_after_since_is_paged_and_a_non_reader_is_refused() {
    let opened = drive_with(vec![("a.md".to_owned(), b"one\n".to_vec())]).await;
    let first = opened
        .project
        .files_page(&human(), request(None))
        .await
        .unwrap();
    let batch = FilesBatch {
        batch: "later".to_owned(),
        drive: DRIVE,
        session: SESSION,
        actor: HUMAN,
        since: None,
        changes: vec![FileChange {
            path: "b.md".to_owned(),
            base: None,
            content: Some(b"two\n".to_vec()),
        }],
    };
    opened
        .project
        .write(human(), Work::Files(batch))
        .await
        .unwrap();
    let mut since = request(None);
    since.since = Some(first.sync_id);
    let page = opened.project.files_page(&human(), since).await.unwrap();
    let paths: Vec<_> = page.files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(paths, ["b.md"]);
    let mut stranger = request(None);
    stranger.actor = Role::Policy;
    assert!(opened.project.files_page(&human(), stranger).await.is_err());
}

#[tokio::test]
async fn a_page_of_files_with_long_paths_stays_under_the_message_cap() {
    let files: Vec<(String, Vec<u8>)> = (0..400)
        .map(|n| (format!("{}/f{n:04}.md", "d".repeat(180)), b"x\n".to_vec()))
        .collect();
    let opened = drive_with(files).await;
    let found = pages(&opened.project).await;
    assert!(found.len() > 1);
    for page in found {
        let wire =
            serde_json::to_vec(&minifactory_protocol::ServerMessage::FilesPage(page)).unwrap();
        assert!(wire.len() < 700 * 1024, "a page of {} bytes", wire.len());
    }
}
