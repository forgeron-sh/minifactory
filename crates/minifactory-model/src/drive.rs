//! The drive entity of DEC-0004 and its access rule.
//!
//! A drive is described by its fields only. Every drive, the automatic one of a mission
//! and any a mission declares, is built through [`Drive::new`] and judged by the same
//! two functions, so no drive has a code path of its own.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::flow::MissionState;
use crate::id::{DriveId, InitiativeId, MissionId, SessionId};
use crate::initiative::InitiativeStatus;
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;

pub mod caps;
pub mod content;

pub use caps::DriveCaps;

macro_rules! text_enum {
    ($(#[$doc:meta])* $name:ident, $kind:literal, { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$doc])*
        ///
        /// Written as its text in a snapshot, and read back through the same parser.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub enum $name {
            $($variant),+
        }

        impl TryFrom<String> for $name {
            type Error = DriveFieldError;

            fn try_from(text: String) -> Result<Self, DriveFieldError> {
                text.parse()
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.as_str().to_owned()
            }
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

impl Scope {
    /// The lifetime a drive of this scope is created with (DEC-0047).
    pub const fn lifetime(self) -> Lifetime {
        Lifetime::Mission
    }

    /// The writers a drive of this scope has when none is given (DEC-0047).
    pub fn default_writers(self) -> Vec<Role> {
        Vec::new()
    }
}

/// What the store read of the initiative or session a drive names, for [`Drive::may_clean`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundState {
    /// The drive names neither, or what it names does not exist.
    None,
    Initiative(InitiativeStatus),
    Session(MissionId, MissionState),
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
    Scope, "scope", { Mission => "mission", Shared => "shared", Project => "project", Initiative => "initiative", Session => "session" }
);
text_enum!(
    /// Removed once the mission lands or is canceled, or kept.
    Lifetime, "lifetime", { Mission => "mission", Permanent => "permanent", Initiative => "initiative" }
);
text_enum!(
    /// The CLI creates the structure, or the writers choose it.
    Layout, "layout", { Imposed => "imposed", Free => "free" }
);

/// Who may read. Unset means everyone, which is the default of DEC-0004.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Readers {
    Everyone,
    Only(Vec<Role>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drive {
    pub id: DriveId,
    pub name: String,
    pub scope: Scope,
    pub lifetime: Lifetime,
    pub layout: Layout,
    /// Default none.
    pub writers: Vec<Role>,
    pub readers: Readers,
    /// When its content was cleaned (DEC-0014); set only by [`DriveEvent::Cleaned`]. A
    /// drive never cleaned does not write the field, so drives stored before it read
    /// and write back the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cleaned: Option<Timestamp>,
    /// Its size caps (DEC-0018), read through [`Drive::caps`]. `None` only for a drive
    /// stored before caps were recorded: it is written back without the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caps: Option<DriveCaps>,
    /// The initiative a drive of scope `initiative` belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initiative: Option<InitiativeId>,
    /// The session a drive of scope `session` belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionId>,
}

impl Drive {
    /// A drive with the defaults of DEC-0004, no writer and everyone reads, and the caps
    /// of its name (DEC-0018).
    pub fn new(
        id: DriveId,
        name: impl Into<String>,
        scope: Scope,
        lifetime: Lifetime,
        layout: Layout,
    ) -> Self {
        let name = name.into();
        let caps = Some(DriveCaps::for_name(&name));
        Self {
            id,
            name,
            scope,
            lifetime,
            layout,
            writers: Vec::new(),
            readers: Readers::Everyone,
            cleaned: None,
            caps,
            initiative: None,
            session: None,
        }
    }

    /// The drive of an active initiative (DEC-0048).
    pub fn for_initiative(id: DriveId, initiative: InitiativeId) -> Self {
        let _ = initiative;
        Self::new(
            id,
            "initiative",
            Scope::Mission,
            Lifetime::Mission,
            Layout::Free,
        )
    }

    /// A drive bound to one session, written by that session's role (DEC-0047).
    pub fn for_session(
        id: DriveId,
        name: impl Into<String>,
        session: SessionId,
        role: Role,
    ) -> Self {
        let _ = (session, role);
        Self::new(id, name, Scope::Mission, Lifetime::Mission, Layout::Free)
    }

    /// [`Drive::may_save`] with what binds an agent: its session, and the initiative of
    /// that session's mission.
    pub fn may_save_from(
        &self,
        role: Role,
        session: Option<SessionId>,
        initiative: Option<InitiativeId>,
    ) -> bool {
        let _ = (session, initiative);
        self.may_save(role)
    }

    /// The caps its content is judged by.
    pub fn caps(&self) -> DriveCaps {
        self.caps.unwrap_or_else(|| DriveCaps::for_name(&self.name))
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

    /// Whether a human may clean the drive's content (DEC-0014), given every mission that
    /// owns it, as its own drive or one it declares, with its state.
    pub fn may_clean(
        &self,
        owners: &[(MissionId, MissionState)],
        bound: BoundState,
    ) -> Result<(), CleanRefusal> {
        let _ = bound;
        let drive = self.id;
        match self.lifetime {
            Lifetime::Permanent => return Err(CleanRefusal::Permanent { drive }),
            Lifetime::Mission | Lifetime::Initiative => {}
        }
        if let Some(at) = self.cleaned {
            return Err(CleanRefusal::Cleaned { drive, at });
        }
        if owners.is_empty() {
            return Err(CleanRefusal::NoMission { drive });
        }
        // Every owner must be finished: content a running mission still reads is kept.
        match owners.iter().find(|(_, state)| !finished(*state)) {
            Some(&(mission, state)) => Err(CleanRefusal::Unfinished {
                drive,
                mission,
                state,
            }),
            None => Ok(()),
        }
    }
}

/// Whether a mission is over, as DEC-0014 reads it: done or abandoned.
const fn finished(state: MissionState) -> bool {
    match state {
        MissionState::Done | MissionState::Abandoned => true,
        MissionState::Draft
        | MissionState::Ready
        | MissionState::Running
        | MissionState::Review
        | MissionState::Problem
        | MissionState::Held => false,
    }
}

/// Why a drive's content may not be cleaned (DEC-0014).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CleanRefusal {
    #[error("{drive} is permanent: a permanent drive is never cleaned")]
    Permanent { drive: DriveId },
    #[error("{drive} was already cleaned")]
    Cleaned { drive: DriveId, at: Timestamp },
    #[error("{drive} belongs to no mission, so no finished mission lets it be cleaned")]
    NoMission { drive: DriveId },
    #[error("{drive} is a project drive: it is kept for the project, not cleaned")]
    Project { drive: DriveId },
    #[error("{drive} belongs to an initiative that does not exist")]
    NoInitiative { drive: DriveId },
    #[error(
        "{drive} belongs to {initiative}, which is {status}: its drive is cleaned once it is done or abandoned"
    )]
    InitiativeOpen {
        drive: DriveId,
        initiative: InitiativeId,
        status: InitiativeStatus,
    },
    #[error("{drive} belongs to a session that does not exist")]
    NoSession { drive: DriveId },
    #[error(
        "{drive} belongs to {mission}, which is {state}: only a done or abandoned mission's drive is cleaned"
    )]
    Unfinished {
        drive: DriveId,
        mission: MissionId,
        state: MissionState,
    },
}

/// An event on a drive's own ref. Its content belongs to the drive's content ref
/// (DEC-0004); the drive's own ref records only what happens to the drive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriveEvent {
    /// A human cleaned the drive's content (DEC-0014).
    Cleaned { at: Timestamp },
    /// The human set the drive's caps (DEC-0018).
    CapsChanged { bytes: u64, files: u64 },
}

impl Snapshot for Drive {
    type Event = DriveEvent;

    fn apply(&self, event: &DriveEvent) -> Result<Self, Refusal> {
        match event {
            DriveEvent::Cleaned { at } => match self.cleaned {
                Some(first) => Err(Refusal::DriveCleaned {
                    drive: self.id,
                    at: first,
                }),
                None => Ok(Self {
                    cleaned: Some(*at),
                    ..self.clone()
                }),
            },
            DriveEvent::CapsChanged { bytes, files } => {
                let zero = |cap| {
                    Err(Refusal::ZeroCap {
                        drive: self.id,
                        cap,
                    })
                };
                if *bytes == 0 {
                    return zero("bytes");
                }
                if *files == 0 {
                    return zero("files");
                }
                Ok(Self {
                    caps: Some(DriveCaps {
                        bytes: *bytes,
                        files: *files,
                    }),
                    ..self.clone()
                })
            }
        }
    }

    /// Writers that cannot read are reported by [`Drive::issues`], not refused
    /// (DEC-0004 is silent on them), so a drive read back has nothing to refuse.
    fn validate(&self) -> Result<(), SnapshotIssue> {
        let caps = self.caps();
        let zero = |cap| {
            Err(SnapshotIssue::DriveZeroCap {
                drive: self.id,
                cap,
            })
        };
        if caps.bytes == 0 {
            return zero("bytes");
        }
        if caps.files == 0 {
            return zero("files");
        }
        Ok(())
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
