//! The drive entity of DEC-0004 and its access rule.
//!
//! A drive is described by its fields only. Every drive, the automatic one of a mission
//! and any a mission declares, is built through [`Drive::new`] and judged by the same
//! two functions, so no drive has a code path of its own.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::delivery::DeliveryStatus;
use crate::flow::MissionState;
use crate::id::{DeliveryId, DriveId, MissionId, SessionId};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;

pub mod caps;
pub mod content;
pub mod merge;

pub use caps::DriveCaps;

macro_rules! text_enum {
    ($(#[$doc:meta])* $name:ident, $kind:literal, { $($variant:ident => $text:literal),+ $(,)? }, aliases { $($alias:literal => $target:ident),* $(,)? }) => {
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
                    $($alias => Ok($name::$target),)*
                    other => Err(DriveFieldError {
                        field: $kind,
                        input: other.to_owned(),
                        expected: [$($text),+].join(", "),
                    }),
                }
            }
        }
    };
}

impl Scope {
    /// The lifetime a drive of this scope is created with (DEC-0047).
    pub const fn lifetime(self) -> Lifetime {
        match self {
            Scope::Project => Lifetime::Permanent,
            Scope::Delivery => Lifetime::Delivery,
            Scope::Mission | Scope::Session => Lifetime::Mission,
        }
    }

    /// The writers a drive of this scope has when none is given (DEC-0047).
    pub fn default_writers(self) -> Vec<Role> {
        match self {
            Scope::Project => vec![Role::Reviewer],
            Scope::Delivery => vec![Role::Author, Role::Reviewer],
            Scope::Mission | Scope::Session => Vec::new(),
        }
    }
}

/// What the store read of the delivery or session a drive names, for [`Drive::may_clean`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundState {
    /// The drive names neither, or what it names does not exist.
    None,
    Delivery(DeliveryStatus),
    Session(MissionId, MissionState),
}

/// A value that is not one of those a drive field accepts.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid drive {field} {input:?}: expected one of {expected}")]
pub struct DriveFieldError {
    field: &'static str,
    input: String,
    /// The accepted words, so a word that was renamed leads to its new name.
    expected: String,
}

text_enum!(
    /// What a drive belongs to (DEC-0047). `shared`, the scope of DEC-0004, reads as
    /// `project`, so a drive stored before it is read by the same parser.
    Scope, "scope", {
        Project => "project",
        Delivery => "delivery",
        Mission => "mission",
        Session => "session",
    },
    aliases { "shared" => Project }
);
text_enum!(
    /// Removed once what the drive belongs to is over, or kept. Set from the scope when
    /// the drive is created ([`Scope::lifetime`]).
    Lifetime, "lifetime", {
        Mission => "mission",
        Permanent => "permanent",
        Delivery => "delivery",
    },
    aliases {}
);
text_enum!(
    /// The CLI creates the structure, or the writers choose it.
    Layout, "layout", { Imposed => "imposed", Free => "free" },
    aliases {}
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
    /// The delivery a drive of scope `delivery` belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<DeliveryId>,
    /// The session a drive of scope `session` belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionId>,
}

impl Drive {
    /// A drive with the defaults of DEC-0004, no writer and everyone reads, the lifetime
    /// of its scope (DEC-0047) and the caps of its name (DEC-0018). The scope's default
    /// writers and what it binds to are the caller's: see [`Drive::for_delivery`] and
    /// [`Drive::for_session`].
    pub fn new(id: DriveId, name: impl Into<String>, scope: Scope, layout: Layout) -> Self {
        let name = name.into();
        let caps = Some(DriveCaps::for_name(&name));
        Self {
            id,
            name,
            scope,
            lifetime: scope.lifetime(),
            layout,
            writers: Vec::new(),
            readers: Readers::Everyone,
            cleaned: None,
            caps,
            delivery: None,
            session: None,
        }
    }

    /// The drive of an active delivery (DEC-0048): named after it, written by the
    /// author and the reviewers of its missions.
    pub fn for_delivery(id: DriveId, delivery: DeliveryId) -> Self {
        let mut drive = Self::new(id, delivery.to_string(), Scope::Delivery, Layout::Free);
        drive.writers = Scope::Delivery.default_writers();
        drive.delivery = Some(delivery);
        drive
    }

    /// A drive bound to one session, written by that session's role only (DEC-0047).
    pub fn for_session(
        id: DriveId,
        name: impl Into<String>,
        session: SessionId,
        role: Role,
    ) -> Self {
        let mut drive = Self::new(id, name, Scope::Session, Layout::Free);
        drive.writers = vec![role];
        drive.session = Some(session);
        drive
    }

    /// [`Drive::may_save`] for a caller bound by what it runs in: its `session`, and the
    /// `delivery` of that session's mission. The human is bound by neither (DEC-0010).
    /// A session drive is saved from its session only; an delivery drive by the
    /// author, whose role alone binds it, and by another writer only for its own
    /// delivery (DEC-0047).
    pub fn may_save_from(
        &self,
        role: Role,
        session: Option<SessionId>,
        delivery: Option<DeliveryId>,
    ) -> bool {
        if role.is_human() {
            return true;
        }
        if !self.may_write(role) {
            return false;
        }
        match self.scope {
            Scope::Session => session.is_some() && self.session == session,
            Scope::Delivery => {
                role == Role::Author || (delivery.is_some() && self.delivery == delivery)
            }
            Scope::Project | Scope::Mission => true,
        }
    }

    /// The caps its content is judged by.
    pub fn caps(&self) -> DriveCaps {
        self.caps.unwrap_or_else(|| DriveCaps::for_name(&self.name))
    }

    /// The drive every mission gets automatically (DEC-0004). Its identifier comes from
    /// the drive counter like any other; its name is the mission's.
    pub fn for_mission(id: DriveId, mission: MissionId) -> Self {
        let mut drive = Self::new(id, mission.to_string(), Scope::Mission, Layout::Imposed);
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
        let drive = self.id;
        match self.lifetime {
            Lifetime::Permanent => return Err(CleanRefusal::Permanent { drive }),
            Lifetime::Mission | Lifetime::Delivery => {}
        }
        match self.scope {
            Scope::Project => return Err(CleanRefusal::Project { drive }),
            Scope::Delivery | Scope::Mission | Scope::Session => {}
        }
        if let Some(at) = self.cleaned {
            return Err(CleanRefusal::Cleaned { drive, at });
        }
        match self.scope {
            // Unreachable for a project drive, refused above; the arm keeps the match
            // exhaustive without an answer of its own.
            Scope::Project => Ok(()),
            Scope::Mission => {
                if owners.is_empty() {
                    return Err(CleanRefusal::NoMission { drive });
                }
                self.owners_finished(owners)
            }
            Scope::Delivery => {
                let (Some(delivery), BoundState::Delivery(status)) = (self.delivery, bound) else {
                    return Err(CleanRefusal::NoDelivery { drive });
                };
                match status {
                    DeliveryStatus::Draft
                    | DeliveryStatus::Planned
                    | DeliveryStatus::Active
                    | DeliveryStatus::Review => {
                        return Err(CleanRefusal::DeliveryOpen {
                            drive,
                            delivery,
                            status,
                        });
                    }
                    DeliveryStatus::Done | DeliveryStatus::Abandoned => {}
                }
                self.owners_finished(owners)
            }
            Scope::Session => {
                let BoundState::Session(mission, state) = bound else {
                    // The triage agent's session has no mission to wait on, so the store reads
                    // its drive as bound to nothing; the human's clean of it is allowed
                    // at any time (DEC-0052). The store has checked the session exists.
                    if self.writers == [Role::Triage] {
                        return self.owners_finished(owners);
                    }
                    return Err(CleanRefusal::NoSession { drive });
                };
                if !finished(state) {
                    return Err(CleanRefusal::Unfinished {
                        drive,
                        mission,
                        state,
                    });
                }
                self.owners_finished(owners)
            }
        }
    }

    /// Every owner must be finished: content a running mission still reads is kept.
    fn owners_finished(&self, owners: &[(MissionId, MissionState)]) -> Result<(), CleanRefusal> {
        match owners.iter().find(|(_, state)| !finished(*state)) {
            Some(&(mission, state)) => Err(CleanRefusal::Unfinished {
                drive: self.id,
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
        | MissionState::Checks
        | MissionState::Review
        | MissionState::Human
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
    #[error("{drive} belongs to an delivery that does not exist")]
    NoDelivery { drive: DriveId },
    #[error(
        "{drive} belongs to {delivery}, which is {status}: its drive is cleaned once it is done or abandoned"
    )]
    DeliveryOpen {
        drive: DriveId,
        delivery: DeliveryId,
        status: DeliveryStatus,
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
        let drive = self.id;
        match (self.scope, self.delivery, self.session) {
            (Scope::Delivery, None, _) => Err(SnapshotIssue::DriveWithoutDelivery { drive }),
            (Scope::Session, _, None) => Err(SnapshotIssue::DriveWithoutSession { drive }),
            (Scope::Delivery, Some(_), None)
            | (Scope::Session, None, Some(_))
            | (Scope::Project | Scope::Mission, None, None) => Ok(()),
            (Scope::Delivery, Some(_), Some(_)) | (Scope::Project | Scope::Mission, _, Some(_)) => {
                Err(SnapshotIssue::DriveForeignSession { drive })
            }
            (Scope::Session, Some(_), Some(_))
            | (Scope::Project | Scope::Mission, Some(_), None) => {
                Err(SnapshotIssue::DriveForeignDelivery { drive })
            }
        }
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
