//! A drive's size caps (DEC-0018): recorded on the drive when it is created, changed by
//! the human only, and resolved by the drive's name for a drive stored before caps were.
//!
//! The one place the model names the notebook: DEC-0018 gives it larger caps by name,
//! and nothing else about it differs from any drive (DEC-0005).

use serde::{Deserialize, Serialize};

use crate::drive::content::DriveLimits;

/// The name whose drive gets the larger caps of DEC-0018.
const NOTEBOOK: &str = "notebook";

/// How many bytes and files a drive's content may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriveCaps {
    pub bytes: u64,
    pub files: u64,
}

impl DriveCaps {
    /// 10 MB and 1,000 files.
    pub const DEFAULT: Self = Self {
        bytes: 10 * 1024 * 1024,
        files: 1_000,
    };

    /// 50 MB and 10,000 files: the notebook keeps one file per note.
    pub const LARGE: Self = Self {
        bytes: 50 * 1024 * 1024,
        files: 10_000,
    };

    /// The caps of a drive with the name `name`, as DEC-0018 sets them.
    pub fn for_name(name: &str) -> Self {
        if name == NOTEBOOK {
            Self::LARGE
        } else {
            Self::DEFAULT
        }
    }

    /// The limits that judge a folder against these caps.
    pub fn limits(self) -> DriveLimits {
        DriveLimits {
            max_bytes: self.bytes,
            // Only on a target narrower than 64 bits; no folder there holds more.
            max_files: usize::try_from(self.files).unwrap_or(usize::MAX),
        }
    }
}
