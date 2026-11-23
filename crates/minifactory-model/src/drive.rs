//! The drive entity of DEC-0004 and its access rule.
//!
//! A drive is described by its fields only. Every drive, the automatic one of a mission
//! and any a mission declares, is built through [`Drive::new`] and judged by the same
//! two functions, so no drive has a code path of its own.

use std::fmt;
use std::str::FromStr;

use thiserror::Error;

use crate::id::{DriveId, MissionId};
use crate::role::Role;

macro_rules! text_enum {
    ($(#[$doc:meta])* $name:ident, $kind:literal, { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub const fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $text),+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = DriveFieldError;

            fn from_str(input: &str) -> Result<Self, DriveFieldError> {
                match input {
                    $($text => Ok($name::$variant),)+
                    other => Err(DriveFieldError {
                        field: $kind,
                        input: other.to_owned(),
                    }),
                }
            }
        }
    };
}

/// A value that is not one of those a drive field accepts.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid drive {field} {input:?}")]
pub struct DriveFieldError {
    field: &'static str,
    input: String,
}

text_enum!(
    /// Bound to one mission, or usable by several.
    Scope, "scope", { Mission => "mission", Shared => "shared" }
);
text_enum!(
    /// Removed once the mission lands or is canceled, or kept.
    Lifetime, "lifetime", { Mission => "mission", Permanent => "permanent" }
);
text_enum!(
    /// The CLI creates the structure, or the writers choose it.
    Layout, "layout", { Imposed => "imposed", Free => "free" }
);

/// Who may read. Unset means everyone, which is the default of DEC-0004.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Readers {
    Everyone,
    Only(Vec<Role>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drive {
    pub id: DriveId,
    pub name: String,
    pub scope: Scope,
    pub lifetime: Lifetime,
    pub layout: Layout,
    /// Default none.
    pub writers: Vec<Role>,
    pub readers: Readers,
}

impl Drive {
    /// A drive with the defaults of DEC-0004: no writer, everyone reads.
    pub fn new(
        id: DriveId,
        name: impl Into<String>,
        scope: Scope,
        lifetime: Lifetime,
        layout: Layout,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            scope,
            lifetime,
            layout,
            writers: Vec::new(),
            readers: Readers::Everyone,
        }
    }

    /// The drive every mission gets automatically (DEC-0004). Its identifier comes from
    /// the drive counter like any other; its name is the mission's.
    pub fn for_mission(id: DriveId, mission: MissionId) -> Self {
        let mut drive = Self::new(
            id,
            mission.to_string(),
            Scope::Mission,
            Lifetime::Mission,
            Layout::Imposed,
        );
        drive.writers = vec![Role::Coder, Role::Fixer];
        drive
    }

    pub fn may_read(&self, role: Role) -> bool {
        match &self.readers {
            Readers::Everyone => true,
            Readers::Only(roles) => roles.contains(&role),
        }
    }

    pub fn may_write(&self, role: Role) -> bool {
        self.writers.contains(&role)
    }

    /// What a human validating the mission that declares this drive should look at;
    /// empty when nothing is wrong. DEC-0004 does not forbid these, so they are
    /// reported, not refused.
    pub fn issues(&self) -> Vec<DriveIssue> {
        self.writers
            .iter()
            .filter(|role| !self.may_read(**role))
            .map(|role| DriveIssue::WriterCannotRead {
                drive: self.id,
                role: *role,
            })
            .collect()
    }
}

/// Something wrong with a drive's fields.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DriveIssue {
    #[error("{role} may write {drive} but not read it")]
    WriterCannotRead { drive: DriveId, role: Role },
}

#[cfg(test)]
mod tests;
