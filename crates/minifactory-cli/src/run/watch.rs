//! When `run` saves a drive's folder while its session runs (DEC-0020): the folder is
//! listed every [`SCAN`], and saved once it changed and then stayed unchanged for
//! [`QUIET`]. The decisions take their instants from the caller, so no clock is read
//! here; [`list`] is the one function that touches the disk.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

/// How often the watched folders are listed (DEC-0020).
pub const SCAN: Duration = Duration::from_secs(2);

/// How long a changed folder stays unchanged before it is saved (DEC-0020).
pub const QUIET: Duration = Duration::from_secs(5);

/// One file, or one symbolic link, of a folder: what a listing compares, never its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// From the folder's root.
    pub path: PathBuf,
    pub size: u64,
    /// `None` where the system cannot give it.
    pub modified: Option<SystemTime>,
}

/// A folder's entries sorted by path, or `None` when the folder does not exist.
pub type Listing = Option<Vec<Entry>>;

/// Whether the folder changed between two listings.
pub fn changed(previous: &Listing, new: &Listing) -> bool {
    previous != new
}

/// Whether the folders are to be listed again, the last listing having been at `last`.
pub fn scan_due(last: Instant, now: Instant) -> bool {
    now.saturating_duration_since(last) >= SCAN
}

/// Whether a folder whose last unsaved change was seen at `last_change` is to be saved.
pub fn save_due(last_change: Option<Instant>, now: Instant) -> bool {
    last_change.is_some_and(|last| now.saturating_duration_since(last) >= QUIET)
}

/// What `run` knows of one watched folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Watch {
    listing: Listing,
    /// When the last change not yet followed by a save attempt was seen.
    changed_at: Option<Instant>,
}

impl Watch {
    /// A folder as it is when the watch starts: what it holds then is not a change.
    pub fn new(listing: Listing) -> Self {
        Self {
            listing,
            changed_at: None,
        }
    }

    /// Takes the listing seen at `now`; whether it is a change.
    pub fn observe(&mut self, listing: Listing, now: Instant) -> bool {
        if !changed(&self.listing, &listing) {
            return false;
        }
        self.listing = listing;
        self.changed_at = Some(now);
        true
    }

    /// Whether the folder is to be saved at `now`.
    pub fn due(&self, now: Instant) -> bool {
        save_due(self.changed_at, now)
    }

    /// A save was attempted, whatever its outcome: a refused one is tried again only
    /// after the next change, so an unchanged folder does not repeat its refusal.
    pub fn attempted(&mut self) {
        self.changed_at = None;
    }
}

/// Lists `folder` recursively by path, size and modification time, without reading a
/// file and without following a symbolic link.
pub fn list(folder: &Path) -> io::Result<Listing> {
    let mut entries = Vec::new();
    match walk(folder, Path::new(""), &mut entries) {
        Ok(()) => {}
        Err(err) if absent(&err) => return Ok(None),
        Err(err) => return Err(err),
    }
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Some(entries))
}

/// A folder that is not there, or is not a folder: nothing a save could read.
fn absent(err: &io::Error) -> bool {
    matches!(
        err.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

fn walk(dir: &Path, relative: &Path, entries: &mut Vec<Entry>) -> io::Result<()> {
    for each in std::fs::read_dir(dir)? {
        let each = each?;
        let path = relative.join(each.file_name());
        // Not followed: a link out of the folder must not make `run` walk the disk.
        let metadata = match each.path().symlink_metadata() {
            Ok(metadata) => metadata,
            // Removed since the folder was read: the next listing tells.
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err),
        };
        if metadata.is_dir() {
            match walk(&each.path(), &path, entries) {
                Ok(()) => {}
                Err(err) if absent(&err) => {}
                Err(err) => return Err(err),
            }
        } else {
            entries.push(Entry {
                path,
                size: metadata.len(),
                modified: metadata.modified().ok(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
