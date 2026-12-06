//! A drive's files in pages and chunks (DEC-0117): the reads behind `files_page` and
//! `file_chunk`, so a drive larger than one socket message loads and a file larger than a
//! page crosses. Reads only: they take no `syncId` and make no one a holder.

use minifactory_model::{DriveId, EntityId};
use minifactory_protocol::{
    ChunkRequest, ENTRY_COST, Entity, FileChunk, FileConflict, FileState, FilesPage, FilesRequest,
    LargeFile, PAGE_BYTES, Refusal, chunk_of, chunks_of, hash_of,
};
use rusqlite::params;
use std::sync::Arc;

use super::{Project, sql};
use crate::writer::{Caller, gate};

/// A live file as the table lists it.
struct Listed {
    path: String,
    version: u64,
    size: u64,
    deleted: bool,
}

impl Project {
    /// Checks that the caller may read the drive and returns it.
    async fn readable(
        &self,
        caller: &Caller,
        drive: DriveId,
        actor: minifactory_model::Role,
    ) -> Result<minifactory_model::Drive, Refusal> {
        gate(caller, actor)?;
        let id = EntityId::Drive(drive);
        let Some(Entity::Drive(found)) = self.entity(id).await?.map(|versioned| versioned.entity)
        else {
            return Err(Refusal::not_found(format!("{id} does not exist")));
        };
        if found.cleaned.is_some() {
            return Err(Refusal::model(format!(
                "{id} is cleaned: it holds no files"
            )));
        }
        if !found.may_restore(actor) {
            return Err(Refusal::forbidden(format!(
                "{actor} may not read {id}: only its readers and the human do"
            )));
        }
        Ok(found)
    }

    /// The page of the drive's files after `request.after`. A drive over its caps is
    /// refused before any page, with the reason.
    pub async fn files_page(
        &self,
        caller: &Caller,
        request: FilesRequest,
    ) -> Result<FilesPage, Refusal> {
        let drive = self.readable(caller, request.drive, request.actor).await?;
        let caps = drive.caps();
        let blobs = Arc::clone(&self.blobs);
        self.read(move |connection| {
            let id = request.drive.to_string();
            let sync_id: u64 = connection
                .query_row("SELECT last FROM sync WHERE one = 1", [], |row| row.get(0))
                .map_err(sql)?;
            let (files, bytes): (u64, u64) = connection
                .query_row(
                    "SELECT COUNT(*), COALESCE(SUM(size), 0) FROM drive_file_versions v
                     WHERE drive = ?1 AND deleted = 0
                       AND version = (SELECT MAX(version) FROM drive_file_versions
                                      WHERE drive = v.drive AND path = v.path)",
                    [&id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .map_err(sql)?;
            if bytes > caps.bytes || files > caps.files {
                return Err(Refusal::model(format!(
                    "{} holds {files} files and {bytes} bytes, over its caps of {} files and {} bytes (DEC-0018): nothing is sent until the human raises the caps or cleans the drive",
                    request.drive, caps.files, caps.bytes
                )));
            }
            let floor = request.since.unwrap_or(0);
            let after = request.after.clone().unwrap_or_default();
            let mut statement = connection
                .prepare_cached(
                    "SELECT path, version, size, deleted FROM drive_file_versions v
                     WHERE drive = ?1 AND version > ?2 AND path > ?3
                       AND version = (SELECT MAX(version) FROM drive_file_versions
                                      WHERE drive = v.drive AND path = v.path)
                     ORDER BY path",
                )
                .map_err(sql)?;
            let listed = statement
                .query_map(params![id, floor, after], |row| {
                    Ok(Listed {
                        path: row.get(0)?,
                        version: row.get(1)?,
                        size: row.get(2)?,
                        deleted: row.get::<_, i64>(3)? != 0,
                    })
                })
                .map_err(sql)?;
            let mut page = FilesPage {
                drive: request.drive,
                sync_id,
                files: Vec::new(),
                large: Vec::new(),
                conflicts: Vec::new(),
                next: None,
            };
            let mut spent = 0usize;
            let mut last = None;
            for row in listed {
                let row = row.map_err(sql)?;
                if row.deleted && request.since.is_none() {
                    continue;
                }
                let size = usize::try_from(row.size).unwrap_or(usize::MAX);
                let large = size > PAGE_BYTES;
                // A path is JSON-escaped, up to six bytes a byte, and nothing bounds its length.
                let cost = ENTRY_COST
                    .saturating_add(row.path.len().saturating_mul(6))
                    .saturating_add(if large { 0 } else { size });
                // A page always holds one entry, so a drive makes progress.
                if spent > 0 && spent.saturating_add(cost) > PAGE_BYTES {
                    page.next = last;
                    break;
                }
                spent = spent.saturating_add(cost);
                last = Some(row.path.clone());
                let read = || {
                    blobs
                        .read_file(request.drive, row.version, &row.path)
                        .map_err(|err| Refusal::internal(err.to_string()))?
                        .ok_or_else(|| {
                            Refusal::internal(format!(
                                "{}: {} has no content at version {}",
                                request.drive, row.path, row.version
                            ))
                        })
                };
                if row.deleted {
                    page.files.push(FileState {
                        path: row.path,
                        version: row.version,
                        content: None,
                        large: false,
                    });
                } else if large {
                    let content = read()?;
                    page.large.push(LargeFile {
                        path: row.path,
                        version: row.version,
                        size: row.size,
                        chunks: chunks_of(row.size),
                        hash: hash_of(&content),
                    });
                } else {
                    page.files.push(FileState {
                        content: Some(read()?),
                        path: row.path,
                        version: row.version,
                        large: false,
                    });
                }
            }
            if page.next.is_none() {
                page.conflicts = conflicts(connection, request.drive, floor)?;
            }
            Ok(page)
        })
        .await
    }

    /// One chunk of a large file's version.
    pub async fn file_chunk(
        &self,
        caller: &Caller,
        request: ChunkRequest,
    ) -> Result<FileChunk, Refusal> {
        self.readable(caller, request.drive, request.actor).await?;
        let blobs = Arc::clone(&self.blobs);
        tokio::task::spawn_blocking(move || {
            let content = blobs
                .read_file(request.drive, request.version, &request.path)
                .map_err(|err| Refusal::internal(err.to_string()))?
                .ok_or_else(|| {
                    Refusal::not_found(format!(
                        "{}: {} has no version {} (it may have been replaced)",
                        request.drive, request.path, request.version
                    ))
                })?;
            let chunks = chunks_of(u64::try_from(content.len()).unwrap_or(u64::MAX));
            if request.index >= chunks.max(1) {
                return Err(Refusal::bad_request(format!(
                    "{}: chunk {} is past the {chunks} chunks of the file",
                    request.path, request.index
                )));
            }
            Ok(FileChunk {
                drive: request.drive,
                content: chunk_of(&content, request.index).to_vec(),
                path: request.path,
                version: request.version,
                index: request.index,
                chunks,
            })
        })
        .await
        .map_err(|err| Refusal::internal(err.to_string()))?
    }
}

fn conflicts(
    connection: &rusqlite::Connection,
    drive: DriveId,
    floor: u64,
) -> Result<Vec<FileConflict>, Refusal> {
    let mut statement = connection
        .prepare_cached(
            "SELECT sync_id, path, copy, session, version FROM drive_conflicts
             WHERE drive = ?1 AND sync_id > ?2 ORDER BY sync_id, rowid",
        )
        .map_err(sql)?;
    let rows = statement
        .query_map(params![drive.to_string(), floor], |row| {
            Ok((
                row.get::<_, u64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, u64>(4)?,
            ))
        })
        .map_err(sql)?;
    let mut found = Vec::new();
    for row in rows {
        let (sync_id, path, copy, session, version) = row.map_err(sql)?;
        found.push(FileConflict {
            sync_id,
            path,
            copy,
            session: session
                .parse()
                .map_err(|err: minifactory_model::IdError| Refusal::internal(err.to_string()))?,
            version,
        });
    }
    Ok(found)
}
