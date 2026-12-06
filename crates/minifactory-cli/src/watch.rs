//! The drive watcher of DEC-0117: the drives a role may read live as files under
//! `.minifactory/drives/<scope>-<name>/`, a change to a file goes to the server after a few
//! quiet seconds as one batch, and what others changed arrives on the files that have no
//! unsent change of their own. A write never waits for the server: offline, changes stay on
//! disk and go when it is back. The server merges, and tells of what it could not merge in
//! `.minifactory/conflicts.md`.
//!
//! Files are found by polling, not by a file watcher library: a drive is capped at tens of
//! megabytes and a pass reads only the files whose size or time changed, so the polling is
//! cheap and the tree gains no dependency.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use minifactory_model::{Drive, DriveId, Mission, MissionSnapshot, Role, Session, SessionId};
use minifactory_protocol::{
    FileChange, FileConflict, FileResult, FilesAnswer, FilesBatch, FilesDelta, PAGE_BYTES, Refusal,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use minifactory_cli::client::{ClientError, FilesLink, Load, LoadError, load_drive};

#[cfg(test)]
mod tests;

/// How long a file must stay as it is before it is sent.
pub const QUIET: Duration = Duration::from_secs(3);

/// How often the watcher looks at the files.
pub const PASS: Duration = Duration::from_millis(500);

/// How long after a failed connection the next one is tried.
const RETRY: Duration = Duration::from_secs(1);

/// The content one batch carries, well under the message cap of the sync (1 MiB, and
/// base64 makes content a third larger).
const BATCH_BYTES: usize = 600 * 1024;

/// How many times a load starts again when a file changed between its page and its chunks.
const LOAD_TRIES: usize = 3;

#[derive(Debug, Error)]
pub enum WatchError {
    #[error("{0}")]
    Io(String),
    #[error(transparent)]
    Link(#[from] ClientError),
    #[error(transparent)]
    Load(#[from] LoadError),
}

/// Where the server is reached: batches, loads and what others announce.
pub trait Link {
    fn exchange(&mut self, batch: &FilesBatch) -> Result<FilesAnswer, ClientError>;
    fn load(
        &mut self,
        drive: DriveId,
        session: SessionId,
        actor: Role,
        since: Option<u64>,
    ) -> Result<Load, LoadError>;
    fn announced(&mut self) -> Result<Vec<FilesDelta>, ClientError>;
}

impl Link for FilesLink {
    fn exchange(&mut self, batch: &FilesBatch) -> Result<FilesAnswer, ClientError> {
        FilesLink::exchange(self, batch)
    }

    fn load(
        &mut self,
        drive: DriveId,
        session: SessionId,
        actor: Role,
        since: Option<u64>,
    ) -> Result<Load, LoadError> {
        let mut tries = 1;
        loop {
            match load_drive(self, drive, session, actor, since) {
                // A file replaced between its page and its chunks: the page is stale, so
                // the load starts again from the first one.
                Err(LoadError::Chunk { .. } | LoadError::Transfer(_)) if tries < LOAD_TRIES => {
                    tries += 1;
                }
                other => return other,
            }
        }
    }

    fn announced(&mut self) -> Result<Vec<FilesDelta>, ClientError> {
        FilesLink::announced(self)
    }
}

/// A drive the watcher keeps: where it lives under `drives/`, and whether the role may
/// write it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub drive: DriveId,
    pub dir: String,
    pub writable: bool,
}

/// The drives `role` may read, named `<scope>-<name>`, or `<scope>-<name>-<id>` when two
/// would share a folder.
pub fn held_by(drives: &[Drive], role: Role) -> Vec<Held> {
    let readable: Vec<&Drive> = drives
        .iter()
        .filter(|drive| drive.cleaned.is_none() && drive.may_restore(role))
        .collect();
    let name = |drive: &Drive| format!("{}-{}", drive.scope, drive.name);
    readable
        .iter()
        .map(|drive| {
            let shared = readable
                .iter()
                .filter(|other| name(other) == name(drive))
                .count()
                > 1;
            Held {
                drive: drive.id,
                dir: if shared {
                    format!("{}-{}", name(drive), drive.id)
                } else {
                    name(drive)
                },
                writable: drive.may_save(role),
            }
        })
        .collect()
}

/// What a file was when the folder and the server last agreed on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Known {
    version: u64,
    /// None: the file did not exist then.
    digest: Option<u64>,
}

/// What survives the watcher: the version of each file when last in sync, the `syncId`
/// applied, and what the agent was told.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Record {
    since: Option<u64>,
    conflicts_seen: u64,
    files: BTreeMap<String, Known>,
    notes: Vec<String>,
}

/// What the server puts in the name of the copy it keeps of a file it could not merge.
const CONFLICT_MARK: &str = ".conflict-";

/// A file as the last pass saw it.
#[derive(Debug, Clone, Copy)]
struct Seen {
    signature: Option<(u64, SystemTime)>,
    digest: Option<u64>,
    /// When it last changed, by the clock of the pass.
    changed: Instant,
}

/// A batch sent and not yet answered, kept to be sent again as it is.
struct Inflight {
    batch: FilesBatch,
    sent: BTreeMap<String, Option<u64>>,
}

/// FNV-1a: enough to tell two contents apart, and the same on every run and platform.
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn io_error(path: &Path, err: &std::io::Error) -> WatchError {
    WatchError::Io(format!("{}: {err}", path.display()))
}

/// A path a server names, refused where it would leave the folder.
fn relative(path: &str) -> Option<&Path> {
    let relative = Path::new(path);
    let plain = relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    (!path.is_empty() && plain).then_some(relative)
}

fn walk(root: &Path, at: &Path, found: &mut BTreeMap<String, (u64, SystemTime)>) {
    let Ok(entries) = std::fs::read_dir(at) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        // Links are not followed: a link in a drive must not reach outside it.
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            walk(root, &path, found);
        } else if meta.is_file()
            && !path.to_string_lossy().ends_with(".minifactory-tmp")
            && let Ok(name) = path.strip_prefix(root)
        {
            let parts: Vec<String> = name
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect();
            found.insert(
                parts.join("/"),
                (
                    meta.len(),
                    meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                ),
            );
        }
    }
}

/// One drive's folder and what the watcher knows of it.
struct Folder {
    held: Held,
    dir: PathBuf,
    record_path: PathBuf,
    record: Record,
    seen: BTreeMap<String, Seen>,
    /// Files the server refused, with the digest that was refused and why: not sent again
    /// until they change.
    refused: BTreeMap<String, (Option<u64>, String)>,
    /// Files whose server version must be read again: the server merged or kept it.
    refetch: BTreeSet<String>,
    /// A delta named a file too large to carry: the next catch-up reads it in chunks.
    reload: bool,
    inflight: Option<Inflight>,
    counter: u64,
}

impl Folder {
    fn open(root: &Path, held: Held) -> Result<Self, WatchError> {
        let dir = root.join("drives").join(&held.dir);
        std::fs::create_dir_all(&dir).map_err(|err| io_error(&dir, &err))?;
        let record_path = root.join("sync").join(format!("{}.json", held.drive));
        let record = match std::fs::read_to_string(&record_path) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|err| WatchError::Io(format!("{}: {err}", record_path.display())))?,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Record::default(),
            Err(err) => return Err(io_error(&record_path, &err)),
        };
        Ok(Self {
            held,
            dir,
            record_path,
            record,
            seen: BTreeMap::new(),
            refused: BTreeMap::new(),
            refetch: BTreeSet::new(),
            reload: false,
            inflight: None,
            counter: 0,
        })
    }

    fn save_record(&self) -> Result<(), WatchError> {
        let parent = self.record_path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(parent).map_err(|err| io_error(parent, &err))?;
        let text =
            serde_json::to_string(&self.record).map_err(|err| WatchError::Io(err.to_string()))?;
        let temporary = self.record_path.with_extension("tmp");
        std::fs::write(&temporary, text).map_err(|err| io_error(&temporary, &err))?;
        std::fs::rename(&temporary, &self.record_path)
            .map_err(|err| io_error(&self.record_path, &err))
    }

    /// The digest of the file on disk now, none when it is not there.
    fn local(&self, path: &str) -> Option<u64> {
        std::fs::read(self.dir.join(path))
            .ok()
            .map(|bytes| digest(&bytes))
    }

    /// Looks at the files: what is new or different since the last pass starts its quiet
    /// time, a file that went away is a deletion to send.
    fn scan(&mut self, now: Instant) {
        let mut present = BTreeMap::new();
        walk(&self.dir, &self.dir, &mut present);
        for (path, signature) in &present {
            let stale = self
                .seen
                .get(path)
                .is_none_or(|seen| seen.signature != Some(*signature));
            if stale && let Ok(bytes) = std::fs::read(self.dir.join(path)) {
                self.seen.insert(
                    path.clone(),
                    Seen {
                        signature: Some(*signature),
                        digest: Some(digest(&bytes)),
                        changed: now,
                    },
                );
            }
        }
        let names: BTreeSet<String> = self
            .seen
            .keys()
            .chain(self.record.files.keys())
            .cloned()
            .collect();
        for path in names {
            if present.contains_key(&path) {
                continue;
            }
            let was_there = match self.seen.get(&path) {
                Some(seen) => seen.digest.is_some(),
                None => self
                    .record
                    .files
                    .get(&path)
                    .is_some_and(|known| known.digest.is_some()),
            };
            if was_there {
                self.seen.insert(
                    path,
                    Seen {
                        signature: None,
                        digest: None,
                        changed: now,
                    },
                );
            }
        }
    }

    /// The files the server does not have as they are: changed and not yet sent, in a
    /// batch on its way, or refused. A drive the role cannot write is sealed and sends
    /// nothing, so it holds none.
    fn unsent(&self) -> Vec<String> {
        if !self.held.writable {
            return Vec::new();
        }
        let mut paths: BTreeSet<String> = self
            .seen
            .keys()
            .filter(|path| self.is_dirty(path))
            .cloned()
            .collect();
        if let Some(inflight) = &self.inflight {
            paths.extend(inflight.sent.keys().cloned());
        }
        paths.into_iter().collect()
    }

    /// The conflict copies on disk: the server writes `<name>.conflict-<session>.<ext>`.
    fn conflict_copies(&self) -> Vec<String> {
        self.seen
            .iter()
            .filter(|(path, seen)| seen.digest.is_some() && path.contains(CONFLICT_MARK))
            .map(|(path, _)| path.clone())
            .collect()
    }

    fn is_dirty(&self, path: &str) -> bool {
        self.seen.get(path).is_some_and(|seen| {
            seen.digest != self.record.files.get(path).and_then(|known| known.digest)
        })
    }

    /// The files that changed and have been quiet for `quiet`.
    fn due(&self, now: Instant, quiet: Duration) -> Vec<String> {
        if !self.held.writable {
            return Vec::new();
        }
        self.seen
            .iter()
            .filter(|(path, seen)| {
                self.is_dirty(path)
                    && now.saturating_duration_since(seen.changed) >= quiet
                    && self
                        .refused
                        .get(*path)
                        .is_none_or(|(refused, _)| *refused != seen.digest)
            })
            .map(|(path, _)| path.clone())
            .collect()
    }

    /// The next batch: the quiet files, read again now so a file written since the pass is
    /// not sent half-written, as many as fit in one message.
    fn prepare(
        &mut self,
        now: Instant,
        quiet: Duration,
        session: SessionId,
        actor: Role,
    ) -> Option<Inflight> {
        let mut changes = Vec::new();
        let mut sent = BTreeMap::new();
        let mut bytes = 0;
        for path in self.due(now, quiet) {
            let file = self.dir.join(&path);
            let content = std::fs::read(&file).ok();
            let signature = std::fs::metadata(&file).ok().map(|meta| {
                (
                    meta.len(),
                    meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                )
            });
            let seen = self.seen.get(&path).copied()?;
            if signature != seen.signature || content.is_none() != signature.is_none() {
                // Written since the pass: the quiet time starts again.
                self.seen.insert(
                    path,
                    Seen {
                        signature,
                        digest: content.as_deref().map(digest),
                        changed: now,
                    },
                );
                continue;
            }
            // A file over a page crosses in chunks of its own and takes no room in the
            // message of the batch.
            let size = content.as_ref().map_or(0, Vec::len);
            let size = if size > PAGE_BYTES { 0 } else { size };
            if !changes.is_empty() && bytes + size > BATCH_BYTES {
                break;
            }
            bytes += size;
            sent.insert(path.clone(), content.as_deref().map(digest));
            changes.push(FileChange {
                base: self.record.files.get(&path).map(|known| known.version),
                path,
                content,
            });
        }
        if changes.is_empty() {
            return None;
        }
        self.counter += 1;
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos());
        Some(Inflight {
            batch: FilesBatch {
                batch: format!("{session}-{}-{nanos:x}-{}", self.held.drive, self.counter),
                drive: self.held.drive,
                session,
                actor,
                since: self.record.since,
                changes,
            },
            sent,
        })
    }

    /// Writes a file the server holds, replacing the one on disk, and remembers it as in
    /// step.
    fn put(
        &mut self,
        path: &str,
        relative: &Path,
        content: Option<&[u8]>,
    ) -> Result<(), WatchError> {
        let file = self.dir.join(relative);
        let signature = match content {
            Some(bytes) => {
                if let Some(parent) = file.parent() {
                    std::fs::create_dir_all(parent).map_err(|err| io_error(parent, &err))?;
                }
                // Written beside and renamed, so a reader never sees half of it and a
                // watcher that dies mid-write leaves no half file to be sent as an edit.
                let mut name = file.as_os_str().to_owned();
                name.push(".minifactory-tmp");
                let temporary = PathBuf::from(name);
                std::fs::write(&temporary, bytes).map_err(|err| io_error(&temporary, &err))?;
                if file.exists() {
                    make_writable(&file);
                    std::fs::remove_file(&file).map_err(|err| io_error(&file, &err))?;
                }
                std::fs::rename(&temporary, &file).map_err(|err| io_error(&file, &err))?;
                if !self.held.writable {
                    seal(&file);
                }
                std::fs::metadata(&file).ok().map(|meta| {
                    (
                        meta.len(),
                        meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    )
                })
            }
            None => {
                if file.exists() {
                    make_writable(&file);
                    std::fs::remove_file(&file).map_err(|err| io_error(&file, &err))?;
                }
                prune(&self.dir, file.parent());
                None
            }
        };
        self.seen.insert(
            path.to_owned(),
            Seen {
                signature,
                digest: content.map(digest),
                changed: Instant::now(),
            },
        );
        Ok(())
    }

    /// Takes the server's files into the folder: a file with no unsent change of its own,
    /// and a newer version, is replaced; any other is left, and the merge happens on the
    /// server when it is sent. Returns whether every file was taken or already current.
    fn apply_files(
        &mut self,
        files: impl IntoIterator<Item = (String, u64, Option<Vec<u8>>)>,
    ) -> Result<bool, WatchError> {
        let mut all = true;
        for (path, version, content) in files {
            let Some(name) = relative(&path) else {
                all = false;
                continue;
            };
            let known = self.record.files.get(&path).copied();
            if self.local(&path) != known.and_then(|known| known.digest) {
                all = false;
                continue;
            }
            let newer = known.is_none_or(|known| version > known.version);
            if !(newer || self.refetch.remove(&path)) {
                continue;
            }
            self.refetch.remove(&path);
            self.put(&path, name, content.as_deref())?;
            self.record.files.insert(
                path,
                Known {
                    version,
                    digest: content.as_deref().map(digest),
                },
            );
        }
        Ok(all)
    }

    /// Takes a delta: its files, and the conflicts the agent has not been told of yet.
    /// Returns the lines to log.
    fn apply_delta(&mut self, delta: &FilesDelta) -> Result<Vec<String>, WatchError> {
        let mut taken = self.apply_files(
            delta
                .files
                .iter()
                .filter(|file| !file.large)
                .map(|file| (file.path.clone(), file.version, file.content.clone())),
        )?;
        if delta.files.iter().any(|file| file.large) {
            self.reload = true;
            taken = false;
        }
        if taken {
            self.record.since = Some(
                self.record
                    .since
                    .map_or(delta.sync_id, |held| held.max(delta.sync_id)),
            );
        }
        let lines = self.note_conflicts(&delta.conflicts);
        self.save_record()?;
        Ok(lines)
    }

    fn note_conflicts(&mut self, conflicts: &[FileConflict]) -> Vec<String> {
        let mut lines = Vec::new();
        for conflict in conflicts {
            if conflict.sync_id <= self.record.conflicts_seen {
                continue;
            }
            self.record.conflicts_seen = conflict.sync_id;
            let place = format!("drives/{}/{}", self.held.dir, conflict.path);
            let yours = match &conflict.copy {
                Some(copy) => format!(
                    "the other side is kept in `drives/{}/{copy}`",
                    self.held.dir
                ),
                None => "the other side was a deletion".to_owned(),
            };
            self.record.notes.push(format!(
                "- `{place}` was changed on both sides and could not be merged: the server's version {} stays under this name, {yours}.",
                conflict.version
            ));
            lines.push(format!(
                "conflict in {place}: the server kept its version {}, {yours}",
                conflict.version
            ));
        }
        lines
    }

    /// What became of a batch: versions recorded, files the server merged read again, the
    /// refused ones listed.
    fn settle(
        &mut self,
        answer: &FilesAnswer,
        sent: &BTreeMap<String, Option<u64>>,
    ) -> Result<(), WatchError> {
        for outcome in &answer.results {
            let path = &outcome.path;
            let Some(sent_digest) = sent.get(path).copied() else {
                continue;
            };
            let unchanged = self.local(path) == sent_digest;
            match &outcome.result {
                FileResult::Applied { version } | FileResult::Unchanged { version } => {
                    self.record.files.insert(
                        path.clone(),
                        Known {
                            version: *version,
                            digest: sent_digest,
                        },
                    );
                }
                FileResult::Merged { version } | FileResult::Conflict { version, .. } => {
                    // Written again since: the next change merges against what the
                    // watcher knew, not against a version it has not read.
                    if unchanged {
                        self.record.files.insert(
                            path.clone(),
                            Known {
                                version: *version,
                                digest: sent_digest,
                            },
                        );
                        self.refetch.insert(path.clone());
                    }
                }
                FileResult::Refused { reason } => {
                    self.refused
                        .insert(path.clone(), (sent_digest, reason.clone()));
                }
            }
        }
        Ok(())
    }

    fn refused_lines(&self) -> Vec<String> {
        self.refused
            .iter()
            .filter(|(path, (refused, _))| {
                self.seen
                    .get(*path)
                    .is_some_and(|seen| seen.digest == *refused)
            })
            .map(|(path, (_, reason))| {
                format!(
                    "- `drives/{}/{path}` was refused and is not sent: {reason}.",
                    self.held.dir
                )
            })
            .collect()
    }
}

#[expect(
    clippy::permissions_set_readonly_false,
    reason = "the file is the watcher's own, sealed by `seal`; it must be replaceable on Windows"
)]
fn make_writable(file: &Path) {
    if let Ok(meta) = std::fs::metadata(file) {
        let mut permissions = meta.permissions();
        permissions.set_readonly(false);
        std::fs::set_permissions(file, permissions).ok();
    }
}

fn seal(file: &Path) {
    if let Ok(meta) = std::fs::metadata(file) {
        let mut permissions = meta.permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(file, permissions).ok();
    }
}

/// Removes the empty folders from `at` up to, not including, `root`.
fn prune(root: &Path, mut at: Option<&Path>) {
    while let Some(dir) = at {
        if dir == root || std::fs::remove_dir(dir).is_err() {
            return;
        }
        at = dir.parent();
    }
}

/// Reads what a delta could not carry, a file over a page, the way a load does, and takes
/// it into the folder.
fn catch_up<L: Link>(
    link: &mut L,
    folder: &mut Folder,
    session: SessionId,
    role: Role,
) -> Result<(), WatchError> {
    if !folder.reload {
        return Ok(());
    }
    let load = link.load(folder.held.drive, session, role, folder.record.since)?;
    let files = load
        .files
        .into_iter()
        .map(|(path, file)| (path, file.version, file.content));
    if folder.apply_files(files)? {
        folder.record.since = Some(load.sync_id);
    }
    folder.reload = false;
    folder.save_record()
}

/// The watcher of a session: every drive it may read, one link to the server.
pub struct Watcher<L: Link> {
    link: L,
    folders: Vec<Folder>,
    root: PathBuf,
    session: SessionId,
    role: Role,
    quiet: Duration,
    online: bool,
    retry_at: Option<Instant>,
    said: Option<String>,
    written: String,
}

impl<L: Link> Watcher<L> {
    /// A watcher of `drives` under `root` (`.minifactory/`). It reads what is on disk and
    /// the record of the last run; it does not reach the server before [`Self::attach`] or
    /// [`Self::step`].
    pub fn new(
        link: L,
        root: &Path,
        session: SessionId,
        role: Role,
        drives: Vec<Held>,
        quiet: Duration,
    ) -> Result<Self, WatchError> {
        let folders = drives
            .into_iter()
            .map(|held| Folder::open(root, held))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            link,
            folders,
            root: root.to_path_buf(),
            session,
            role,
            quiet,
            online: false,
            retry_at: None,
            said: None,
            written: String::new(),
        })
    }

    /// The files not yet sent or refused, as paths under `drives/`, after a fresh look at
    /// the disk.
    pub fn unsynced(&mut self, now: Instant) -> Vec<String> {
        self.listed(now, Folder::unsent)
    }

    /// The conflict copies still on disk, as paths under `drives/`.
    pub fn conflicts(&mut self, now: Instant) -> Vec<String> {
        self.listed(now, Folder::conflict_copies)
    }

    fn listed(&mut self, now: Instant, of: fn(&Folder) -> Vec<String>) -> Vec<String> {
        let mut listed = Vec::new();
        for folder in &mut self.folders {
            folder.scan(now);
            listed.extend(
                of(folder)
                    .into_iter()
                    .map(|path| format!("drives/{}/{path}", folder.held.dir)),
            );
        }
        listed
    }

    /// Passes until nothing waits to be sent or `patience` runs out, treating every
    /// change as quiet: the agent is done writing.
    pub fn flush(
        &mut self,
        patience: Duration,
        log: &mut dyn FnMut(&str),
    ) -> Result<(), WatchError> {
        let started = Instant::now();
        loop {
            // Looked at first, so a file seen now has its change dated now and the later
            // pass finds it quiet.
            let now = Instant::now();
            self.unsynced(now);
            let later = now + self.quiet;
            self.step(later, log)?;
            if self.unsynced(later).is_empty() || started.elapsed() >= patience {
                return Ok(());
            }
            std::thread::sleep(PASS);
        }
    }

    #[cfg(test)]
    pub fn link_mut(&mut self) -> &mut L {
        &mut self.link
    }

    /// Loads every drive from the server and makes the session a holder of each, so what
    /// others change reaches it. Files with unsent changes are kept as they are.
    pub fn attach(&mut self, log: &mut dyn FnMut(&str)) -> Result<(), WatchError> {
        let mut out_of_reach = Vec::new();
        for folder in &mut self.folders {
            folder.scan(Instant::now());
            let load = match self.link.load(
                folder.held.drive,
                self.session,
                self.role,
                folder.record.since,
            ) {
                Ok(load) => load,
                // A job's token reaches the drives of its own mission only: another drive
                // the role may read is not this session's to keep, and must not hold back
                // the ones that are.
                Err(LoadError::Page {
                    cause: ClientError::Refused(Refusal::Forbidden { message }),
                    ..
                }) => {
                    log(&format!(
                        "drives/{} is not kept: {message}",
                        folder.held.dir
                    ));
                    out_of_reach.push(folder.held.drive);
                    continue;
                }
                Err(err) => return Err(err.into()),
            };
            let files = load
                .files
                .into_iter()
                .map(|(path, file)| (path, file.version, file.content));
            let taken = folder.apply_files(files)?;
            if taken {
                folder.record.since = Some(load.sync_id);
            }
            for line in folder.note_conflicts(&load.conflicts) {
                log(&line);
            }
            // What changed while the pages were read, and the hold that announces the
            // changes of others to this connection.
            let hold = FilesBatch {
                batch: format!(
                    "{}-{}-hold-{:x}",
                    self.session,
                    folder.held.drive,
                    SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .map_or(0, |since| since.as_nanos())
                ),
                drive: folder.held.drive,
                session: self.session,
                actor: self.role,
                since: folder.record.since,
                changes: Vec::new(),
            };
            let answer = self.link.exchange(&hold)?;
            for line in folder.apply_delta(&answer.delta)? {
                log(&line);
            }
            catch_up(&mut self.link, folder, self.session, self.role)?;
            folder.save_record()?;
        }
        self.folders
            .retain(|folder| !out_of_reach.contains(&folder.held.drive));
        self.online = true;
        self.write_conflicts()
    }

    /// One pass: look at the files, send what has been quiet, take what others changed.
    /// A server that cannot be reached is not an error: the changes wait.
    pub fn step(&mut self, now: Instant, log: &mut dyn FnMut(&str)) -> Result<(), WatchError> {
        for folder in &mut self.folders {
            folder.scan(now);
        }
        if !self.online && self.retry_at.is_none_or(|at| now >= at) {
            match self.attach(log) {
                Ok(()) => self.said = None,
                Err(err @ (WatchError::Link(_) | WatchError::Load(_))) => {
                    self.retry_at = Some(now + RETRY);
                    self.offline(&err, log);
                }
                Err(err @ WatchError::Io(_)) => return Err(err),
            }
        }
        if self.online {
            match self.exchange(now, log) {
                Ok(()) => {}
                Err(err @ (WatchError::Link(_) | WatchError::Load(_))) => {
                    self.online = false;
                    self.retry_at = Some(now + RETRY);
                    self.offline(&err, log);
                }
                Err(err @ WatchError::Io(_)) => return Err(err),
            }
        }
        self.write_conflicts()
    }

    fn offline(&mut self, err: &WatchError, log: &mut dyn FnMut(&str)) {
        let line = format!("drive sync: the server is not reached, changes wait: {err}");
        if self.said.as_deref() != Some(line.as_str()) {
            log(&line);
            self.said = Some(line);
        }
    }

    fn exchange(&mut self, now: Instant, log: &mut dyn FnMut(&str)) -> Result<(), WatchError> {
        for delta in self.link.announced()? {
            if let Some(folder) = self
                .folders
                .iter_mut()
                .find(|folder| folder.held.drive == delta.drive)
            {
                for line in folder.apply_delta(&delta)? {
                    log(&line);
                }
                catch_up(&mut self.link, folder, self.session, self.role)?;
            }
        }
        for folder in &mut self.folders {
            if folder.inflight.is_none() {
                folder.inflight = folder.prepare(now, self.quiet, self.session, self.role);
            }
            let Some(inflight) = folder.inflight.take() else {
                continue;
            };
            let answer = match self.link.exchange(&inflight.batch) {
                Ok(answer) => answer,
                Err(ClientError::Refused(refusal)) => {
                    // The whole batch was refused: sending it again would be refused
                    // again and hold back the rest of the drive. Its files are listed.
                    let reason = refusal.to_string();
                    for (path, sent) in &inflight.sent {
                        folder.refused.insert(path.clone(), (*sent, reason.clone()));
                    }
                    log(&format!(
                        "drive sync: a batch of drives/{} was refused: {reason}",
                        folder.held.dir
                    ));
                    continue;
                }
                Err(err) => {
                    // Sent again as it is, so a batch the server took is written once.
                    folder.inflight = Some(inflight);
                    return Err(err.into());
                }
            };
            folder.settle(&answer, &inflight.sent)?;
            for line in folder.apply_delta(&answer.delta)? {
                log(&line);
            }
            catch_up(&mut self.link, folder, self.session, self.role)?;
            for result in &answer.results {
                if let FileResult::Refused { reason } = &result.result {
                    log(&format!(
                        "drive sync: drives/{}/{} refused: {reason}",
                        folder.held.dir, result.path
                    ));
                }
            }
        }
        // Whether or not a batch went this pass: a file the server merged is read again
        // until it is on disk, or the next change would be based on a version never read.
        for folder in &mut self.folders {
            if folder.refetch.is_empty() {
                continue;
            }
            let load = self
                .link
                .load(folder.held.drive, self.session, self.role, None)?;
            let on_server: BTreeSet<String> = load.files.keys().cloned().collect();
            let files = load
                .files
                .into_iter()
                .map(|(path, file)| (path, file.version, file.content));
            folder.apply_files(files)?;
            // A file the server no longer has is not waited for.
            folder.refetch.retain(|path| on_server.contains(path));
            folder.save_record()?;
        }
        Ok(())
    }

    /// `conflicts.md`: what the agent was told, rewritten when it changes.
    fn write_conflicts(&mut self) -> Result<(), WatchError> {
        let mut lines: Vec<String> = self
            .folders
            .iter()
            .flat_map(|folder| folder.record.notes.clone())
            .collect();
        lines.extend(self.folders.iter().flat_map(Folder::refused_lines));
        if lines.is_empty() {
            return Ok(());
        }
        let text = format!(
            "# Conflicts and refused files\n\nThe server merges what it can. These it could not: both sides were kept, or the file was not taken.\n\n{}\n",
            lines.join("\n")
        );
        if text == self.written {
            return Ok(());
        }
        let file = self.root.join("conflicts.md");
        std::fs::create_dir_all(&self.root).map_err(|err| io_error(&self.root, &err))?;
        std::fs::write(&file, &text).map_err(|err| io_error(&file, &err))?;
        self.written = text;
        Ok(())
    }
}

/// What `finish` asks of the drives: the watcher runs until nothing waits to be sent (or
/// `patience` runs out), then says what is left, as `(unsynced, conflict copies)`.
pub fn left_after_flush(
    store: &crate::state::Store,
    root: &Path,
    session: SessionId,
    role: Role,
    patience: Duration,
) -> Result<(Vec<String>, Vec<String>), WatchError> {
    let mut watcher = open(store, root, session, role, QUIET)?;
    watcher.flush(patience, &mut |line| crate::output::warn_now(line))?;
    let now = Instant::now();
    Ok((watcher.unsynced(now), watcher.conflicts(now)))
}

/// The session a command acts for: the one named, else the one the runner set.
pub fn session_of(named: Option<&str>) -> anyhow::Result<Option<SessionId>> {
    let from_env = std::env::var(crate::run::SESSION_VAR).ok();
    match named.or(from_env.as_deref()) {
        Some(text) => Ok(Some(crate::shown::parse(
            text,
            minifactory_model::EntityKind::Session,
        )?)),
        None => Ok(None),
    }
}

/// The watcher of `session` for the drives `role` may read, on a link of its own.
pub fn open(
    store: &crate::state::Store,
    root: &Path,
    session: SessionId,
    role: Role,
    quiet: Duration,
) -> Result<Watcher<FilesLink>, WatchError> {
    let client = store
        .client()
        .map_err(|err| WatchError::Io(err.to_string()))?;
    let drives: Vec<Drive> = client
        .read_all::<Drive>()?
        .into_iter()
        .map(|entry| entry.snapshot)
        .collect();
    // A job's token writes the drives of its own mission only: the others would be
    // refused on every pass, and a human at a terminal holds them all.
    let mission = if role.is_human() {
        None
    } else {
        match client.read::<Session>(session)? {
            Some(entry) => match entry.snapshot.mission {
                Some(id) => client
                    .read::<MissionSnapshot>(id)?
                    .map(|read| read.snapshot.mission),
                None => None,
            },
            None => None,
        }
    };
    let drives = within(drives, mission.as_ref());
    Watcher::new(
        client.files_link(),
        root,
        session,
        role,
        held_by(&drives, role),
        quiet,
    )
}

/// The drives `mission` holds; all of them when there is no mission to hold them for.
pub fn within(drives: Vec<Drive>, mission: Option<&Mission>) -> Vec<Drive> {
    let Some(mission) = mission else {
        return drives;
    };
    drives
        .into_iter()
        .filter(|drive| mission.drive == Some(drive.id) || mission.drives.contains(&drive.id))
        .collect()
}

/// What `start` does for the drives: puts each readable one under `drives/`, leaving
/// alone a file the agent changed and has not sent. Returns how many drives it holds.
pub fn load(
    store: &crate::state::Store,
    root: &Path,
    session: SessionId,
    role: Role,
) -> Result<usize, WatchError> {
    let mut watcher = open(store, root, session, role, QUIET)?;
    watcher.attach(&mut |line| crate::output::warn_now(line))?;
    Ok(watcher.folders.len())
}

/// `minifactory drive watch`: keeps the drives in step until the process is stopped.
pub fn run(session: Option<&str>, quiet_ms: Option<u64>) -> anyhow::Result<crate::output::Output> {
    let store = crate::init::open()?;
    let actor = crate::actor::Actor::from_env()?;
    let role = crate::drive::role_of(actor);
    let session = session_of(session)?.ok_or_else(|| {
        crate::failure::Failure::new(
            "cannot watch the drives",
            "no session: pass --session SES-ID, or run it where the runner set MINIFACTORY_SESSION",
            None,
        )
    })?;
    let root = crate::start::worktree_root("cannot watch the drives")?.join(crate::start::FOLDER);
    let quiet = quiet_ms.map_or(QUIET, Duration::from_millis);
    let mut watcher = open(&store, &root, session, role, quiet)?;
    loop {
        watcher.step(Instant::now(), &mut |line| crate::output::warn_now(line))?;
        std::thread::sleep(PASS);
    }
}
