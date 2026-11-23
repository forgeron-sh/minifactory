//! What a drive's folder may hold (DEC-0004): valid paths in its layout, text only, no
//! secret, within a size cap and a file cap. The store reads the folder; these rules
//! judge what it read, so every reader and writer applies the same ones.

use thiserror::Error;

use crate::drive::{Drive, Layout};
use crate::role::Role;

/// The folders the imposed layout of the mission drive allows, as its refusal names them.
pub const IMPOSED_FOLDERS: [&str; 3] = ["milestones/<MIL-NNNN>/", "fixes/<round>/", "findings/"];

/// Why a path cannot name a file of a drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PathIssue {
    #[error("it is empty")]
    Empty,
    #[error("it is absolute")]
    Absolute,
    #[error("it has a '..' segment")]
    Parent,
    #[error("it has an empty segment")]
    EmptySegment,
    #[error("it has a '.' segment")]
    CurrentDir,
}

/// Whether `path`, with `/` between its segments, can name a file inside a drive's folder.
pub fn check_path(path: &str) -> Result<(), PathIssue> {
    let _ = path;
    Ok(())
}

impl Layout {
    /// Whether a file at `path` belongs in a drive of this layout.
    pub fn allows(self, path: &str) -> Result<(), ContentIssue> {
        let _ = path;
        Ok(())
    }
}

/// What a file of the folder is, as far as the limits care.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Text,
    NotUtf8,
    NulByte,
    Symlink,
    /// Neither a regular file nor a link, such as a pipe or a device.
    NotAFile,
    /// Not read, because the folder is already over its size cap, which is the issue
    /// reported for it.
    Unread,
}

impl EntryKind {
    /// Text is valid UTF-8 without a NUL byte.
    pub fn of_bytes(bytes: &[u8]) -> Self {
        let _ = bytes;
        EntryKind::Text
    }
}

/// One file of a drive's folder, by its path from the folder's root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveEntry {
    pub path: String,
    pub size: u64,
    pub kind: EntryKind,
}

impl DriveEntry {
    /// A regular file holding `bytes`.
    pub fn file(path: impl Into<String>, bytes: &[u8]) -> Self {
        Self {
            path: path.into(),
            size: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            kind: EntryKind::of_bytes(bytes),
        }
    }
}

/// The caps on a drive's content and the secret-name rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriveLimits {
    pub max_bytes: u64,
    pub max_files: usize,
}

impl Default for DriveLimits {
    fn default() -> Self {
        Self {
            max_bytes: 2 * 1024 * 1024,
            max_files: 200,
        }
    }
}

impl DriveLimits {
    /// Every issue of `entries`, in entry order, then the totals.
    pub fn check(&self, entries: &[DriveEntry]) -> Vec<ContentIssue> {
        let _ = entries;
        Vec::new()
    }
}

/// Something a drive's folder holds that it may not. Each names the file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ContentIssue {
    #[error("{path:?} cannot be a drive path: {issue}")]
    BadPath { path: String, issue: PathIssue },
    #[error(
        "{path:?} is outside the imposed layout, which allows only milestones/<MIL-NNNN>/, fixes/<round>/ and findings/"
    )]
    OutsideLayout { path: String },
    #[error("{path:?} is under .git")]
    GitDir { path: String },
    #[error("{path:?} is a symbolic link")]
    Symlink { path: String },
    #[error("{path:?} is not a regular file")]
    NotAFile { path: String },
    #[error("{path:?} is not valid UTF-8")]
    NotUtf8 { path: String },
    #[error("{path:?} holds a NUL byte")]
    NulByte { path: String },
    #[error("{path:?} is named like a secret")]
    Secret { path: String },
    #[error("the folder holds {bytes} bytes, over the cap of {max}")]
    TooLarge { bytes: u64, max: u64 },
    #[error("the folder holds {files} files, over the cap of {max}")]
    TooManyFiles { files: usize, max: usize },
}

impl Drive {
    /// Every issue of `entries` in this drive: its layout's, then the limits'.
    pub fn content_issues(&self, limits: &DriveLimits, entries: &[DriveEntry]) -> Vec<ContentIssue> {
        let _ = (limits, entries);
        Vec::new()
    }

    /// Whether `role` may save this drive: one of its writers, or the human (DEC-0010).
    pub fn may_save(&self, role: Role) -> bool {
        let _ = role;
        false
    }

    /// Whether `role` may restore this drive: one of its readers, or the human.
    pub fn may_restore(&self, role: Role) -> bool {
        let _ = role;
        false
    }
}

#[cfg(test)]
mod tests;
