//! A drive's content (DEC-0004): a chain of commits on its content ref, one per save,
//! whose tree is the drive's folder.

use std::path::Path;

use minifactory_model::{DriveId, Role, Timestamp};

use crate::transport::Flagged;
use crate::{Head, Store, StoreError};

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

/// One save of a drive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveSave {
    pub head: Head,
    pub at: Timestamp,
    pub message: String,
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

fn todo(id: DriveId) -> StoreError {
    StoreError::Missing {
        reference: crate::layout::content_ref(id),
    }
}

impl Store {
    pub fn drive_head(&self, id: DriveId) -> Result<Option<Head>, StoreError> {
        Err(todo(id))
    }

    pub fn drive_size(&self, id: DriveId) -> Result<Option<DriveSize>, StoreError> {
        Err(todo(id))
    }

    pub fn drive_history(&self, id: DriveId) -> Result<Vec<DriveSave>, StoreError> {
        Err(todo(id))
    }

    pub fn save_drive(
        &self,
        id: DriveId,
        folder: &Path,
        role: Role,
        expected: Option<Head>,
        message: &str,
    ) -> Result<Saved, StoreError> {
        self.save_drive_held(id, folder, role, expected, message)
    }

    pub(crate) fn save_drive_held(
        &self,
        id: DriveId,
        _folder: &Path,
        _role: Role,
        _expected: Option<Head>,
        _message: &str,
    ) -> Result<Saved, StoreError> {
        Err(todo(id))
    }

    pub fn restore_drive(
        &self,
        id: DriveId,
        _destination: &Path,
        _role: Role,
        _read_only: bool,
    ) -> Result<Option<Head>, StoreError> {
        Err(todo(id))
    }

    pub fn drive_changes(
        &self,
        _folder: &Path,
        _since: Option<Head>,
    ) -> Result<Changes, StoreError> {
        Ok(Changes::default())
    }

    pub fn verify_contents(&self) -> Result<Vec<Flagged>, StoreError> {
        Ok(Vec::new())
    }
}
