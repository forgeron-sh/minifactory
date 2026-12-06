//! The messages of the sync WebSocket (DEC-0105): `bootstrap`, `mutate` and `files` from the
//! client, `delta`, `files` and `files_delta` from the server, with the refusal of a
//! mutation. JSON text frames.

use minifactory_model::MissionId;
use serde::{Deserialize, Serialize};

use crate::files::{FilesAnswer, FilesBatch, FilesDelta};
use crate::kinds::Entity;
use crate::message::{Command, Versioned};
use crate::pages::{ChunkRequest, FileChunk, FilesPage, FilesRequest, UploadChunk};
use crate::refusal::Refusal;

/// A set of entities a client keeps in step with the server: the project's own, and the
/// board of each mission it opens (DEC-0105).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "group", rename_all = "snake_case")]
pub enum SyncGroup {
    /// Every entity but the milestones and fix items, which belong to their mission.
    Project,
    /// The mission, its milestones and its fix items.
    Mission { mission: MissionId },
}

impl SyncGroup {
    /// Whether `entity` belongs to the group. The mission itself is in both its own group
    /// and the project's, so a list of missions needs no mission group.
    pub fn holds(self, entity: &Entity) -> bool {
        let owner = match entity {
            Entity::Mission(snapshot) => Some(snapshot.mission.id),
            Entity::Milestone(snapshot) => Some(snapshot.milestone.mission),
            Entity::Fix(snapshot) => Some(snapshot.item.mission),
            Entity::Decision(_)
            | Entity::Drive(_)
            | Entity::Session(_)
            | Entity::Question(_)
            | Entity::Trap(_)
            | Entity::Delivery(_)
            | Entity::Initiative(_)
            | Entity::Ticket(_)
            | Entity::Product(_)
            | Entity::Research(_)
            | Entity::Bench(_)
            | Entity::Architecture(_)
            | Entity::Pitch(_) => None,
        };
        match self {
            SyncGroup::Project => !matches!(entity, Entity::Milestone(_) | Entity::Fix(_)),
            SyncGroup::Mission { mission } => owner == Some(mission),
        }
    }
}

/// What a client sends.
#[expect(
    clippy::large_enum_variant,
    reason = "a message is built once and moved once onto the wire"
)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "message", rename_all = "snake_case")]
pub enum ClientMessage {
    /// Asks for the state of `groups`, from the `syncId` the client last applied, if any.
    /// Sent first, and again to widen the groups or after a gap.
    Bootstrap {
        #[serde(default)]
        sync_id: Option<u64>,
        groups: Vec<SyncGroup>,
    },
    /// A write. `mutation` is the client's own id for it: sent again, the write is not
    /// repeated and the original `delta` answers. Allocations go over HTTP.
    Mutate { mutation: String, command: Command },
    /// File-level changes to a drive (DEC-0117), beside the entity writes. The sender holds
    /// the drive from then on and hears the changes of the others as `files_delta`. A batch
    /// with no change only makes it a holder. Sent again with the same `batch`, it is
    /// answered with the first answer and written once.
    Files(FilesBatch),
    /// The next page of a drive's files (DEC-0117): a first load, or what changed since a
    /// `syncId`, in pages under the protocol's size. Reads only; it does not make the sender
    /// a holder, a batch with no change does.
    FilesPage(FilesRequest),
    /// One chunk of a file a page named as too large for it.
    FileChunk(ChunkRequest),
    /// One chunk of a file too large for a batch's message. Not answered: the batch that
    /// names it carries the answer, and a chunk the server cannot take is refused under
    /// the batch's name.
    FileUpload(UploadChunk),
}

/// What one accepted write changed, under its `syncId`. `entities` holds the ones in the
/// receiver's groups, none for a write that touches only others, so `syncId`s reach a
/// client without a gap it did not cause.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Delta {
    pub sync_id: u64,
    /// Set only for the client that sent the mutation, to confirm it. A mutation sent again
    /// is answered with its original delta, whose `syncId` may be older than ones already
    /// received: a client applies what it has not applied and settles the mutation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mutation: Option<String>,
    pub entities: Vec<Versioned>,
}

/// What a server sends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "message", rename_all = "snake_case")]
pub enum ServerMessage {
    /// The answer to a bootstrap that needs everything: each entity of the groups, as of
    /// `sync_id`.
    Snapshot {
        sync_id: u64,
        entities: Vec<Versioned>,
    },
    /// The answer to a bootstrap from a recent `syncId`: the entities of the groups that
    /// changed since, as of `sync_id`.
    Since {
        sync_id: u64,
        entities: Vec<Versioned>,
    },
    Delta(Delta),
    /// The answer to a batch of file changes: what became of each file, and what changed in
    /// the drive since the batch's `since`.
    Files(FilesAnswer),
    /// What a batch from another connection changed in a drive this one holds: the files with
    /// their content and the conflicts. Sent for every `syncId` a batch takes, beside its
    /// (empty) `delta`.
    FilesDelta(FilesDelta),
    /// The answer to a files request.
    FilesPage(FilesPage),
    /// The answer to a chunk request.
    FileChunk(FileChunk),
    /// A mutation the server refused, or a message it could not use. Nothing was written.
    Refused {
        #[serde(default)]
        mutation: Option<String>,
        refusal: Refusal,
    },
}
