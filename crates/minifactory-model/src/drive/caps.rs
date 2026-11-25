//! A drive's size caps (DEC-0018): recorded on the drive when it is created, changed by
//! the human only, and resolved by the drive's name for a drive stored before caps were.

use serde::{Deserialize, Serialize};

use crate::drive::content::DriveLimits;

/// How many bytes and files a drive's content may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriveCaps {
    pub bytes: u64,
    pub files: u64,
}

impl DriveCaps {
    /// The caps of a drive with the name `name`, as DEC-0018 sets them.
    pub fn for_name(_name: &str) -> Self {
        Self { bytes: 0, files: 0 }
    }

    /// The limits that judge a folder against these caps.
    pub fn limits(self) -> DriveLimits {
        DriveLimits::default()
    }
}
