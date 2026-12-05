//! The store-wide lock. A group is all or none for writers, but the files backend renames
//! one ref after another, so a reader that takes no lock, `git push` included, can see
//! half of it. Every write of several refs and every send to the authority holds this
//! one lock, so a push never reads a group in the middle of its renames.
//!
//! One append on one ref takes no lock (DEC-0034): its compare-and-swap is enough, and a
//! send never sees half of it. `run` writes its heartbeats and its end that way, so a
//! push or a save in progress never holds them up.

use std::cell::Cell;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use gix::lock::Marker;
use gix::lock::acquire::Fail;

use std::path::Path;

use minifactory_model::{DriveId, Group, NumberedId, Role};

use crate::drive::Saved;
use crate::read::BoardRead;
use crate::{Head, Store, StoreError};
use minifactory_model::stored::{RecordOf, Stored};

/// How long a writer waits for a lock held by another writer before reporting it. A
/// lock still there after this was most likely left by a writer that crashed.
pub(crate) const LOCK_WAIT: Duration = Duration::from_secs(10);

/// How often a waiter tries the store-wide lock again.
const POLL: Duration = Duration::from_millis(2);

/// The resource the store-wide lock guards; its lock file adds `.lock`.
const RESOURCE: &str = "minifactory";

/// What a process does when it takes or gives back the store lock, set once by the
/// binary. It stands in for signal handling, which the store does not do: the binary
/// holds its signals while the lock is held (DEC-0053).
static LOCK_HOOK: OnceLock<fn(&Path, bool)> = OnceLock::new();

/// Sets the hook the store calls with the lock file and `true` once this process holds
/// the store lock, and with `false` once that file has been removed, never before. Only
/// the first call counts.
pub fn set_lock_hook(hook: fn(&Path, bool)) {
    LOCK_HOOK.get_or_init(|| hook);
}

fn call_hook(file: &Path, held: bool) {
    if let Some(hook) = LOCK_HOOK.get() {
        hook(file, held);
    }
}

/// Held while it lives; the lock file is removed when it is dropped, and the store that
/// took it no longer holds it.
pub(crate) struct StoreLock<'a> {
    holds_lock: &'a Cell<bool>,
    file: PathBuf,
    // Taken out in `drop`, so the file is gone before the hook hears of the release.
    marker: Option<Marker>,
}

impl Drop for StoreLock<'_> {
    fn drop(&mut self) {
        self.holds_lock.set(false);
        drop(self.marker.take());
        call_hook(&self.file, false);
    }
}

impl Store {
    /// A file that names a lock held on `resource`, in the directory shared by every
    /// worktree, since refs under `refs/minifactory/` are shared too.
    pub(crate) fn lock_file(&self, resource: &str) -> PathBuf {
        self.repo.common_dir().join(format!("{resource}.lock"))
    }

    /// Takes the store-wide lock, waiting for another writer to release it. The wait
    /// polls at a short fixed interval rather than backing off: a writer that pushes in
    /// a loop releases the lock only briefly, and a waiter that sleeps longer and longer
    /// would keep missing it. A store that already holds the lock does not wait for
    /// itself: the caller holds a [`Writer`] or is inside a method that takes the lock,
    /// which is a bug in the caller, so it fails at once.
    pub(crate) fn lock(&self) -> Result<StoreLock<'_>, StoreError> {
        if self.holds_lock.get() {
            return Err(StoreError::Locked {
                file: self.lock_file(RESOURCE),
            });
        }
        let resource = self.repo.common_dir().join(RESOURCE);
        let deadline = Instant::now() + self.lock_wait;
        loop {
            match Marker::acquire_to_hold_resource(&resource, Fail::Immediately, None, 0) {
                Ok(marker) => {
                    self.holds_lock.set(true);
                    let file = self.lock_file(RESOURCE);
                    call_hook(&file, true);
                    return Ok(StoreLock {
                        holds_lock: &self.holds_lock,
                        file,
                        marker: Some(marker),
                    });
                }
                Err(source) if Instant::now() >= deadline => {
                    let file = self.lock_file(RESOURCE);
                    return Err(if file.exists() {
                        StoreError::Locked { file }
                    } else {
                        StoreError::Git {
                            context: "cannot take the store lock",
                            source,
                        }
                    });
                }
                Err(_) => thread::sleep(POLL),
            }
        }
    }
}

/// Writes under the store-wide lock, held from [`Store::writer`] until the value is
/// dropped. A command that reads, decides and writes several refs holds it throughout,
/// so a `sync` never pushes part of what the command writes, and another writer of this
/// repository waits instead of reading what is about to change. While it lives, the
/// `Store` methods that take the lock (`writer`, `write_group`, `save_drive`,
/// `clean_drive`, `create_mission_with_drive`, `fetch`, `push` and `sync`) fail at once
/// with [`StoreError::Locked`] on the same `Store`: the writer's own methods are the ones
/// to call.
pub struct Writer<'a> {
    store: &'a Store,
    _held: StoreLock<'a>,
}

impl Store {
    /// Takes the store-wide lock for a series of writes, waiting for another writer. The
    /// `Store` methods that take the lock fail at once while the returned [`Writer`]
    /// lives; call the writer's own methods instead.
    pub fn writer(&self) -> Result<Writer<'_>, StoreError> {
        Ok(Writer {
            store: self,
            _held: self.lock()?,
        })
    }
}

impl Writer<'_> {
    /// The store, for reads.
    pub const fn store(&self) -> &Store {
        self.store
    }

    /// [`Store::allocate`], under the lock this writer holds.
    pub fn allocate<I: NumberedId>(&self, actor: Role) -> Result<I, StoreError> {
        self.store.allocate::<I>(actor)
    }

    /// [`Store::append`], under the lock this writer holds.
    pub fn append<S: Stored>(
        &self,
        id: S::Id,
        head: Option<Head>,
        record: &RecordOf<S>,
        actor: Role,
    ) -> Result<Head, StoreError> {
        self.store.append::<S>(id, head, record, actor)
    }

    /// [`Store::write_group`], under the lock this writer holds.
    pub fn write_group(
        &self,
        read: &BoardRead,
        group: &Group,
        actor: Role,
    ) -> Result<BoardRead, StoreError> {
        self.store.write_group_held(read, group, actor)
    }

    /// [`Store::create_mission_with_drive`], under the lock this writer holds.
    pub fn create_mission_with_drive(
        &self,
        mission: &minifactory_model::Mission,
        drive: &minifactory_model::Drive,
        actor: Role,
    ) -> Result<(crate::Head, crate::Head), StoreError> {
        self.store
            .create_mission_with_drive_held(mission, drive, actor)
    }

    /// [`Store::create_session_with_drive_held`], under the lock this writer holds.
    pub fn create_session_with_drive(
        &self,
        session: &minifactory_model::Session,
        drive: &minifactory_model::Drive,
        actor: Role,
    ) -> Result<(crate::Head, crate::Head), StoreError> {
        self.store
            .create_session_with_drive_held(session, drive, actor)
    }

    /// Appends `Activated` to initiative `id` at `head` and, with `drive`, creates the
    /// initiative's drive: both refs move in one transaction, or neither does.
    pub fn activate_initiative(
        &self,
        id: minifactory_model::InitiativeId,
        head: crate::Head,
        drive: Option<&minifactory_model::Drive>,
        actor: Role,
    ) -> Result<(crate::Head, Option<crate::Head>), StoreError> {
        self.store.activate_initiative_held(id, head, drive, actor)
    }

    /// [`Store::save_drive`], under the lock this writer holds.
    pub fn save_drive(
        &self,
        id: DriveId,
        folder: &Path,
        role: Role,
        expected: Option<crate::Head>,
        message: &str,
    ) -> Result<Saved, StoreError> {
        self.store
            .save_drive_held(id, folder, role, expected, message)
    }
}
