//! A drive's content (DEC-0004): a chain of commits on its content ref, one per save,
//! whose tree is the drive's folder. The entity ref keeps the drive's definition, so
//! listing drives never reads a folder, and a folder that cannot be read never stops a
//! board (NB-0021).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use gix::ObjectId;
use gix::object::Kind;
use gix::objs::tree::EntryKind as TreeKind;
use minifactory_model::{
    BoundState, Drive, DriveEntry, DriveEvent, DriveId, DriveLimits, EntryKind, Initiative,
    InitiativeEvent, InitiativeId, MissionId, MissionSnapshot, MissionState, Readers, Role, Scope,
    Session, Snapshot, Timestamp,
};

use crate::layout::{self, Named};
use crate::transport::Flagged;
use crate::write::{Move, role_in_last_paragraph};
use crate::{Head, Store, StoreError};
use minifactory_model::stored::{Record, Stored};

/// The directory git keeps its own files in: a drive holding one is refused, so it is
/// listed as one entry and never walked.
const GIT_DIR: &str = ".git";

/// How much a drive's content holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriveSize {
    pub files: usize,
    pub bytes: u64,
}

/// What a save did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Saved {
    /// The content ref's head after the save.
    pub head: Head,
    /// Whether a commit was written: a folder equal to the head's tree writes none.
    pub written: bool,
    pub size: DriveSize,
}

/// The trailer of a save commit that names the role that saved it.
const SAVED_BY: &str = "Saved-by: ";

/// The role a save commit's message names (DEC-0032: `Saved-by:`).
fn saved_by(raw: &str) -> Option<Role> {
    role_in_last_paragraph(raw, SAVED_BY)
}

/// One save of a drive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveSave {
    pub head: Head,
    pub at: Timestamp,
    pub message: String,
    /// The role that saved it; `None` for a save written before the store recorded it.
    pub role: Option<Role>,
}

/// What a folder holds that a head's tree does not, by path, each list sorted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub removed: Vec<String>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.modified.is_empty() && self.removed.is_empty()
    }
}

/// One file of a folder or of a tree: how the limits see it, and its bytes when it is
/// a regular file that was read.
struct File {
    entry: DriveEntry,
    bytes: Option<Vec<u8>>,
}

/// What a walk of a folder finds at one path, before any file is read.
enum Found {
    File(PathBuf, u64),
    Link(PathBuf),
    /// A `.git` directory, or anything that is neither a file, a link nor a directory.
    Other(EntryKind),
}

fn folder_error(path: &Path, reason: impl ToString) -> StoreError {
    StoreError::DriveFolder {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    }
}

/// Every path under `dir`, named from the folder's root with `/`, in name order.
fn walk(dir: &Path, prefix: &str, found: &mut Vec<(String, Found)>) -> Result<(), StoreError> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|err| folder_error(dir, err))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()
        .map_err(|err| folder_error(dir, err))?;
    entries.sort();
    for path in entries {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| folder_error(&path, "its name is not UTF-8"))?;
        let relative = if prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{prefix}/{name}")
        };
        let metadata = std::fs::symlink_metadata(&path).map_err(|err| folder_error(&path, err))?;
        if metadata.is_symlink() {
            found.push((relative, Found::Link(path)));
        } else if metadata.is_dir() && name.eq_ignore_ascii_case(GIT_DIR) {
            // Text, so the issue it gets is the one about git's directory.
            found.push((relative, Found::Other(EntryKind::Text)));
        } else if metadata.is_dir() {
            walk(&path, &relative, found)?;
        } else if metadata.is_file() {
            found.push((relative, Found::File(path, metadata.len())));
        } else {
            found.push((relative, Found::Other(EntryKind::NotAFile)));
        }
    }
    Ok(())
}

/// Reads the folder for a save. Its files are read only when their sizes fit the
/// drive's cap, so a folder holding a huge file is refused for its size without reading
/// it.
fn read_folder(folder: &Path, limits: &DriveLimits) -> Result<Vec<File>, StoreError> {
    // Not following a link: the folder is what the drive holds, not what it points at.
    let metadata = std::fs::symlink_metadata(folder).map_err(|err| folder_error(folder, err))?;
    if metadata.is_symlink() {
        return Err(folder_error(folder, "it is a symbolic link"));
    }
    if !metadata.is_dir() {
        return Err(folder_error(folder, "it is not a folder"));
    }
    let mut found = Vec::new();
    walk(folder, "", &mut found)?;
    let total: u64 = found
        .iter()
        .map(|(_, found)| match found {
            Found::File(_, size) => *size,
            Found::Link(_) | Found::Other(_) => 0,
        })
        .fold(0, u64::saturating_add);
    let read = total <= limits.max_bytes;
    found
        .into_iter()
        .map(|(path, found)| {
            Ok(match found {
                Found::File(file, _) if read => {
                    let bytes = std::fs::read(&file).map_err(|err| folder_error(&file, err))?;
                    File {
                        entry: DriveEntry::file(path, &bytes),
                        bytes: Some(bytes),
                    }
                }
                Found::File(_, size) => File {
                    entry: DriveEntry {
                        path,
                        size,
                        kind: EntryKind::Unread,
                    },
                    bytes: None,
                },
                Found::Link(link) => {
                    // Read for `status`, which compares a link by the path it holds.
                    let target =
                        std::fs::read_link(&link).map_err(|err| folder_error(&link, err))?;
                    File {
                        entry: DriveEntry {
                            path,
                            size: 0,
                            kind: EntryKind::Symlink,
                        },
                        bytes: Some(target.to_string_lossy().into_owned().into_bytes()),
                    }
                }
                Found::Other(kind) => File {
                    entry: DriveEntry {
                        path,
                        size: 0,
                        kind,
                    },
                    bytes: None,
                },
            })
        })
        .collect()
}

fn size_of(files: &[File]) -> DriveSize {
    DriveSize {
        files: files.len(),
        bytes: files
            .iter()
            .map(|file| file.entry.size)
            .fold(0, u64::saturating_add),
    }
}

/// The rule a refused role did not meet, for the one-line error.
fn writers_rule(drive: &Drive) -> String {
    if drive.writers.is_empty() {
        "it has no writer".to_owned()
    } else {
        format!("its writers are {}", roles(&drive.writers))
    }
}

fn readers_rule(drive: &Drive) -> String {
    match &drive.readers {
        Readers::Everyone => "everyone reads it".to_owned(),
        Readers::Only(only) if only.is_empty() => "it has no reader".to_owned(),
        Readers::Only(only) => format!("its readers are {}", roles(only)),
    }
}

/// Refuses a drive whose content was cleaned (DEC-0014).
const fn not_cleaned(id: DriveId, drive: &Drive) -> Result<(), StoreError> {
    match drive.cleaned {
        Some(at) => Err(StoreError::DriveCleaned { drive: id, at }),
        None => Ok(()),
    }
}

fn roles(roles: &[Role]) -> String {
    roles
        .iter()
        .map(|role| role.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// A folder of a nested tree being built from a folder's files.
#[derive(Default)]
struct Dir {
    files: BTreeMap<String, ObjectId>,
    dirs: BTreeMap<String, Dir>,
}

impl Dir {
    fn insert(&mut self, path: &str, blob: ObjectId) {
        match path.split_once('/') {
            None => {
                self.files.insert(path.to_owned(), blob);
            }
            Some((first, rest)) => self
                .dirs
                .entry(first.to_owned())
                .or_default()
                .insert(rest, blob),
        }
    }
}

/// Makes every directory under `path`, and `path` itself, writable by its owner again,
/// so a read-only restore can be replaced.
pub(crate) fn make_writable(path: &Path) -> Result<(), StoreError> {
    let metadata = std::fs::symlink_metadata(path).map_err(|err| folder_error(path, err))?;
    if !metadata.is_dir() {
        return Ok(());
    }
    let mut permissions = metadata.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        permissions.set_mode(permissions.mode() | 0o700);
    }
    #[cfg(not(unix))]
    permissions.set_readonly(false);
    std::fs::set_permissions(path, permissions).map_err(|err| folder_error(path, err))?;
    for entry in std::fs::read_dir(path).map_err(|err| folder_error(path, err))? {
        let entry = entry.map_err(|err| folder_error(path, err))?;
        make_writable(&entry.path())?;
    }
    Ok(())
}

/// Takes write permission away from everything under `path`, children before their
/// directory, since a read-only directory takes no new file.
fn make_read_only(path: &Path) -> Result<(), StoreError> {
    let metadata = std::fs::symlink_metadata(path).map_err(|err| folder_error(path, err))?;
    if metadata.is_dir() {
        for entry in std::fs::read_dir(path).map_err(|err| folder_error(path, err))? {
            let entry = entry.map_err(|err| folder_error(path, err))?;
            make_read_only(&entry.path())?;
        }
    }
    let mut permissions = metadata.permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(path, permissions).map_err(|err| folder_error(path, err))
}

/// Gives the folder of a drive the access of the role that is about to use it: nothing
/// under it writable when `read_only`, owner-writable everywhere otherwise. Content and
/// markers are untouched, so changes never saved stay there. A session does not restore
/// its drive, so the access the session before it left (a reader's restore is read-only)
/// would otherwise stay.
pub fn fit_folder(folder: &Path, read_only: bool) -> Result<(), StoreError> {
    if read_only {
        make_read_only(folder)
    } else {
        make_owner_writable(folder)
    }
}

/// [`make_writable`] for files too, which a restore replaces but a writer edits in place.
fn make_owner_writable(path: &Path) -> Result<(), StoreError> {
    let metadata = std::fs::symlink_metadata(path).map_err(|err| folder_error(path, err))?;
    let mut permissions = metadata.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let owner = if metadata.is_dir() { 0o700 } else { 0o600 };
        permissions.set_mode(permissions.mode() | owner);
    }
    #[cfg(not(unix))]
    permissions.set_readonly(false);
    if !metadata.file_type().is_symlink() {
        std::fs::set_permissions(path, permissions).map_err(|err| folder_error(path, err))?;
    }
    if metadata.is_dir() {
        for entry in std::fs::read_dir(path).map_err(|err| folder_error(path, err))? {
            let entry = entry.map_err(|err| folder_error(path, err))?;
            make_owner_writable(&entry.path())?;
        }
    }
    Ok(())
}

/// Removes whatever is at `path`, a read-only folder included.
fn remove(path: &Path) -> Result<(), StoreError> {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return Ok(());
    };
    if metadata.is_dir() {
        make_writable(path)?;
        std::fs::remove_dir_all(path).map_err(|err| folder_error(path, err))
    } else {
        std::fs::remove_file(path).map_err(|err| folder_error(path, err))
    }
}

/// A drive's history, walked once, and the files of any of its saves.
pub struct DriveRead<'a> {
    store: &'a Store,
    drive: Drive,
    history: Vec<DriveSave>,
}

impl DriveRead<'_> {
    /// What [`Store::drive_history`] returns.
    pub fn history(&self) -> &[DriveSave] {
        &self.history
    }

    /// What [`Store::drive_save_files`] returns for `save`.
    pub fn files(&self, save: usize) -> Result<Vec<(String, Vec<u8>)>, StoreError> {
        self.store.save_files(&self.drive, &self.history, save)
    }
}

/// A drive and what cleaning it gave: the head its content ref held, or why not.
type CleanOutcome = (DriveId, Result<Option<Head>, StoreError>);

impl Store {
    /// Creates a mission and its own drive in one ref transaction: both refs exist, or
    /// neither does. The mission must name the drive as its own.
    pub fn create_mission_with_drive(
        &self,
        mission: &minifactory_model::Mission,
        drive: &Drive,
        actor: Role,
    ) -> Result<(Head, Head), StoreError> {
        let _held = self.lock()?;
        self.create_mission_with_drive_held(mission, drive, actor)
    }

    pub(crate) fn create_mission_with_drive_held(
        &self,
        mission: &minifactory_model::Mission,
        drive: &Drive,
        actor: Role,
    ) -> Result<(Head, Head), StoreError> {
        let mission_ref = layout::ref_of(mission.id);
        if mission.drive != Some(drive.id) {
            return Err(StoreError::WrongRecord {
                reference: mission_ref,
                reason: "the mission does not name the drive created with it as its own",
            });
        }
        // The drive every mission has is the one `Drive::for_mission` makes, uncleaned.
        if *drive != Drive::for_mission(drive.id, mission.id) {
            return Err(StoreError::WrongRecord {
                reference: layout::ref_of(drive.id),
                reason: "the drive created with a mission is the one Drive::for_mission makes for it",
            });
        }
        self.check_allocated(mission.id)?;
        self.check_allocated(drive.id)?;
        let mission_snapshot = MissionSnapshot::create(mission.clone());
        let drive_snapshot = Drive::create(drive.clone());
        for (reference, checked) in [
            (&mission_ref, mission_snapshot.validate()),
            (&layout::ref_of(drive.id), drive_snapshot.validate()),
        ] {
            checked.map_err(|issue| StoreError::Invalid {
                reference: reference.clone(),
                issue,
            })?;
        }
        let mission_head = self.write_record::<MissionSnapshot>(
            mission.id,
            None,
            &Record::Created(mission.clone()),
            &mission_snapshot,
            actor,
        )?;
        let drive_head = self.write_record::<Drive>(
            drive.id,
            None,
            &Record::Created(drive.clone()),
            &drive_snapshot,
            actor,
        )?;
        self.transact(&[
            Move {
                reference: mission_ref,
                expected: None,
                new: mission_head,
            },
            Move {
                reference: layout::ref_of(drive.id),
                expected: None,
                new: drive_head,
            },
        ])?;
        Ok((mission_head, drive_head))
    }

    /// The drive of scope `initiative` that names `id`: the lowest identifier when
    /// several do, a cleaned one included. Two clones can each create one before a
    /// sync, so there may be several.
    pub fn initiative_drive(&self, id: InitiativeId) -> Result<Option<DriveId>, StoreError> {
        let mut found: Option<DriveId> = None;
        for drive in self.list::<DriveId>()?.ids {
            let Some(entry) = self.read::<Drive>(drive)? else {
                continue;
            };
            let snapshot = entry.snapshot;
            if snapshot.scope == Scope::Initiative
                && snapshot.initiative == Some(id)
                && found.is_none_or(|lowest| drive < lowest)
            {
                found = Some(drive);
            }
        }
        Ok(found)
    }

    /// Creates a session and its own drive in one ref transaction: both refs exist, or
    /// neither does (DEC-0052). The drive must be the one [`Drive::for_session`] makes
    /// for the session, named after it. Both identifiers must have been allocated, and a
    /// ref that already exists makes the whole transaction fail.
    pub(crate) fn create_session_with_drive_held(
        &self,
        session: &Session,
        drive: &Drive,
        actor: Role,
    ) -> Result<(Head, Head), StoreError> {
        if *drive != Drive::for_session(drive.id, session.id.to_string(), session.id, session.role)
        {
            return Err(StoreError::WrongRecord {
                reference: layout::ref_of(drive.id),
                reason: "the drive created with a session is the one Drive::for_session makes for it",
            });
        }
        let created = self.prepare_append::<Session>(
            session.id,
            None,
            &Record::Created(session.clone()),
            actor,
        )?;
        let own =
            self.prepare_append::<Drive>(drive.id, None, &Record::Created(drive.clone()), actor)?;
        let heads = (created.new, own.new);
        self.transact(&[created, own])?;
        Ok(heads)
    }

    /// The drive of scope `project` with the lowest identifier, whatever its name: a
    /// ref stored as `shared` reads as `project`. Two clones can each create one before
    /// a sync, so there may be several. A drive ref that cannot be read is an error:
    /// with it unread, the lowest could be a wrong answer.
    pub fn project_drive(&self) -> Result<Option<DriveId>, StoreError> {
        let mut found: Option<DriveId> = None;
        for drive in self.list::<DriveId>()?.ids {
            let Some(entry) = self.read::<Drive>(drive)? else {
                continue;
            };
            if entry.snapshot.scope == Scope::Project && found.is_none_or(|lowest| drive < lowest) {
                found = Some(drive);
            }
        }
        Ok(found)
    }

    /// The drives of scope `session` whose session belongs to `mission`, in identifier
    /// order, a cleaned one included. A drive whose session is missing or cannot be read
    /// is left out: it names nothing of this mission that can be told.
    pub fn session_drives(&self, mission: MissionId) -> Result<Vec<DriveId>, StoreError> {
        let mut found = Vec::new();
        for drive in self.list::<DriveId>()?.ids {
            let Some(entry) = self.read::<Drive>(drive)? else {
                continue;
            };
            let snapshot = entry.snapshot;
            if snapshot.scope != Scope::Session {
                continue;
            }
            let Some(session) = snapshot.session else {
                continue;
            };
            if let Ok(Some(read)) = self.read::<Session>(session)
                && read.snapshot.mission == Some(mission)
            {
                found.push(drive);
            }
        }
        found.sort();
        Ok(found)
    }

    /// Appends `Activated` to initiative `id` at `head` and, with `drive`, creates the
    /// initiative's drive, in one ref transaction: both refs move or neither does
    /// (DEC-0048). The drive must be the one [`Drive::for_initiative`] makes.
    pub(crate) fn activate_initiative_held(
        &self,
        id: InitiativeId,
        head: Head,
        drive: Option<&Drive>,
        actor: Role,
    ) -> Result<(Head, Option<Head>), StoreError> {
        if let Some(drive) = drive
            && *drive != Drive::for_initiative(drive.id, id)
        {
            return Err(StoreError::WrongRecord {
                reference: layout::ref_of(drive.id),
                reason: "the drive created with an initiative is the one Drive::for_initiative makes for it",
            });
        }
        let event = Record::Event(InitiativeEvent::Activated { initiative: id });
        let activation = self.prepare_append::<Initiative>(id, Some(head), &event, actor)?;
        let activated = activation.new;
        let mut moves = vec![activation];
        let mut created = None;
        if let Some(drive) = drive {
            let step = self.prepare_append::<Drive>(
                drive.id,
                None,
                &Record::Created(drive.clone()),
                actor,
            )?;
            created = Some(step.new);
            moves.push(step);
        }
        self.transact(&moves)?;
        Ok((activated, created))
    }

    /// The head of a drive's content ref, or `None` when it was never saved.
    pub fn drive_head(&self, id: DriveId) -> Result<Option<Head>, StoreError> {
        self.head_of(&layout::content_ref(id))
    }

    /// The tree of a content commit, refusing anything that is not a commit.
    fn content_tree(&self, reference: &str, head: Head) -> Result<ObjectId, StoreError> {
        let object = self
            .repo
            .find_object(head.0)
            .map_err(StoreError::git("cannot read an object"))?;
        if object.kind != Kind::Commit {
            return Err(StoreError::corrupt(
                reference,
                format!("{head} is not a commit"),
            ));
        }
        let commit = object
            .try_into_commit()
            .map_err(|err| StoreError::corrupt(reference, err.to_string()))?;
        commit
            .tree_id()
            .map(gix::Id::detach)
            .map_err(|err| StoreError::corrupt(reference, err.to_string()))
    }

    /// Every file of `tree`, named from its root, with what the limits see and its blob.
    fn tree_files(
        &self,
        reference: &str,
        tree: ObjectId,
        prefix: &str,
        files: &mut Vec<(DriveEntry, Option<ObjectId>)>,
    ) -> Result<(), StoreError> {
        let tree = self
            .repo
            .find_tree(tree)
            .map_err(|err| StoreError::corrupt(reference, err.to_string()))?;
        let decoded = tree
            .decode()
            .map_err(|err| StoreError::corrupt(reference, err.to_string()))?;
        let entries: Vec<(String, TreeKind, ObjectId)> = decoded
            .entries
            .iter()
            .map(|entry| {
                let name = std::str::from_utf8(entry.filename)
                    .ok()
                    .filter(|name| !name.contains('/') && !name.contains('\0'))
                    .ok_or_else(|| {
                        StoreError::corrupt(
                            reference,
                            format!("holds a file named {:?}", entry.filename),
                        )
                    })?;
                Ok((name.to_owned(), entry.mode.kind(), entry.oid.to_owned()))
            })
            .collect::<Result<_, StoreError>>()?;
        for (name, kind, oid) in entries {
            let path = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            let entry = |kind| DriveEntry {
                path: path.clone(),
                size: 0,
                kind,
            };
            match kind {
                TreeKind::Tree => self.tree_files(reference, oid, &path, files)?,
                TreeKind::Blob | TreeKind::BlobExecutable => {
                    let blob = self
                        .repo
                        .find_object(oid)
                        .map_err(|err| StoreError::corrupt(reference, err.to_string()))?;
                    files.push((DriveEntry::file(path, &blob.data), Some(oid)));
                }
                TreeKind::Link => files.push((entry(EntryKind::Symlink), None)),
                TreeKind::Commit => files.push((entry(EntryKind::NotAFile), None)),
            }
        }
        Ok(())
    }

    /// The files of the content commit `head` of drive `drive`, refused when one of
    /// them breaks the drive's rules, its own caps included: what a restore would write.
    fn checked_files(
        &self,
        drive: &Drive,
        reference: &str,
        head: Head,
    ) -> Result<Vec<(String, ObjectId)>, StoreError> {
        let tree = self.content_tree(reference, head)?;
        let mut files = Vec::new();
        self.tree_files(reference, tree, "", &mut files)?;
        let entries: Vec<DriveEntry> = files.iter().map(|(entry, _)| entry.clone()).collect();
        let issues = drive.content_issues(&entries);
        if !issues.is_empty() {
            return Err(StoreError::DriveContent {
                what: format!("{reference} at {head} cannot be restored"),
                issues,
            });
        }
        files
            .into_iter()
            .map(|(entry, blob)| {
                blob.map(|blob| (entry.path, blob))
                    .ok_or_else(|| StoreError::corrupt(reference, "holds a file that is no blob"))
            })
            .collect()
    }

    /// How many files and bytes the drive's latest save holds; `None` when it was never
    /// saved.
    pub fn drive_size(&self, id: DriveId) -> Result<Option<DriveSize>, StoreError> {
        let reference = layout::content_ref(id);
        let Some(head) = self.head_of(&reference)? else {
            return Ok(None);
        };
        let tree = self.content_tree(&reference, head)?;
        let mut files = Vec::new();
        self.tree_files(&reference, tree, "", &mut files)?;
        Ok(Some(DriveSize {
            files: files.len(),
            bytes: files
                .iter()
                .map(|(entry, _)| entry.size)
                .fold(0, u64::saturating_add),
        }))
    }

    /// The saves of a drive, oldest first; empty when it was never saved.
    pub fn drive_history(&self, id: DriveId) -> Result<Vec<DriveSave>, StoreError> {
        let reference = layout::content_ref(id);
        let prefix = format!("{id}: ");
        let mut saves = Vec::new();
        let mut next = self.head_of(&reference)?;
        while let Some(head) = next {
            self.content_tree(&reference, head)?;
            let commit = self
                .repo
                .find_commit(head.0)
                .map_err(StoreError::git("cannot read a commit"))?;
            let parents: Vec<Head> = commit.parent_ids().map(|id| Head(id.detach())).collect();
            next = match parents.as_slice() {
                [] => None,
                [parent] => Some(*parent),
                [_, _, ..] => {
                    return Err(StoreError::corrupt(
                        &reference,
                        format!("{head} is a merge"),
                    ));
                }
            };
            let raw = String::from_utf8_lossy(commit.message_raw_sloppy()).into_owned();
            let subject = raw.lines().next().unwrap_or_default();
            saves.push(DriveSave {
                head,
                at: self.written_at(head)?,
                message: subject.strip_prefix(&prefix).unwrap_or(subject).to_owned(),
                role: saved_by(&raw),
            });
        }
        saves.reverse();
        Ok(saves)
    }

    /// The drive `id` and its history, read once, for `role`: whoever reads several saves
    /// of a drive asks here, instead of walking the history once for each. Checks, in
    /// this order, that the drive exists, that `role` may read it and that it is not
    /// cleaned, as [`Self::drive_save_files`] does, before anything is read.
    pub fn drive_read(&self, id: DriveId, role: Role) -> Result<DriveRead<'_>, StoreError> {
        let drive = self.readable_drive(id, role)?;
        let history = self.drive_history(id)?;
        Ok(DriveRead {
            store: self,
            drive,
            history,
        })
    }

    /// The drive `id`, once it exists, `role` may read it and it is not cleaned. The
    /// rule is checked before any save number, so a refused role learns nothing of the
    /// saves.
    fn readable_drive(&self, id: DriveId, role: Role) -> Result<Drive, StoreError> {
        let drive = self.drive(id)?;
        if !drive.may_restore(role) {
            return Err(StoreError::DriveRefused {
                drive: id,
                role,
                action: "read",
                rule: readers_rule(&drive),
            });
        }
        not_cleaned(id, &drive)?;
        Ok(drive)
    }

    /// Every file of save number `save` of drive `id`, with its bytes, sorted by path, as
    /// `role` may read them. Saves are numbered from 1 in `drive_history` order, and save
    /// 0 is the content before the first, which holds no file.
    pub fn drive_save_files(
        &self,
        id: DriveId,
        save: usize,
        role: Role,
    ) -> Result<Vec<(String, Vec<u8>)>, StoreError> {
        let drive = self.readable_drive(id, role)?;
        if save == 0 {
            return Ok(Vec::new());
        }
        let history = self.drive_history(id)?;
        self.save_files(&drive, &history, save)
    }

    /// The files of save number `save` (from 1) of `history`; save 0 holds none.
    fn save_files(
        &self,
        drive: &Drive,
        history: &[DriveSave],
        save: usize,
    ) -> Result<Vec<(String, Vec<u8>)>, StoreError> {
        let id = drive.id;
        let Some(index) = save.checked_sub(1) else {
            return Ok(Vec::new());
        };
        let reference = layout::content_ref(id);
        let head = history
            .get(index)
            .ok_or(StoreError::NoSuchSave {
                drive: id,
                save,
                saves: history.len(),
            })?
            .head;
        let mut files = self
            .checked_files(drive, &reference, head)?
            .into_iter()
            .map(|(path, blob)| {
                let object = self
                    .repo
                    .find_object(blob)
                    .map_err(StoreError::git("cannot read a blob"))?;
                Ok((path, object.data.clone()))
            })
            .collect::<Result<Vec<_>, StoreError>>()?;
        files.sort_by(|(a, _), (b, _)| a.cmp(b));
        Ok(files)
    }

    /// Cleans the content of drive `id` at `at` (DEC-0014), under the store-wide lock:
    /// the drive must be one [`Drive::may_clean`] accepts given the missions that own
    /// it. Records `Cleaned` on the drive's ref, then deletes its content ref; from then
    /// on the drive is neither saved, restored nor read. With `remote`, the authority is
    /// fetched first, and the event is pushed there before the content ref is deleted
    /// there and then here; if the authority refuses either, the content ref here is
    /// kept. Returns the head the content ref held, `None` when it was never saved.
    pub fn clean_drive(
        &self,
        id: DriveId,
        at: Timestamp,
        remote: Option<&str>,
        actor: Role,
    ) -> Result<Option<Head>, StoreError> {
        let outcomes = self.clean_drives(&[id], at, remote, actor)?;
        // One id asked, so one outcome comes back; the arm is the safe answer if that
        // ever stops being true.
        match outcomes.into_iter().next() {
            Some((_, outcome)) => outcome,
            None => Err(StoreError::corrupt(
                &layout::ref_of(id),
                "no outcome for a drive asked to be cleaned",
            )),
        }
    }

    /// [`Self::clean_drive`] for each of `ids`, in order, under one hold of the store
    /// lock and, with `remote`, one fetch: another clone's clean cannot land between the
    /// fetch and a drive's pushes. A failed fetch is the outer error. Each drive's
    /// outcome follows; a drive that [`Drive::may_clean`] refuses gives `NotCleanable`
    /// and the next one is tried, but the first outcome that is any other error is the
    /// last, so nothing is cleaned after a failure whose cause may hold for the rest.
    pub fn clean_drives(
        &self,
        ids: &[DriveId],
        at: Timestamp,
        remote: Option<&str>,
        actor: Role,
    ) -> Result<Vec<CleanOutcome>, StoreError> {
        // Nothing to clean, so nothing to fetch.
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let _held = self.lock()?;
        // A clean another clone already sent is seen here, and refused as such.
        if let Some(remote) = remote {
            self.fetch_locked(remote)?;
        }
        let mut outcomes = Vec::new();
        for id in ids {
            let outcome = self.clean_locked(*id, at, remote, actor);
            // Only a refusal to clean lets the next drive be tried; every other error,
            // present or future, stops, which is the safe answer.
            let stop = matches!(&outcome, Err(err) if !matches!(err, StoreError::NotCleanable(_)));
            outcomes.push((*id, outcome));
            if stop {
                break;
            }
        }
        Ok(outcomes)
    }

    /// What a clean does to one drive once the store is locked and fetched.
    fn clean_locked(
        &self,
        id: DriveId,
        at: Timestamp,
        remote: Option<&str>,
        actor: Role,
    ) -> Result<Option<Head>, StoreError> {
        let drive = self.drive(id)?;
        let bound = self.bound_of(&drive)?;
        // A session drive is cleaned only while its session exists; the model cannot tell
        // a steward's drive from one whose session is gone, so the store says so.
        if drive.scope == Scope::Session {
            let exists = match drive.session {
                Some(session) => self.read::<Session>(session)?.is_some(),
                None => false,
            };
            if !exists {
                return Err(minifactory_model::CleanRefusal::NoSession { drive: id }.into());
            }
        }
        drive.may_clean(&self.owners_of(id)?, bound)?;
        let head = self.head(id)?;
        self.append_unchecked::<Drive>(
            id,
            head,
            &Record::Event(DriveEvent::Cleaned { at }),
            actor,
        )?;
        // The event first, then the deletion: a reader that finds the content gone can
        // always read why.
        let reference = layout::content_ref(id);
        let content = self.head_of(&reference)?;
        if let Some(remote) = remote {
            self.push_clean(remote, id)?;
        }
        if let Some(content) = content {
            self.delete_refs(&[(reference, content)])?;
        }
        Ok(content)
    }

    /// What the initiative or session a drive names is in, read under the lock a clean
    /// holds. `None` when it names none or what it names does not exist; one that cannot
    /// be read stops the clean, as an unreadable mission does.
    fn bound_of(&self, drive: &Drive) -> Result<BoundState, StoreError> {
        match (drive.scope, drive.initiative, drive.session) {
            (Scope::Initiative, Some(initiative), _) => Ok(self
                .read::<Initiative>(initiative)?
                .map_or(BoundState::None, |entry| {
                    BoundState::Initiative(entry.snapshot.status)
                })),
            (Scope::Session, _, Some(session)) => {
                let Some(entry) = self.read::<Session>(session)? else {
                    return Ok(BoundState::None);
                };
                // The steward's session is bound to the project, not to a mission: its drive
                // reads as bound to nothing, and the clean of it is the human's (DEC-0052).
                let Some(mission) = entry.snapshot.mission else {
                    return Ok(BoundState::None);
                };
                Ok(self
                    .read::<MissionSnapshot>(mission)?
                    .map_or(BoundState::None, |entry| {
                        BoundState::Session(mission, entry.snapshot.state)
                    }))
            }
            (Scope::Project | Scope::Initiative | Scope::Mission | Scope::Session, _, _) => {
                Ok(BoundState::None)
            }
        }
    }

    /// Every mission that owns drive `id`, as its own drive or one it declares, with its
    /// state. A mission that cannot be read stops the caller: a clean must not decide
    /// without it.
    fn owners_of(&self, id: DriveId) -> Result<Vec<(MissionId, MissionState)>, StoreError> {
        let mut owners = Vec::new();
        for mission in self.list::<MissionId>()?.ids {
            if let Some(entry) = self.read::<MissionSnapshot>(mission)? {
                let definition = &entry.snapshot.mission;
                if definition.drive == Some(id) || definition.drives.contains(&id) {
                    owners.push((mission, entry.snapshot.state));
                }
            }
        }
        Ok(owners)
    }

    /// The drive `id`, or the error that says it does not exist.
    fn drive(&self, id: DriveId) -> Result<Drive, StoreError> {
        self.read::<Drive>(id)?
            .map(|entry| entry.snapshot)
            .ok_or_else(|| StoreError::Missing {
                reference: layout::ref_of(id),
            })
    }

    /// Saves `folder` as the content of drive `id`, as `role`, under the store-wide
    /// lock. The role must be one the drive lets save. `expected` is the head the folder
    /// was restored at (`None`: nothing was restored); a content ref that moved since is
    /// refused with its new head and nothing is written, since a drive has one writer at
    /// a time and nothing is merged (DEC-0004). The folder is then judged by the drive's
    /// layout and limits, every issue named. A folder equal to the head's tree writes no
    /// commit; any other writes one commit, after the head, whose tree is the folder.
    pub fn save_drive(
        &self,
        id: DriveId,
        folder: &Path,
        role: Role,
        expected: Option<Head>,
        message: &str,
    ) -> Result<Saved, StoreError> {
        let _held = self.lock()?;
        self.save_drive_held(id, folder, role, expected, message)
    }

    pub(crate) fn save_drive_held(
        &self,
        id: DriveId,
        folder: &Path,
        role: Role,
        expected: Option<Head>,
        message: &str,
    ) -> Result<Saved, StoreError> {
        let reference = layout::content_ref(id);
        let drive = self.drive(id)?;
        if !drive.may_save(role) {
            return Err(StoreError::DriveRefused {
                drive: id,
                role,
                action: "save",
                rule: writers_rule(&drive),
            });
        }
        not_cleaned(id, &drive)?;
        let actual = self.head_of(&reference)?;
        if actual != expected {
            return Err(StoreError::DriveMoved {
                reference,
                expected,
                actual,
            });
        }
        let files = read_folder(folder, &drive.caps().limits())?;
        let entries: Vec<DriveEntry> = files.iter().map(|file| file.entry.clone()).collect();
        let issues = drive.content_issues(&entries);
        if !issues.is_empty() {
            return Err(StoreError::DriveContent {
                what: format!("cannot save {id} from {}", folder.display()),
                issues,
            });
        }
        let size = size_of(&files);
        let mut root = Dir::default();
        for file in &files {
            let bytes = file
                .bytes
                .as_deref()
                .ok_or_else(|| folder_error(folder, format!("{} was not read", file.entry.path)))?;
            let blob = self
                .repo
                .write_blob(bytes)
                .map_err(StoreError::git("cannot write a blob"))?
                .detach();
            root.insert(&file.entry.path, blob);
        }
        let tree = self.write_dir(&root)?;
        if let Some(head) = actual
            && self.content_tree(&reference, head)? == tree
        {
            return Ok(Saved {
                head,
                written: false,
                size,
            });
        }
        let saved_by = format!("{SAVED_BY}{role}");
        let new =
            self.write_commit_of(actual, &format!("{id}: {message}"), Some(&saved_by), tree)?;
        match self.transact(&[Move {
            reference: reference.clone(),
            expected: actual,
            new,
        }]) {
            Ok(()) => Ok(Saved {
                head: new,
                written: true,
                size,
            }),
            // A writer outside the store moved it between the check and the move.
            Err(StoreError::Conflict { actual, .. }) => Err(StoreError::DriveMoved {
                reference,
                expected,
                actual,
            }),
            Err(err) => Err(err),
        }
    }

    fn write_dir(&self, dir: &Dir) -> Result<ObjectId, StoreError> {
        let mut entries = Vec::new();
        for (name, blob) in &dir.files {
            entries.push(gix::objs::tree::Entry {
                mode: TreeKind::Blob.into(),
                filename: name.as_str().into(),
                oid: *blob,
            });
        }
        for (name, sub) in &dir.dirs {
            entries.push(gix::objs::tree::Entry {
                mode: TreeKind::Tree.into(),
                filename: name.as_str().into(),
                oid: self.write_dir(sub)?,
            });
        }
        entries.sort();
        Ok(self
            .repo
            .write_object(&gix::objs::Tree { entries })
            .map_err(StoreError::git("cannot write a tree"))?
            .detach())
    }

    /// Writes the files of drive `id`'s latest save at `destination`, which then holds
    /// exactly them: what it held before is removed. The role must be one the drive
    /// lets restore. A content ref whose tree breaks the drive's rules is refused before
    /// anything is written, so a restore never writes outside `destination`, a link or
    /// a binary file included. With `read_only`, no file or folder of it is writable.
    /// The files are written next to `destination` first, then moved in place. Returns
    /// the head restored; a drive never saved restores as an empty folder.
    pub fn restore_drive(
        &self,
        id: DriveId,
        destination: &Path,
        role: Role,
        read_only: bool,
    ) -> Result<Option<Head>, StoreError> {
        let reference = layout::content_ref(id);
        let drive = self.drive(id)?;
        if !drive.may_restore(role) {
            return Err(StoreError::DriveRefused {
                drive: id,
                role,
                action: "restore",
                rule: readers_rule(&drive),
            });
        }
        not_cleaned(id, &drive)?;
        let head = self.head_of(&reference)?;
        let files = match head {
            None => Vec::new(),
            Some(head) => self.checked_files(&drive, &reference, head)?,
        };
        let parent = destination
            .parent()
            .ok_or_else(|| folder_error(destination, "it has no parent folder"))?;
        let name = destination
            .file_name()
            .ok_or_else(|| folder_error(destination, "it has no name"))?;
        std::fs::create_dir_all(parent).map_err(|err| folder_error(parent, err))?;
        let staging = parent.join(format!(
            ".{}.restoring-{}",
            name.to_string_lossy(),
            std::process::id()
        ));
        remove(&staging)?;
        let written = self
            .write_files(&staging, &files, read_only)
            .and_then(|()| {
                remove(destination)?;
                std::fs::rename(&staging, destination).map_err(|err| folder_error(destination, err))
            });
        match written {
            Ok(()) => Ok(head),
            Err(err) => match remove(&staging) {
                Ok(()) => Err(err),
                Err(cleanup) => Err(folder_error(
                    destination,
                    format!(
                        "{err}, and {} could not be removed: {cleanup}",
                        staging.display()
                    ),
                )),
            },
        }
    }

    fn write_files(
        &self,
        root: &Path,
        files: &[(String, ObjectId)],
        read_only: bool,
    ) -> Result<(), StoreError> {
        std::fs::create_dir(root).map_err(|err| folder_error(root, err))?;
        for (path, blob) in files {
            // Each path was checked by the model: relative, without `..` or an empty
            // segment, so it stays under `root`.
            let target = path
                .split('/')
                .fold(root.to_path_buf(), |dir, part| dir.join(part));
            if let Some(dir) = target.parent() {
                std::fs::create_dir_all(dir).map_err(|err| folder_error(dir, err))?;
            }
            let data = self
                .repo
                .find_object(*blob)
                .map_err(StoreError::git("cannot read a blob"))?
                .data
                .clone();
            std::fs::write(&target, data).map_err(|err| folder_error(&target, err))?;
        }
        if read_only {
            make_read_only(root)?;
        }
        Ok(())
    }

    /// What `folder` holds that differs from the tree of `since`: files added, modified
    /// or removed. `None` compares with nothing saved.
    pub fn drive_changes(&self, folder: &Path, since: Option<Head>) -> Result<Changes, StoreError> {
        let limits = DriveLimits {
            max_bytes: u64::MAX,
            max_files: usize::MAX,
        };
        let mut here = BTreeMap::new();
        for file in read_folder(folder, &limits)? {
            let blob = match &file.bytes {
                Some(bytes) => Some(
                    gix::objs::compute_hash(self.repo.object_hash(), Kind::Blob, bytes)
                        .map_err(|err| folder_error(folder, err))?,
                ),
                None => None,
            };
            here.insert(file.entry.path, blob);
        }
        let mut saved = BTreeMap::new();
        if let Some(head) = since {
            let reference = head.to_string();
            let tree = self.content_tree(&reference, head)?;
            let mut files = Vec::new();
            self.tree_files(&reference, tree, "", &mut files)?;
            for (entry, blob) in files {
                saved.insert(entry.path, blob);
            }
        }
        let mut changes = Changes::default();
        for (path, blob) in &here {
            match saved.get(path) {
                None => changes.added.push(path.clone()),
                Some(old) if old.is_none() || old != blob => changes.modified.push(path.clone()),
                Some(_) => {}
            }
        }
        changes.removed = saved
            .keys()
            .filter(|path| !here.contains_key(*path))
            .cloned()
            .collect();
        Ok(changes)
    }

    /// Why the content commit `head` of drive `id` cannot be restored, if it cannot:
    /// the drive does not exist or cannot be read, or the tree breaks its rules.
    pub(crate) fn content_problem(
        &self,
        id: DriveId,
        head: Head,
    ) -> Result<Option<String>, StoreError> {
        let reference = layout::content_ref(id);
        let drive = match self.read::<Drive>(id) {
            Ok(Some(entry)) => entry.snapshot,
            Ok(None) => return Ok(Some(format!("its drive {id} does not exist"))),
            Err(err) if err.is_about_content() => {
                return Ok(Some(format!("its drive {id} cannot be read: {err}")));
            }
            Err(err) => return Err(err),
        };
        match self.checked_files(&drive, &reference, head) {
            Ok(_) => Ok(None),
            Err(err) if err.is_about_content() => Ok(Some(err.to_string())),
            Err(err) => Err(err),
        }
    }

    /// Every ref under the content folder that cannot be restored, in name order, with
    /// why: a name the layout would not write, a symbolic ref, no commit, no drive, or a
    /// tree that breaks its drive's rules. A good content ref is not listed.
    pub fn verify_contents(&self) -> Result<Vec<Flagged>, StoreError> {
        let prefix = format!("{}{}/", layout::ROOT, layout::CONTENT_FOLDER);
        let platform = self
            .repo
            .references()
            .map_err(StoreError::git("cannot list refs"))?;
        let mut flagged = Vec::new();
        for found in platform
            .prefixed(prefix.as_str())
            .map_err(StoreError::git("cannot list refs"))?
        {
            let found = found.map_err(|err| StoreError::corrupt(&prefix, err.to_string()))?;
            let name = found.name().as_bstr().to_string();
            let reason = match (layout::named(&name), found.target().try_id()) {
                (Some(Named::Content(id)), Some(target)) => {
                    let head = Head(target.to_owned());
                    let object = self
                        .repo
                        .find_object(head.0)
                        .map_err(StoreError::git("cannot read an object"))?;
                    if object.kind == Kind::Commit {
                        self.content_problem(id, head)?
                    } else {
                        Some("it holds no commit".to_owned())
                    }
                }
                (Some(Named::Content(_)), None) => Some("it is a symbolic ref".to_owned()),
                (Some(Named::Entity(_) | Named::Counter(_)) | None, _) => {
                    Some("its name is not one the store writes".to_owned())
                }
            };
            if let Some(reason) = reason {
                flagged.push(Flagged {
                    reference: name,
                    reason,
                });
            }
        }
        flagged.sort_by(|a, b| a.reference.cmp(&b.reference));
        Ok(flagged)
    }
}
