//! Milestone 1: a backup taken while clients write restores to a consistent state.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use minifactory_protocol::{Command, Create, Definition, Kind, Numbering, TokenKind};
use minifactory_server::backup::{MANIFEST, Manifest, backup};
use minifactory_server::{Caller, Server, Work};

use crate::common::*;

const CLIENTS: usize = 16;

fn read_manifest(dir: &Path) -> Manifest {
    serde_json::from_str(&std::fs::read_to_string(dir.join(MANIFEST)).unwrap()).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_backup_taken_while_16_clients_write_restores_at_the_sync_id_of_its_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    Server::init(&data).unwrap();
    let server = Arc::new(Server::open(&data).unwrap());
    server.create_project("demo", None).unwrap();
    server.create_project("other", None).unwrap();
    let project = server.project("demo").unwrap();
    // A log is a file beside the database; the copy must carry it.
    let logs = data.join("projects/demo/blobs/logs");
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(logs.join("SES-0001.log"), "hello").unwrap();

    let stop = Arc::new(AtomicBool::new(false));
    let mut clients = Vec::new();
    for _ in 0..CLIENTS {
        let project = Arc::clone(&project);
        let stop = Arc::clone(&stop);
        clients.push(tokio::spawn(async move {
            let mut written = 0_u64;
            while !stop.load(Ordering::Relaxed) {
                let work = Work::Command(Command::Create(Create {
                    actor: HUMAN,
                    numbering: Numbering::Next,
                    definition: Definition::Decision(decision(1)),
                }));
                project
                    .write(Caller::new("tok-human", TokenKind::Human), work)
                    .await
                    .unwrap();
                written += 1;
            }
            written
        }));
    }
    // Let the clients get going, then take two backups while they write.
    while project.sync_id().await.unwrap() < 100 {
        tokio::task::yield_now().await;
    }
    let mut copies = Vec::new();
    for n in 0..2 {
        let from = data.clone();
        let to = dir.path().join(format!("backup-{n}"));
        let target = to.clone();
        let manifest = tokio::task::spawn_blocking(move || backup(&from, &target))
            .await
            .unwrap()
            .unwrap();
        copies.push((to, manifest));
    }
    stop.store(true, Ordering::Relaxed);
    let mut total = 0;
    for client in clients {
        total += client.await.unwrap();
    }
    let finished = project.sync_id().await.unwrap();
    assert_eq!(finished, total);

    for (to, manifest) in copies {
        assert_eq!(read_manifest(&to), manifest);
        let at = manifest.projects["demo"];
        assert!((100..=finished).contains(&at), "{at} of {finished}");
        assert_eq!(manifest.projects["other"], 0);
        assert_eq!(
            std::fs::read_to_string(to.join("projects/demo/blobs/logs/SES-0001.log")).unwrap(),
            "hello"
        );
        // Restoring is serving the copy: it answers at the manifest's syncId, with every
        // creation up to it and none after, numbered one to n.
        let restored = Server::open(&to).unwrap();
        let copy = restored.project("demo").unwrap();
        assert_eq!(copy.sync_id().await.unwrap(), at);
        let decisions = copy.entities(Kind::Decision).await.unwrap();
        assert_eq!(decisions.len() as u64, at);
        for (index, versioned) in decisions.iter().enumerate() {
            assert_eq!(
                versioned.entity.id().to_string(),
                format!("DEC-{:04}", index + 1)
            );
        }
    }
}

#[test]
fn a_backup_into_a_directory_that_is_not_empty_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    Server::init(&data).unwrap();
    let to = dir.path().join("to");
    std::fs::create_dir(&to).unwrap();
    std::fs::write(to.join("mine.txt"), "kept").unwrap();
    let err = backup(&data, &to).unwrap_err().to_string();
    assert!(err.contains("is not empty"), "{err}");
    assert_eq!(std::fs::read_dir(&to).unwrap().count(), 1);
}
