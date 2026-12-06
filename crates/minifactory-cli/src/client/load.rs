//! The first load of a drive (DEC-0117): pages until the server says there are no more, and
//! each large file in chunks, reassembled and checked by hash. The transport is the caller's,
//! so the sync thread and the tests drive the same loader.

use std::collections::BTreeMap;

use minifactory_model::{DriveId, Role, SessionId};
use minifactory_protocol::{
    ChunkRequest, FileChunk, FileConflict, FilesPage, FilesRequest, Transfer, TransferError,
};
use thiserror::Error;

use super::ClientError;

/// Where pages and chunks come from.
pub trait Remote {
    fn page(&mut self, request: FilesRequest) -> Result<FilesPage, ClientError>;
    fn chunk(&mut self, request: ChunkRequest) -> Result<FileChunk, ClientError>;
}

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("loading {drive}: {cause}")]
    Page { drive: DriveId, cause: ClientError },
    #[error("loading {path}, chunk {index}: {cause}")]
    Chunk {
        path: String,
        index: u32,
        cause: ClientError,
    },
    #[error(transparent)]
    Transfer(#[from] TransferError),
    /// A page whose `next` did not move past the one asked for would loop forever.
    #[error("loading {drive}: the server sent the page after {after:?} again")]
    Stuck { drive: DriveId, after: String },
}

/// A file as loaded: `None` content is a deletion, which only a load `since` a `syncId`
/// reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    pub version: u64,
    pub content: Option<Vec<u8>>,
}

/// What a load found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Load {
    /// The `syncId` of the first page: ask for what changed after it to catch up.
    pub sync_id: u64,
    pub files: BTreeMap<String, Loaded>,
    pub conflicts: Vec<FileConflict>,
    /// How many pages it took.
    pub pages: usize,
}

/// Loads the files of `drive` that changed after `since` (every live file when none).
pub fn load_drive(
    remote: &mut impl Remote,
    drive: DriveId,
    session: SessionId,
    actor: Role,
    since: Option<u64>,
) -> Result<Load, LoadError> {
    let mut load = Load::default();
    let mut after: Option<String> = None;
    loop {
        let request = FilesRequest {
            drive,
            session,
            actor,
            since,
            after: after.clone(),
        };
        let page = remote
            .page(request)
            .map_err(|cause| LoadError::Page { drive, cause })?;
        if load.pages == 0 {
            load.sync_id = page.sync_id;
        }
        load.pages += 1;
        for file in page.files {
            load.files.insert(
                file.path,
                Loaded {
                    version: file.version,
                    content: file.content,
                },
            );
        }
        for large in page.large {
            let (path, version) = (large.path.clone(), large.version);
            let mut transfer = Transfer::new(large);
            for index in transfer.missing() {
                let chunk = remote
                    .chunk(ChunkRequest {
                        drive,
                        session,
                        actor,
                        path: path.clone(),
                        version,
                        index,
                    })
                    .map_err(|cause| LoadError::Chunk {
                        path: path.clone(),
                        index,
                        cause,
                    })?;
                transfer.accept(chunk)?;
            }
            let content = transfer.finish()?;
            load.files.insert(
                path,
                Loaded {
                    version,
                    content: Some(content),
                },
            );
        }
        load.conflicts.extend(page.conflicts);
        match page.next {
            None => return Ok(load),
            Some(next) if after.as_ref().is_some_and(|before| *before >= next) => {
                return Err(LoadError::Stuck { drive, after: next });
            }
            Some(next) => after = Some(next),
        }
    }
}
