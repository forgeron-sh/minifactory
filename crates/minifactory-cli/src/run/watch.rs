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
pub fn changed(_previous: &Listing, _new: &Listing) -> bool {
    false
}

/// Whether the folders are to be listed again, the last listing having been at `last`.
pub fn scan_due(_last: Instant, _now: Instant) -> bool {
    false
}

/// Whether a folder whose last unsaved change was seen at `last_change` is to be saved.
pub fn save_due(_last_change: Option<Instant>, _now: Instant) -> bool {
    false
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
    pub fn observe(&mut self, _listing: Listing, _now: Instant) -> bool {
        false
    }

    /// Whether the folder is to be saved at `now`.
    pub fn due(&self, _now: Instant) -> bool {
        false
    }

    /// A save was attempted, whatever its outcome.
    pub fn attempted(&mut self) {}
}

/// Lists `folder` recursively by path, size and modification time, without reading a
/// file and without following a symbolic link.
pub fn list(_folder: &Path) -> io::Result<Listing> {
    Ok(None)
}

#[cfg(test)]
mod tests;
