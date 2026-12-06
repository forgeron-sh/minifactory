//! MIS-0274: the client loads a drive in pages, each large file in chunks, and holds every
//! file; a chunk that never arrives fails the load and names the file.

use std::sync::Arc;

use minifactory_cli::client::{ClientError, LoadError, Remote, load_drive};
use minifactory_model::{Drive, DriveId, HumanForm, Layout, Role, Scope, SessionId};
use minifactory_protocol::{
    ChunkRequest, Command, Create, Definition, FileChange, FileChunk, FilesBatch, FilesPage,
    FilesRequest, Numbering, PAGE_BYTES, TokenKind,
};
use minifactory_server::{Caller, Done, Project, Work};
use tokio::runtime::Runtime;

const HUMAN: Role = Role::Human(HumanForm::Terminal);
const DRIVE: DriveId = DriveId::new(1);
const SESSION: SessionId = SessionId::new(1);

struct Served {
    _dir: tempfile::TempDir,
    runtime: Runtime,
    project: Arc<Project>,
    pages: usize,
    /// A chunk index the "network" loses.
    lose: Option<u32>,
}

fn caller() -> Caller {
    Caller::new("tok-human", TokenKind::Human)
}

fn text(size: usize, seed: usize) -> Vec<u8> {
    (0..size)
        .map(|n| b'a' + u8::try_from((n / 7 + seed) % 26).unwrap_or(0))
        .collect()
}

fn served(files: &[(String, Vec<u8>)]) -> Served {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo");
    Project::create(&path).unwrap();
    let project = Arc::new(Project::open("demo", &path).unwrap());
    let runtime = Runtime::new().unwrap();
    runtime.block_on(async {
        let create = Work::Command(Command::Create(Create {
            actor: HUMAN,
            numbering: Numbering::Next,
            definition: Definition::Drive(Drive::new(
                DRIVE,
                "references",
                Scope::Project,
                Layout::Free,
            )),
        }));
        project.write(caller(), create).await.unwrap();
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
            match project.write(caller(), Work::Files(batch)).await.unwrap() {
                Done::Files(_) => {}
                other => panic!("filling the drive: {other:?}"),
            }
        }
    });
    Served {
        _dir: dir,
        runtime,
        project,
        pages: 0,
        lose: None,
    }
}

impl Remote for Served {
    fn page(&mut self, request: FilesRequest) -> Result<FilesPage, ClientError> {
        self.pages += 1;
        self.runtime
            .block_on(self.project.files_page(&caller(), request))
            .map_err(ClientError::Refused)
    }

    fn chunk(&mut self, request: ChunkRequest) -> Result<FileChunk, ClientError> {
        if self.lose == Some(request.index) {
            return Err(ClientError::Unreachable {
                url: "test".to_owned(),
                cause: "the chunk was lost".to_owned(),
            });
        }
        self.runtime
            .block_on(self.project.file_chunk(&caller(), request))
            .map_err(ClientError::Refused)
    }
}

fn mixed() -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = (0..300)
        .map(|n| (format!("notes/n{n:04}.md"), text(10 * 1024, n % 20)))
        .collect();
    files.push(("big.md".to_owned(), text(5 * 1024 * 1024, 3)));
    files
}

#[test]
fn the_client_loads_three_mebibytes_in_many_files_and_one_of_five_in_chunks() {
    let files = mixed();
    let mut remote = served(&files);
    let load = load_drive(&mut remote, DRIVE, SESSION, HUMAN, None).unwrap();
    assert!(load.pages > 5, "{} pages", load.pages);
    assert_eq!(remote.pages, load.pages);
    assert_eq!(load.files.len(), files.len());
    for (path, content) in &files {
        assert_eq!(
            load.files[path].content.as_ref(),
            Some(content),
            "{path} differs"
        );
    }
    assert!(load.files["big.md"].content.as_ref().unwrap().len() > PAGE_BYTES);
}

#[test]
fn a_chunk_that_never_arrives_fails_the_load_and_names_the_file() {
    let mut remote = served(&mixed());
    remote.lose = Some(4);
    let error = load_drive(&mut remote, DRIVE, SESSION, HUMAN, None).unwrap_err();
    assert!(
        matches!(&error, LoadError::Chunk { path, index: 4, .. } if path == "big.md"),
        "{error}"
    );
    assert!(error.to_string().contains("big.md"), "{error}");
}
