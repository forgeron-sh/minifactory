//! Commands, queries and their answers.

use minifactory_model::{
    DeliveryId, Drive, DriveId, EntityId, Group, MissionId, Role, SessionEvent, SessionId, Setting,
    Settings, TicketType, Timestamp,
};
use serde::{Deserialize, Serialize};

use crate::kinds::{Definition, Entity, Event, Kind, Recorded};

/// How a creation gets its number.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Numbering {
    /// The server allocates the next number of the kind in the transaction that creates,
    /// and writes it into the definition (DEC-0104).
    #[default]
    Next,
    /// The definition names a number an earlier `allocate` handed out, for entities that
    /// must be named before they exist, as a mission and the milestones of its plan.
    Allocated,
}

/// Creates one entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Create {
    pub actor: Role,
    #[serde(default)]
    pub numbering: Numbering,
    pub definition: Definition,
}

/// Writes one event on one entity, read at `sequence`: refused if the entity moved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Append {
    pub actor: Role,
    pub id: EntityId,
    pub sequence: u64,
    pub event: Event,
}

/// The sequence an entity was read at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    pub id: EntityId,
    pub sequence: u64,
}

/// Writes a group of changes on one mission's board, all or none (DEC-0009). Each entry
/// of `read` is refused if its entity moved since.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroupWrite {
    pub actor: Role,
    pub mission: MissionId,
    pub changes: Group,
    #[serde(default)]
    pub read: Vec<Version>,
}

/// Hands out the next number of a kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Allocate {
    pub kind: Kind,
    /// The type of a ticket, whose prefix and counter are its own (DEC-0065); none for any
    /// other kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket_type: Option<TicketType>,
}

/// Creates a mission or a session together with the drive it owns, both or neither. Both
/// identifiers were handed out by `allocate`; the drive is the one the model makes for
/// its owner (`Drive::for_mission`, `Drive::for_session`), and the server refuses any
/// other (DEC-0018).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateWithDrive {
    pub actor: Role,
    /// A mission or a session.
    pub definition: Definition,
    pub drive: Drive,
}

/// Activates a delivery read at `sequence` and, with `drive`, creates the drive it
/// owns, both or neither. The drive is `Drive::for_delivery`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Activate {
    pub actor: Role,
    pub id: DeliveryId,
    pub sequence: u64,
    #[serde(default)]
    pub drive: Option<Drive>,
}

/// Changes one setting of the factory (DEC-0074). The human's alone: the server refuses
/// any other actor, and a fixed gate set to anything but `human`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeSettings {
    pub actor: Role,
    pub setting: Setting,
}

/// Cleans the drive read at `sequence`: its content is gone for good (DEC-0014). The
/// server checks the rules of a clean against the missions that own the drive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CleanDrive {
    pub actor: Role,
    pub id: DriveId,
    pub sequence: u64,
    pub at: Timestamp,
}

/// Ends a session read at `sequence`. The log of the session travels beside the command
/// and is kept in the same write, so a reader never sees the end without its log
/// (DEC-0044).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EndSession {
    pub actor: Role,
    pub id: SessionId,
    pub sequence: u64,
    /// Only `SessionEvent::Ended` is written this way.
    pub event: SessionEvent,
    /// The role the log is written as.
    pub log_actor: Role,
}

/// A write on one project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum Command {
    Create(Create),
    Append(Append),
    Group(GroupWrite),
    Allocate(Allocate),
    CreateWithDrive(CreateWithDrive),
    Activate(Activate),
    ChangeSettings(ChangeSettings),
    CleanDrive(CleanDrive),
}

/// Who holds a token (DEC-0104).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenKind {
    Owner,
    Human,
    Runner,
    /// Minted by a claim for one job (DEC-0102): it writes for that job's mission and
    /// session and nothing else.
    Job,
}

impl TokenKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            TokenKind::Owner => "owner",
            TokenKind::Human => "human",
            TokenKind::Runner => "runner",
            TokenKind::Job => "job",
        }
    }

    /// Whether the holder may write a record whose actor is the human (DEC-0010).
    pub const fn may_act_as_human(self) -> bool {
        match self {
            TokenKind::Owner | TokenKind::Human => true,
            TokenKind::Runner | TokenKind::Job => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateProject {
    pub slug: String,
    /// The GitHub repository of the project's code, as `owner/name`.
    #[serde(default)]
    pub repository: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MintToken {
    pub kind: TokenKind,
    pub name: String,
    /// The slugs of the projects the token reaches; ignored for an owner token, which
    /// reaches every project.
    #[serde(default)]
    pub projects: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevokeToken {
    pub id: String,
}

/// A write on the server itself, by the owner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum ServerCommand {
    CreateProject(CreateProject),
    MintToken(MintToken),
    RevokeToken(RevokeToken),
}

/// A read on one project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "query", rename_all = "snake_case")]
pub enum Query {
    Entity { id: EntityId },
    Entities { kind: Kind },
    History { id: EntityId },
    SyncId,
    Settings,
}

/// The factory's Settings and the number of changes they hold. Settings are no entity: a
/// project has exactly one record, so it has no number (DEC-0074).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsRead {
    pub sequence: u64,
    pub settings: Settings,
}

/// An entity and the number of records it holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Versioned {
    pub sequence: u64,
    pub entity: Entity,
}

/// What an accepted create, append or group wrote, under its `syncId`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Written {
    pub sync_id: u64,
    pub entities: Vec<Versioned>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Allocated {
    pub sync_id: u64,
    pub id: EntityId,
}

/// One record of an entity's history, with who wrote it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Logged {
    pub sync_id: u64,
    pub sequence: u64,
    pub actor: Role,
    /// The id of the token that wrote it (DEC-0104).
    pub token: String,
    /// Seconds since the Unix epoch, by the server's clock.
    pub time: u64,
    pub record: Recorded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncId {
    pub sync_id: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Minted {
    pub id: String,
    /// The secret, shown once: the server keeps only its hash.
    pub token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revoked {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectCreated {
    pub slug: String,
}

/// One save of a drive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveInfo {
    pub save: u64,
    pub files: u64,
    pub bytes: u64,
    pub actor: Role,
    pub time: u64,
    /// What the saver said about it.
    #[serde(default)]
    pub message: String,
}

/// What an accepted save wrote, under its `syncId`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    pub sync_id: u64,
    pub save: SaveInfo,
}

/// A batch of scrubbed events from one machine's spool (DEC-0106). The client scrubs
/// before it sends, so the server never receives a secret it would have to forget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventsBatch {
    pub events: Vec<minifactory_model::event::Envelope<serde_json::Value>>,
}

/// What the server did with a batch. Once the client has read it, the batch can leave
/// the spool: a refused event would be refused again, so it is not kept.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EventsAck {
    /// Events written.
    pub accepted: u64,
    /// Events whose `source` and `id` the warehouse already held, so a batch resent after
    /// a cut connection counts once.
    pub duplicates: u64,
    /// One line per event the envelope's validation refused.
    pub refused: Vec<String>,
}

/// A query over the project's warehouse (DEC-0106): SQL that reads the view `events`. The
/// server runs it on a read-only connection with a time limit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventsQuery {
    pub sql: String,
}

/// The rows a query returned: its columns in order and each row as JSON values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventsTable {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
}

/// Asks the server to rerun the failed jobs of a run of a mission's change (DEC-0078). It
/// is no `Command`: it writes no record, and the client's queue resends every command
/// after a lost connection, while a rerun must be asked once, by a human, at the time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rerun {
    pub actor: Role,
    pub mission: MissionId,
    pub run: u64,
}

/// The workflow file of a run as it was at the run's head, read through the code host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunWorkflow {
    pub path: String,
    pub text: String,
}

/// One file of a session's workspace (DEC-0115).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceFile {
    /// With `/` between segments, relative to `.minifactory/`.
    pub path: String,
    pub content: String,
    pub read_only: bool,
}

/// The pack of files a session reads, composed from one read of the project: every file
/// is as of `sync_id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workspace {
    pub sync_id: u64,
    pub files: Vec<WorkspaceFile>,
}
