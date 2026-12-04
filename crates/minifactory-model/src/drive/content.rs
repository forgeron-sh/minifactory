//! What a drive's folder may hold (DEC-0004, DEC-0047): valid paths in its layout, text
//! or PNG, JPEG and WebP images, no secret, within a size cap and a file cap. The store
//! reads the folder; these rules judge what it read, so every reader and writer applies the same ones.

use std::collections::HashMap;

use thiserror::Error;

use crate::drive::{Drive, Layout};
use crate::id::MilestoneId;
use crate::progress::{MAX_FIX_ROUNDS, MAX_MERGE_ROUNDS};
use crate::role::Role;

/// The directory git keeps its own files in. A drive holding one would be a repository
/// inside the working tree, which git refuses to track and restore would trust.
const GIT_DIR: &str = ".git";

/// The folders the imposed layout of the mission drive allows, as its refusal names them.
pub const IMPOSED_FOLDERS: [&str; 3] = [
    "milestones/<MIL-NNNN>/",
    "fixes/<round>/ or fixes/merge-<n>/",
    "findings/",
];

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
    if path.is_empty() {
        return Err(PathIssue::Empty);
    }
    if path.starts_with('/') {
        return Err(PathIssue::Absolute);
    }
    for segment in path.split('/') {
        match segment {
            "" => return Err(PathIssue::EmptySegment),
            "." => return Err(PathIssue::CurrentDir),
            ".." => return Err(PathIssue::Parent),
            _ => {}
        }
    }
    Ok(())
}

/// A round of fix as a folder name: its number as printed, so `01` is no round.
fn is_round(segment: &str) -> bool {
    segment
        .parse::<u8>()
        .is_ok_and(|round| (1..=MAX_FIX_ROUNDS).contains(&round) && round.to_string() == segment)
}

/// A merge round as a folder name, `merge-<n>`: a merge round has no fix round number
/// (its item's round is 0), so its notes cannot go under `fixes/<round>/`.
fn is_merge_round(segment: &str) -> bool {
    segment.strip_prefix("merge-").is_some_and(|number| {
        number.parse::<u8>().is_ok_and(|round| {
            (1..=MAX_MERGE_ROUNDS).contains(&round) && round.to_string() == number
        })
    })
}

/// Whether `segments` lie under one of the mission drive's folders, with at least one
/// file name below it: the folder itself is never a file.
fn in_imposed(segments: &[&str]) -> bool {
    match segments {
        ["milestones", milestone, _, ..] => milestone.parse::<MilestoneId>().is_ok(),
        ["fixes", round, _, ..] => is_round(round) || is_merge_round(round),
        ["findings", _, ..] => true,
        _ => false,
    }
}

impl Layout {
    /// Whether a file at `path` belongs in a drive of this layout.
    pub fn allows(self, path: &str) -> Result<(), ContentIssue> {
        check_path(path).map_err(|issue| ContentIssue::BadPath {
            path: path.to_owned(),
            issue,
        })?;
        match self {
            Layout::Free => Ok(()),
            Layout::Imposed => {
                let segments: Vec<&str> = path.split('/').collect();
                if in_imposed(&segments) {
                    Ok(())
                } else {
                    Err(ContentIssue::OutsideLayout {
                        path: path.to_owned(),
                    })
                }
            }
        }
    }
}

/// The image formats a drive may hold beside text (DEC-0047).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Webp,
}

/// What a file of the folder is, as far as the limits care.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Text,
    /// A PNG, JPEG or WebP image, kept as bytes.
    Image(ImageFormat),
    NotUtf8,
    NulByte,
    Symlink,
    /// Neither a regular file nor a link, such as a pipe or a device.
    NotAFile,
    /// Not read, because the folder is already over its size cap, which is the issue
    /// reported for it.
    Unread,
}

impl ImageFormat {
    const ALL: [ImageFormat; 3] = [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::Webp];

    /// Whether `bytes` begin with this format's signature.
    fn matches(self, bytes: &[u8]) -> bool {
        match self {
            ImageFormat::Png => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
            ImageFormat::Jpeg => bytes.starts_with(b"\xff\xd8\xff"),
            ImageFormat::Webp => {
                bytes.starts_with(b"RIFF") && bytes.get(8..12).is_some_and(|form| form == b"WEBP")
            }
        }
    }

    /// Whether a file name ends with one of this format's extensions, in any case.
    fn named(self, name: &str) -> bool {
        let extensions: &[&str] = match self {
            ImageFormat::Png => &[".png"],
            ImageFormat::Jpeg => &[".jpg", ".jpeg"],
            ImageFormat::Webp => &[".webp"],
        };
        let name = name.to_ascii_lowercase();
        // A name that is only the extension (`.png`) is a hidden file, not an image.
        extensions.iter().any(|extension| {
            name.strip_suffix(extension)
                .is_some_and(|stem| !stem.is_empty())
        })
    }
}

impl EntryKind {
    /// Text is valid UTF-8 without a NUL byte.
    pub fn of_bytes(bytes: &[u8]) -> Self {
        if bytes.contains(&0) {
            EntryKind::NulByte
        } else if std::str::from_utf8(bytes).is_err() {
            EntryKind::NotUtf8
        } else {
            EntryKind::Text
        }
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
        let path = path.into();
        // The signature alone would let a note hold an image that text tools misread;
        // the name alone would let any binary in.
        let last_segment = path.rsplit('/').next().unwrap_or(&path).to_owned();
        Self {
            path,
            size: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            kind: ImageFormat::ALL
                .into_iter()
                .find(|format| format.matches(bytes) && format.named(&last_segment))
                .map_or_else(|| EntryKind::of_bytes(bytes), EntryKind::Image),
        }
    }
}

/// The caps on a drive's content and the secret-name rule. A drive's come from its
/// [`crate::drive::DriveCaps`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriveLimits {
    pub max_bytes: u64,
    pub max_files: usize,
}

/// The fixed caps the limits' own tests were written against. Tests only: a drive is
/// judged by its own caps (DEC-0018), never by a fixed default.
#[cfg(test)]
impl Default for DriveLimits {
    fn default() -> Self {
        Self {
            max_bytes: 2 * 1024 * 1024,
            max_files: 200,
        }
    }
}

/// Whether a path segment looks like one that holds a secret: `.env*`, `id_rsa*`,
/// `id_dsa*`, `id_ecdsa*`, `id_ed25519*`, `*.pem`, `*.key`, `*.p12` or `*.pfx`, in any
/// case, since a case-insensitive file system opens `.ENV` as `.env`. Judged on every
/// segment, folders included, so `.env/notes.md` is as refused as `.env` (DEC-0053).
fn is_secret(segment: &str) -> bool {
    const STARTS: [&str; 5] = [".env", "id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"];
    const ENDS: [&str; 4] = [".pem", ".key", ".p12", ".pfx"];
    let segment = segment.to_ascii_lowercase();
    STARTS.iter().any(|start| segment.starts_with(start))
        || ENDS.iter().any(|end| segment.ends_with(end))
}

impl DriveLimits {
    /// Every issue of `entries`, in entry order, then the totals. Paths are judged by
    /// [`Layout::allows`], not here.
    pub fn check(&self, entries: &[DriveEntry]) -> Vec<ContentIssue> {
        let mut issues = Vec::new();
        let mut bytes: u64 = 0;
        for entry in entries {
            let path = || entry.path.clone();
            bytes = bytes.saturating_add(entry.size);
            if entry
                .path
                .split('/')
                .any(|segment| segment.eq_ignore_ascii_case(GIT_DIR))
            {
                issues.push(ContentIssue::GitDir { path: path() });
                continue;
            }
            match entry.kind {
                EntryKind::Text | EntryKind::Image(_) | EntryKind::Unread => {}
                EntryKind::NotUtf8 => issues.push(ContentIssue::NotUtf8 { path: path() }),
                EntryKind::NulByte => issues.push(ContentIssue::NulByte { path: path() }),
                EntryKind::Symlink => issues.push(ContentIssue::Symlink { path: path() }),
                EntryKind::NotAFile => issues.push(ContentIssue::NotAFile { path: path() }),
            }
            if entry.path.split('/').any(is_secret) {
                issues.push(ContentIssue::Secret { path: path() });
            }
        }
        if bytes > self.max_bytes {
            issues.push(ContentIssue::TooLarge {
                bytes,
                max: self.max_bytes,
            });
        }
        if entries.len() > self.max_files {
            issues.push(ContentIssue::TooManyFiles {
                files: entries.len(),
                max: self.max_files,
            });
        }
        issues
    }
}

/// Something a drive's folder holds that it may not. Each names the file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ContentIssue {
    #[error("{path:?} cannot be a drive path: {issue}")]
    BadPath { path: String, issue: PathIssue },
    #[error(
        "{path:?} is outside the imposed layout, which allows only milestones/<MIL-NNNN>/, fixes/<round>/ or fixes/merge-<n>/, and findings/"
    )]
    OutsideLayout { path: String },
    #[error("{path:?} is under .git")]
    GitDir { path: String },
    #[error("{path:?} is a symbolic link")]
    Symlink { path: String },
    #[error("{path:?} is not a regular file")]
    NotAFile { path: String },
    #[error("{path:?} is not valid UTF-8, and is no PNG, JPEG or WebP image named for its format")]
    NotUtf8 { path: String },
    #[error("{path:?} holds a NUL byte, and is no PNG, JPEG or WebP image named for its format")]
    NulByte { path: String },
    #[error("{path:?} is named like a secret")]
    Secret { path: String },
    #[error(
        "{path:?} and {other:?} cannot both be written: one is the other's folder, or they differ only by case"
    )]
    Clash { path: String, other: String },
    #[error("the folder holds {bytes} bytes, over the cap of {max}")]
    TooLarge { bytes: u64, max: u64 },
    #[error("the folder holds {files} files, over the cap of {max}")]
    TooManyFiles { files: usize, max: usize },
}

/// Every pair of entries that cannot both be written to disk, once each: the same path
/// twice, or paths equal after `to_lowercase`, or one the folder of the other. The
/// rule holds on every file system, since a drive is restored on clones that may be
/// case-insensitive. The first entry of a pair is the one listed first.
fn clashes(entries: &[DriveEntry]) -> Vec<ContentIssue> {
    let folded: Vec<String> = entries
        .iter()
        .map(|entry| entry.path.to_lowercase())
        .collect();
    let mut by_path: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, path) in folded.iter().enumerate() {
        by_path.entry(path.as_str()).or_default().push(index);
    }
    let mut issues = Vec::new();
    let mut push = |first: usize, second: usize| {
        if let (Some(first), Some(second)) = (entries.get(first), entries.get(second)) {
            issues.push(ContentIssue::Clash {
                path: first.path.clone(),
                other: second.path.clone(),
            });
        }
    };
    for (second, path) in folded.iter().enumerate() {
        for &first in by_path.get(path.as_str()).into_iter().flatten() {
            if first < second {
                push(first, second);
            }
        }
        for (at, _) in path.match_indices('/') {
            // `at` is the index of an ASCII `/`, so it is a char boundary.
            let folders = path.get(..at).and_then(|up| by_path.get(up));
            for &folder in folders.into_iter().flatten() {
                push(folder.min(second), folder.max(second));
            }
        }
    }
    issues
}

impl Drive {
    /// Every issue of `entries` in this drive: its layout's, then its caps'.
    pub fn content_issues(&self, entries: &[DriveEntry]) -> Vec<ContentIssue> {
        let limits = self.caps().limits();
        let mut issues: Vec<ContentIssue> = entries
            .iter()
            .filter_map(|entry| self.layout.allows(&entry.path).err())
            .collect();
        issues.extend(limits.check(entries));
        issues.extend(clashes(entries));
        issues
    }

    /// Whether `role` may save this drive: one of its writers, or the human (DEC-0010).
    pub fn may_save(&self, role: Role) -> bool {
        role.is_human() || self.may_write(role)
    }

    /// Whether `role` may restore this drive: one of its readers, or the human.
    pub fn may_restore(&self, role: Role) -> bool {
        role.is_human() || self.may_read(role)
    }
}

#[cfg(test)]
mod tests;
