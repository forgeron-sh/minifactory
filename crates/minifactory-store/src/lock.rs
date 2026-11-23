//! The store-wide lock. A group is all or none for writers, but the files backend renames
//! one ref after another, so a reader that takes no lock, `git push` included, can see
//! half of it. Every write of several refs and every send to the authority holds this
//! one lock, so a push never reads a group in the middle of its renames.

use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use gix::lock::Marker;
use gix::lock::acquire::Fail;

use crate::{Store, StoreError};

/// How long a writer waits for a lock held by another writer before reporting it. A
/// lock still there after this was most likely left by a writer that crashed.
pub(crate) const LOCK_WAIT: Duration = Duration::from_secs(10);

/// How often a waiter tries the store-wide lock again.
const POLL: Duration = Duration::from_millis(2);

/// The resource the store-wide lock guards; its lock file adds `.lock`.
const RESOURCE: &str = "minifactory";

/// Held while it lives; the lock file is removed when it is dropped.
pub(crate) struct StoreLock {
    _marker: Marker,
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
    /// would keep missing it.
    pub(crate) fn lock(&self) -> Result<StoreLock, StoreError> {
        let resource = self.repo.common_dir().join(RESOURCE);
        let deadline = Instant::now() + LOCK_WAIT;
        loop {
            match Marker::acquire_to_hold_resource(&resource, Fail::Immediately, None, 0) {
                Ok(marker) => return Ok(StoreLock { _marker: marker }),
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
