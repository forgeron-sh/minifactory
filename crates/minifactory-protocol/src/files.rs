//! File-level changes to a drive (DEC-0117): a batch a session sends, what the server did
//! with each file, and the delta other holders of the drive receive. The server judges
//! every change; these are only the shapes. Bytes travel as base64 in the JSON frames.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use minifactory_model::{DriveId, Role, SessionId};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Bytes as base64 text, and `None` as null: a deleted file has no content.
mod content {
    use super::*;

    pub fn serialize<S: Serializer>(
        bytes: &Option<Vec<u8>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match bytes {
            Some(bytes) => serializer.serialize_some(&STANDARD.encode(bytes)),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Vec<u8>>, D::Error> {
        let text: Option<String> = Option::deserialize(deserializer)?;
        text.map(|text| STANDARD.decode(text).map_err(serde::de::Error::custom))
            .transpose()
    }
}

/// One file the sender changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChange {
    /// With `/` between segments, relative to the drive's folder.
    pub path: String,
    /// The version the sender started from; none when it had no such file.
    #[serde(default)]
    pub base: Option<u64>,
    /// The new content; none is a deletion.
    #[serde(default, with = "content")]
    pub content: Option<Vec<u8>>,
}

/// A batch of changes from one session to one drive. Sent again with the same `batch`, it
/// is answered with the first answer and written once. A batch with no change makes the
/// session a holder of the drive and asks for what changed since `since`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilesBatch {
    pub batch: String,
    pub drive: DriveId,
    pub session: SessionId,
    pub actor: Role,
    /// The `syncId` the session last applied for this drive: the answer holds what changed
    /// after it. None asks for everything.
    #[serde(default)]
    pub since: Option<u64>,
    pub changes: Vec<FileChange>,
}

/// A drive restored to one of its saves, as ordinary changes (DEC-0117). The server works
/// out the changes: for each file the save and the drive differ on, one that starts from the
/// version `session` had at `since`, so a file changed by someone else after that is
/// merged or kept as a copy, never overwritten. Sent again with the same `batch`, it is
/// answered with the first answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilesRestore {
    pub batch: String,
    pub drive: DriveId,
    pub session: SessionId,
    pub actor: Role,
    /// The save to bring back.
    pub save: u64,
    /// The `syncId` the session last applied for this drive: what it has seen of each file.
    pub since: u64,
}

/// What the server did with one file of a batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum FileResult {
    /// The change is the file's new version.
    Applied { version: u64 },
    /// The server held the same already.
    Unchanged { version: u64 },
    /// Text changes that did not overlap, merged into the new version.
    Merged { version: u64 },
    /// The server's file stayed and the change was written to `copy`.
    Conflict {
        /// The version the server's file keeps.
        version: u64,
        /// None when the change was a deletion: there is nothing of the sender's to copy.
        copy: Option<String>,
    },
    /// The file was not taken, with the reason; the rest of the batch applied.
    Refused { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileOutcome {
    pub path: String,
    #[serde(flatten)]
    pub result: FileResult,
}

/// A file as the server holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileState {
    pub path: String,
    pub version: u64,
    /// None when this version is a deletion, or when `large`.
    #[serde(default, with = "content")]
    pub content: Option<Vec<u8>>,
    /// The content is over a page and is not in the message: it is read in chunks, as a
    /// load reads a large file.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub large: bool,
}

/// A conflict the server kept both sides of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileConflict {
    pub sync_id: u64,
    pub path: String,
    /// Where the other side was kept; none when it was a deletion.
    pub copy: Option<String>,
    /// The session whose change conflicted.
    pub session: SessionId,
    /// The version of `path` the server kept.
    pub version: u64,
}

/// What changed in a drive under one `syncId` or since one: the files with their content,
/// and the conflicts. The holders of the drive receive it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilesDelta {
    pub sync_id: u64,
    pub drive: DriveId,
    pub files: Vec<FileState>,
    pub conflicts: Vec<FileConflict>,
}

/// The answer to a batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilesAnswer {
    pub batch: String,
    pub sync_id: u64,
    /// One entry per change of the batch, in its order.
    pub results: Vec<FileOutcome>,
    /// What changed in the drive since the batch's `since`, the batch's own changes included.
    pub delta: FilesDelta,
}
