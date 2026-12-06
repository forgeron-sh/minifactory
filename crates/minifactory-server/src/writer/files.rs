//! File-level changes to a drive (DEC-0117). A change names the version it started from;
//! the model decides what to do with it ([`minifactory_model::resolve`]) and this module
//! reads and writes the versions. A version is the `syncId` of the write that made it.

use std::collections::BTreeMap;

use minifactory_model::{
    Base, Drive, DriveEntry, DriveId, EntityId, EntryKind, FileResolution, Held, Incoming, Role,
    conflict_path, resolve,
};
use minifactory_protocol::{
    Bundle, BundleFile, Entity, ExportManifest, ExportedFile, FileChange, FileConflict,
    FileOutcome, FileResult, FileState, FilesAnswer, FilesBatch, FilesDelta, FilesRestore, Refusal,
};
use rusqlite::{OptionalExtension, params};

use super::{Done, State, gate, json, sql};

/// How many versions of a file the server keeps, the newest ones: enough for a session
/// that was away for a while to still find the version its change started from. A change
/// older than that is kept as a copy instead of merged.
const VERSIONS_KEPT: u64 = 16;

/// What a batch did, for the writer's announcement.
#[derive(Debug, Clone, PartialEq)]
pub struct FilesDone {
    pub answer: FilesAnswer,
    /// False for a batch answered again, or one that changed nothing: it takes no `syncId`
    /// and is announced to no one.
    pub written: bool,
}

/// A version of a file as the table holds it.
struct Row {
    version: u64,
    deleted: bool,
}

impl State<'_> {
    pub(super) fn files(&self, batch: &FilesBatch) -> Result<Done, Refusal> {
        gate(self.caller, batch.actor)?;
        let recorded: Option<(String, String, String)> = self
            .tx
            .prepare_cached("SELECT drive, session, answer FROM drive_batches WHERE batch = ?1")
            .and_then(|mut statement| {
                statement
                    .query_row([&batch.batch], |row| {
                        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
                    })
                    .optional()
            })
            .map_err(sql)?;
        if let Some((drive, session, text)) = recorded {
            // An answer holds file contents: only the batch's own sender gets it again.
            if drive != batch.drive.to_string() || session != batch.session.to_string() {
                return Err(Refusal::bad_request(format!(
                    "batch {} was used already by another drive or session",
                    batch.batch
                )));
            }
            let answer = serde_json::from_str(&text)
                .map_err(|err| Refusal::internal(format!("batch {}: {err}", batch.batch)))?;
            return Ok(Done::Files(FilesDone {
                answer,
                written: false,
            }));
        }
        let id = EntityId::Drive(batch.drive);
        let Some((_, Entity::Drive(drive))) = self.load(id)? else {
            return Err(Refusal::not_found(format!("{id} does not exist")));
        };
        if drive.cleaned.is_some() {
            return Err(Refusal::model(format!(
                "{id} is cleaned: nothing is saved to it"
            )));
        }
        // A session that only reads a drive holds it with a batch of no change.
        let allowed = if batch.changes.is_empty() {
            drive.may_restore(batch.actor)
        } else {
            drive.may_save(batch.actor)
        };
        if !allowed {
            return Err(Refusal::forbidden(format!(
                "{} may not write to {id}: only its writers and the human do",
                batch.actor
            )));
        }
        self.tx
            .execute(
                "INSERT OR IGNORE INTO drive_holds (drive, session) VALUES (?1, ?2)",
                params![batch.drive.to_string(), batch.session.to_string()],
            )
            .map_err(sql)?;
        let mut applying = Applying {
            state: self,
            drive: &drive,
            batch,
            live: self.live(batch.drive)?,
            sync_id: None,
            touched: Vec::new(),
        };
        let mut results = Vec::with_capacity(batch.changes.len());
        for change in &batch.changes {
            let result = match applying.change(change) {
                Ok(result) => result,
                Err(refusal) => {
                    // The transaction is dropped: the content written so far goes with it.
                    for (drive, version, path) in self.written_files.take() {
                        self.blobs.remove_file(drive, version, &path).ok();
                    }
                    return Err(refusal);
                }
            };
            results.push(FileOutcome {
                path: change.path.clone(),
                result,
            });
        }
        let sync_id = applying.sync_id;
        let touched = std::mem::take(&mut applying.touched);
        for path in touched {
            self.prune(batch.drive, &path)?;
        }
        let answer = FilesAnswer {
            batch: batch.batch.clone(),
            sync_id: match sync_id {
                Some(sync_id) => sync_id,
                None => self
                    .tx
                    .query_row("SELECT last FROM sync WHERE one = 1", [], |row| row.get(0))
                    .map_err(sql)?,
            },
            results,
            delta: self.delta(batch.drive, batch.since, sync_id)?,
        };
        self.tx
            .execute(
                "INSERT INTO drive_batches (batch, drive, session, answer) VALUES (?1, ?2, ?3, ?4)",
                params![
                    batch.batch,
                    batch.drive.to_string(),
                    batch.session.to_string(),
                    json(&answer)?
                ],
            )
            .map_err(sql)?;
        Ok(Done::Files(FilesDone {
            answer,
            written: sync_id.is_some(),
        }))
    }

    /// A save of the files the drive holds now: the live files are read into a bundle and
    /// saved as any bundle is, so the snapshot keeps its content after the versions it came
    /// from are pruned.
    pub(super) fn save_files(
        &self,
        drive: DriveId,
        actor: Role,
        message: &str,
    ) -> Result<(Done, Option<(DriveId, u64)>), Refusal> {
        let mut files = Vec::new();
        for (path, _) in self.live(drive)? {
            let version = self
                .latest(drive, &path)?
                .ok_or_else(|| Refusal::internal(format!("{drive}: {path} has no version")))?
                .version;
            files.push(BundleFile {
                bytes: self.content(drive, &path, version)?,
                path,
            });
        }
        self.save(drive, actor, &Bundle { files }, message, None)
    }

    /// Brings a drive back to one of its saves as the changes of a batch, so each file is
    /// judged like any other change. A change starts from the version the restoring session
    /// had at `since`; a file changed by someone else after that is merged or kept as a
    /// copy. A file the save lacks is deleted only if the session had it; one that is new
    /// to the session since is someone else's, and stays.
    pub(super) fn restore_files(&self, restore: &FilesRestore) -> Result<Done, Refusal> {
        let id = EntityId::Drive(restore.drive);
        let saved: Option<u64> = self
            .tx
            .query_row(
                "SELECT save FROM saves WHERE drive = ?1 AND save = ?2",
                params![restore.drive.to_string(), restore.save],
                |row| row.get(0),
            )
            .optional()
            .map_err(sql)?;
        if saved.is_none() {
            return Err(Refusal::not_found(format!(
                "{id} has no save {}",
                restore.save
            )));
        }
        let bundle = self
            .blobs
            .read_save(restore.drive, restore.save)
            .map_err(|err| Refusal::internal(err.to_string()))?
            .ok_or_else(|| {
                Refusal::internal(format!("{id}: save {} has no content", restore.save))
            })?;
        let wanted: BTreeMap<&str, &[u8]> = bundle
            .files
            .iter()
            .map(|file| (file.path.as_str(), file.bytes.as_slice()))
            .collect();
        let mut paths: Vec<String> = self.live(restore.drive)?.into_keys().collect();
        paths.extend(wanted.keys().map(|path| (*path).to_owned()));
        paths.sort();
        paths.dedup();
        let mut changes = Vec::new();
        for path in paths {
            let current = match self.latest(restore.drive, &path)? {
                Some(row) if !row.deleted => {
                    Some(self.content(restore.drive, &path, row.version)?)
                }
                Some(_) | None => None,
            };
            let target = wanted.get(path.as_str()).copied();
            if current.as_deref() == target {
                continue;
            }
            let seen = self.seen(restore.drive, &path, restore.since)?;
            // A file the save lacks that the session never saw is someone else's.
            if target.is_none() && seen.as_ref().is_none_or(|row| row.deleted) {
                continue;
            }
            changes.push(FileChange {
                path,
                base: seen.map(|row| row.version),
                content: target.map(<[u8]>::to_vec),
            });
        }
        self.files(&FilesBatch {
            batch: restore.batch.clone(),
            drive: restore.drive,
            session: restore.session,
            actor: restore.actor,
            since: Some(restore.since),
            changes,
        })
    }

    /// The newest version of a file not past `since`: what a session that last applied
    /// `since` has of it.
    fn seen(&self, drive: DriveId, path: &str, since: u64) -> Result<Option<Row>, Refusal> {
        self.tx
            .prepare_cached(
                "SELECT version, deleted FROM drive_file_versions
                 WHERE drive = ?1 AND path = ?2 AND version <= ?3
                 ORDER BY version DESC LIMIT 1",
            )
            .and_then(|mut statement| {
                statement
                    .query_row(params![drive.to_string(), path, since], |row| {
                        Ok(Row {
                            version: row.get(0)?,
                            deleted: row.get::<_, i64>(1)? != 0,
                        })
                    })
                    .optional()
            })
            .map_err(sql)
    }

    /// The files of one drive from an export, at the versions they had. A version is a
    /// `syncId` the export already holds, so none may be past its end, and the bundle holds
    /// exactly the content of the files listed.
    pub(super) fn import_files(
        &self,
        manifest: &ExportManifest,
        drive: DriveId,
        files: &[ExportedFile],
        bundle: &Bundle,
    ) -> Result<Done, Refusal> {
        let id = EntityId::Drive(drive);
        if self.load(id)?.is_none() {
            return Err(Refusal::model(format!(
                "{id} was not imported: no files for it"
            )));
        }
        let held: u64 = self
            .tx
            .query_row(
                "SELECT COUNT(*) FROM drive_file_versions WHERE drive = ?1",
                [drive.to_string()],
                |row| row.get(0),
            )
            .map_err(sql)?;
        if held != 0 {
            return Err(Refusal::model(format!("{id} has its files already")));
        }
        let mut content: BTreeMap<&str, &[u8]> = BTreeMap::new();
        for file in &bundle.files {
            content.insert(file.path.as_str(), file.bytes.as_slice());
        }
        if content.len() != bundle.files.len() {
            return Err(Refusal::model(format!(
                "{id}: the bundle holds a path twice"
            )));
        }
        if files.len() != content.len() {
            return Err(Refusal::model(format!(
                "{id}: {} files are listed and the bundle holds {}",
                files.len(),
                content.len()
            )));
        }
        for file in files {
            if file.drive != drive {
                return Err(Refusal::model(format!(
                    "{}: {} is listed for {id}",
                    file.drive, file.path
                )));
            }
            if file.version == 0 || file.version > manifest.last_sync_id {
                return Err(Refusal::model(format!(
                    "{id}: {} is at version {}, which is not one of the export's (1 to {})",
                    file.path, file.version, manifest.last_sync_id
                )));
            }
            let Some(bytes) = content.get(file.path.as_str()) else {
                return Err(Refusal::model(format!(
                    "{id}: the bundle holds no content for {}",
                    file.path
                )));
            };
            let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
            if size != file.size {
                return Err(Refusal::model(format!(
                    "{id}: {} holds {size} bytes and the export says {}",
                    file.path, file.size
                )));
            }
            // The row and the content are written together, the content last so a path the
            // disk refuses leaves no row.
            self.blobs
                .write_file(drive, file.version, &file.path, bytes)
                .map_err(|err| Refusal::model(format!("{id}: {:?}: {err}", file.path)))?;
            self.written_files
                .borrow_mut()
                .push((drive, file.version, file.path.clone()));
            self.tx
                .execute(
                    "INSERT INTO drive_file_versions (drive, path, version, deleted, size)
                     VALUES (?1, ?2, ?3, 0, ?4)",
                    params![drive.to_string(), file.path, file.version, file.size],
                )
                .map_err(sql)?;
        }
        Ok(Done::Imported {
            accepted: u64::try_from(files.len()).unwrap_or(u64::MAX),
        })
    }

    /// The live files of a drive with their sizes.
    fn live(&self, drive: DriveId) -> Result<BTreeMap<String, u64>, Refusal> {
        let mut statement = self
            .tx
            .prepare_cached(
                "SELECT path, size FROM drive_file_versions v
                 WHERE drive = ?1 AND deleted = 0
                   AND version = (SELECT MAX(version) FROM drive_file_versions
                                  WHERE drive = v.drive AND path = v.path)",
            )
            .map_err(sql)?;
        let rows = statement
            .query_map([drive.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }

    fn latest(&self, drive: DriveId, path: &str) -> Result<Option<Row>, Refusal> {
        self.tx
            .prepare_cached(
                "SELECT version, deleted FROM drive_file_versions
                 WHERE drive = ?1 AND path = ?2 ORDER BY version DESC LIMIT 1",
            )
            .and_then(|mut statement| {
                statement
                    .query_row(params![drive.to_string(), path], |row| {
                        Ok(Row {
                            version: row.get(0)?,
                            deleted: row.get::<_, i64>(1)? != 0,
                        })
                    })
                    .optional()
            })
            .map_err(sql)
    }

    fn version(&self, drive: DriveId, path: &str, version: u64) -> Result<Option<Row>, Refusal> {
        self.tx
            .prepare_cached(
                "SELECT version, deleted FROM drive_file_versions
                 WHERE drive = ?1 AND path = ?2 AND version = ?3",
            )
            .and_then(|mut statement| {
                statement
                    .query_row(params![drive.to_string(), path, version], |row| {
                        Ok(Row {
                            version: row.get(0)?,
                            deleted: row.get::<_, i64>(1)? != 0,
                        })
                    })
                    .optional()
            })
            .map_err(sql)
    }

    /// The content of a version that is not a deletion.
    fn content(&self, drive: DriveId, path: &str, version: u64) -> Result<Vec<u8>, Refusal> {
        self.blobs
            .read_file(drive, version, path)
            .map_err(|err| Refusal::internal(err.to_string()))?
            .ok_or_else(|| {
                Refusal::internal(format!(
                    "{drive}: {path} has no content at version {version}"
                ))
            })
    }

    /// Drops the versions of a file past the newest [`VERSIONS_KEPT`]; their content goes
    /// after the commit.
    fn prune(&self, drive: DriveId, path: &str) -> Result<(), Refusal> {
        let old: Vec<u64> = {
            let mut statement = self
                .tx
                .prepare_cached(
                    "SELECT version FROM drive_file_versions WHERE drive = ?1 AND path = ?2
                     ORDER BY version DESC LIMIT -1 OFFSET ?3",
                )
                .map_err(sql)?;
            let rows = statement
                .query_map(params![drive.to_string(), path, VERSIONS_KEPT], |row| {
                    row.get(0)
                })
                .map_err(sql)?;
            rows.collect::<Result<_, _>>().map_err(sql)?
        };
        for version in old {
            self.tx
                .execute(
                    "DELETE FROM drive_file_versions
                     WHERE drive = ?1 AND path = ?2 AND version = ?3",
                    params![drive.to_string(), path, version],
                )
                .map_err(sql)?;
            self.pruned
                .borrow_mut()
                .push((drive, version, path.to_owned()));
        }
        Ok(())
    }

    /// What changed in a drive after `since` (everything live when it is `None`), with the
    /// conflicts recorded after it.
    fn delta(
        &self,
        drive: DriveId,
        since: Option<u64>,
        sync_id: Option<u64>,
    ) -> Result<FilesDelta, Refusal> {
        let floor = since.unwrap_or(0);
        let rows: Vec<(String, u64, bool, u64)> = {
            let mut statement = self
                .tx
                .prepare_cached(
                    "SELECT path, version, deleted, size FROM drive_file_versions v
                     WHERE drive = ?1 AND version > ?2
                       AND version = (SELECT MAX(version) FROM drive_file_versions
                                      WHERE drive = v.drive AND path = v.path)
                     ORDER BY path",
                )
                .map_err(sql)?;
            let rows = statement
                .query_map(params![drive.to_string(), floor], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get::<_, i64>(2)? != 0,
                        row.get(3)?,
                    ))
                })
                .map_err(sql)?;
            rows.collect::<Result<_, _>>().map_err(sql)?
        };
        let mut files = Vec::new();
        let page = u64::try_from(minifactory_protocol::PAGE_BYTES).unwrap_or(u64::MAX);
        for (path, version, deleted, size) in rows {
            if deleted && since.is_none() {
                continue;
            }
            // A message carries 1 MiB: a large file is read in chunks, as a load does.
            let large = !deleted && size > page;
            let content = if deleted || large {
                None
            } else {
                Some(self.content(drive, &path, version)?)
            };
            files.push(FileState {
                path,
                version,
                content,
                large,
            });
        }
        let conflicts: Vec<(u64, String, Option<String>, String, u64)> = {
            let mut statement = self
                .tx
                .prepare_cached(
                    "SELECT sync_id, path, copy, session, version FROM drive_conflicts
                     WHERE drive = ?1 AND sync_id > ?2 ORDER BY sync_id, rowid",
                )
                .map_err(sql)?;
            let rows = statement
                .query_map(params![drive.to_string(), floor], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                })
                .map_err(sql)?;
            rows.collect::<Result<_, _>>().map_err(sql)?
        };
        let conflicts = conflicts
            .into_iter()
            .map(|(sync_id, path, copy, session, version)| {
                Ok(FileConflict {
                    sync_id,
                    path,
                    copy,
                    session: session.parse().map_err(|err: minifactory_model::IdError| {
                        Refusal::internal(err.to_string())
                    })?,
                    version,
                })
            })
            .collect::<Result<Vec<_>, Refusal>>()?;
        let sync_id = match sync_id {
            Some(sync_id) => sync_id,
            None => self
                .tx
                .query_row("SELECT last FROM sync WHERE one = 1", [], |row| row.get(0))
                .map_err(sql)?,
        };
        Ok(FilesDelta {
            sync_id,
            drive,
            files,
            conflicts,
        })
    }

    /// Removes every version of a drive's files: the rows now, the content after the commit.
    pub(super) fn clear_drive_files(&self, drive: DriveId) -> Result<(), Refusal> {
        for table in ["drive_file_versions", "drive_holds", "drive_conflicts"] {
            self.tx
                .execute(
                    &format!("DELETE FROM {table} WHERE drive = ?1"),
                    [drive.to_string()],
                )
                .map_err(sql)?;
        }
        self.cleared_files.borrow_mut().push(drive);
        Ok(())
    }
}

/// One batch being applied: the files it has written so far are what the next change sees.
struct Applying<'a, 'tx> {
    state: &'a State<'tx>,
    drive: &'a Drive,
    batch: &'a FilesBatch,
    live: BTreeMap<String, u64>,
    sync_id: Option<u64>,
    touched: Vec<String>,
}

impl Applying<'_, '_> {
    fn change(&mut self, change: &FileChange) -> Result<FileResult, Refusal> {
        let path = change.path.as_str();
        let content = change.content.as_deref();
        if let Some(reason) = self.refusal(path, content) {
            return Ok(FileResult::Refused { reason });
        }
        let drive = self.batch.drive;
        let latest = self.state.latest(drive, path)?;
        let held_bytes = match &latest {
            Some(row) if !row.deleted => Some(self.state.content(drive, path, row.version)?),
            Some(_) | None => None,
        };
        let held = latest.as_ref().map(|row| Held {
            version: row.version,
            bytes: held_bytes.as_deref(),
        });
        let base_bytes = match change.base {
            Some(version) if latest.as_ref().is_none_or(|row| row.version != version) => match self
                .state
                .version(drive, path, version)?
            {
                Some(row) if !row.deleted => Some(self.state.content(drive, path, row.version)?),
                Some(_) | None => None,
            },
            Some(_) | None => None,
        };
        let base = match (change.base, &base_bytes) {
            (None, _) => Base::Empty,
            (Some(_), Some(bytes)) => Base::Bytes(bytes),
            (Some(version), None) => match self.state.version(drive, path, version)? {
                Some(_) => Base::Empty,
                None => Base::Unknown,
            },
        };
        let incoming = Incoming {
            base: change.base,
            bytes: content,
        };
        let kept = latest.as_ref().map_or(0, |row| row.version);
        match resolve(&incoming, held.as_ref(), base) {
            FileResolution::Applied => {
                if latest.is_none() && content.is_none() {
                    return Ok(FileResult::Unchanged { version: 0 });
                }
                match self.put(path, content)? {
                    Ok(version) => Ok(FileResult::Applied { version }),
                    Err(reason) => Ok(FileResult::Refused { reason }),
                }
            }
            FileResolution::Unchanged => Ok(FileResult::Unchanged { version: kept }),
            FileResolution::Merged(bytes) => {
                if let Some(reason) = self.refusal(path, Some(&bytes)) {
                    return Ok(FileResult::Refused { reason });
                }
                match self.put(path, Some(&bytes))? {
                    Ok(version) => Ok(FileResult::Merged { version }),
                    Err(reason) => Ok(FileResult::Refused { reason }),
                }
            }
            FileResolution::KeepBoth => {
                let copy = conflict_path(path, &self.batch.session.to_string(), |name| {
                    self.live.keys().any(|live| live.eq_ignore_ascii_case(name))
                        || self.state.latest(drive, name).ok().flatten().is_some()
                });
                if let Some(reason) = self.refusal(&copy, content) {
                    return Ok(FileResult::Refused { reason });
                }
                if let Err(reason) = self.put(&copy, content)? {
                    return Ok(FileResult::Refused { reason });
                }
                self.conflict(path, Some(&copy), kept)?;
                Ok(FileResult::Conflict {
                    version: kept,
                    copy: Some(copy),
                })
            }
            FileResolution::KeepServer => {
                self.sync_id()?;
                self.conflict(path, None, kept)?;
                Ok(FileResult::Conflict {
                    version: kept,
                    copy: None,
                })
            }
        }
    }

    fn sync_id(&mut self) -> Result<u64, Refusal> {
        match self.sync_id {
            Some(sync_id) => Ok(sync_id),
            None => {
                let sync_id = self.state.next_sync_id()?;
                self.sync_id = Some(sync_id);
                Ok(sync_id)
            }
        }
    }

    fn conflict(&mut self, path: &str, copy: Option<&str>, version: u64) -> Result<(), Refusal> {
        let sync_id = self.sync_id()?;
        self.state
            .tx
            .execute(
                "INSERT INTO drive_conflicts (drive, sync_id, path, copy, session, version)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    self.batch.drive.to_string(),
                    sync_id,
                    path,
                    copy,
                    self.batch.session.to_string(),
                    version
                ],
            )
            .map_err(sql)?;
        Ok(())
    }

    /// Writes a new version of a file: its content, then its row. A write that cannot be
    /// made on disk (a path that is a folder of another file's) is a refusal of the file.
    fn put(&mut self, path: &str, content: Option<&[u8]>) -> Result<Result<u64, String>, Refusal> {
        let version = self.sync_id()?;
        let drive = self.batch.drive;
        if let Some(bytes) = content {
            if let Err(err) = self.state.blobs.write_file(drive, version, path, bytes) {
                return Ok(Err(format!("{path:?} cannot be written: {err}")));
            }
            self.state
                .written_files
                .borrow_mut()
                .push((drive, version, path.to_owned()));
        }
        let size = content.map_or(0, |bytes| u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        self.state
            .tx
            .execute(
                "INSERT OR REPLACE INTO drive_file_versions (drive, path, version, deleted, size)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    drive.to_string(),
                    path,
                    version,
                    i64::from(content.is_none()),
                    size
                ],
            )
            .map_err(sql)?;
        match content {
            Some(_) => {
                self.live.insert(path.to_owned(), size);
            }
            None => {
                self.live.remove(path);
            }
        }
        if !self.touched.iter().any(|touched| touched == path) {
            self.touched.push(path.to_owned());
        }
        Ok(Ok(version))
    }

    /// Why this file cannot be taken, if it cannot: what a drive's save refuses, per file,
    /// and the drive's totals once the file is in.
    fn refusal(&self, path: &str, content: Option<&[u8]>) -> Option<String> {
        let entry = match content {
            Some(bytes) => DriveEntry::file(path, bytes),
            None => DriveEntry {
                path: path.to_owned(),
                size: 0,
                kind: EntryKind::Text,
            },
        };
        let issues = self.drive.content_issues(&[entry]);
        if !issues.is_empty() {
            let shown: Vec<String> = issues.iter().map(ToString::to_string).collect();
            return Some(shown.join("; "));
        }
        let bytes = content?;
        let lower = path.to_lowercase();
        for other in self.live.keys() {
            let other_lower = other.to_lowercase();
            let nested = other_lower.starts_with(&format!("{lower}/"))
                || lower.starts_with(&format!("{other_lower}/"));
            if nested || (other_lower == lower && other != path) {
                return Some(format!(
                    "{path:?} and {other:?} cannot both be written: one is the other's folder, or they differ only by case"
                ));
            }
        }
        let caps = self.drive.caps();
        let own = self.live.get(path).copied();
        let held: u64 = self.live.values().sum();
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let total = held.saturating_sub(own.unwrap_or(0)).saturating_add(size);
        if total > caps.bytes {
            return Some(format!(
                "the drive would hold {total} bytes, over the cap of {}",
                caps.bytes
            ));
        }
        let files = u64::try_from(self.live.len()).unwrap_or(u64::MAX);
        if own.is_none() && files.saturating_add(1) > caps.files {
            return Some(format!(
                "the drive would hold {} files, over the cap of {}",
                files.saturating_add(1),
                caps.files
            ));
        }
        None
    }
}
