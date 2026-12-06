//! Loading a drive without sending it whole (DEC-0117): the first load is a series of pages,
//! each under a size the protocol sets, and a file larger than a page crosses in numbered
//! chunks that the receiver reassembles and checks by hash. The socket carries 1 MiB a
//! message, so these sizes keep a page, in base64 and JSON, well under it.

use std::collections::BTreeMap;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use minifactory_model::{DriveId, Role, SessionId};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};

use crate::files::{FileConflict, FileState};

/// The bytes of content in a page, and in a chunk. A file above it crosses in chunks.
pub const PAGE_BYTES: usize = 256 * 1024;

/// What an entry costs a page besides its content: its path, its version and the JSON around
/// them. Counted per file so a drive of many empty files still fills pages.
pub const ENTRY_COST: usize = 512;

mod bytes {
    use super::*;

    pub fn serialize<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&STANDARD.encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        let text = String::deserialize(deserializer)?;
        STANDARD.decode(text).map_err(serde::de::Error::custom)
    }
}

/// Asks for a page of a drive's files, in path order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilesRequest {
    pub drive: DriveId,
    pub session: SessionId,
    pub actor: Role,
    /// The `syncId` the session last applied for this drive; none asks for every live file.
    #[serde(default)]
    pub since: Option<u64>,
    /// The `next` of the previous page; none asks for the first.
    #[serde(default)]
    pub after: Option<String>,
}

/// A file too large for a page: it crosses in `chunks` chunks and is checked against `hash`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LargeFile {
    pub path: String,
    pub version: u64,
    pub size: u64,
    pub chunks: u32,
    /// SHA-256 of the whole content, in lowercase hex.
    pub hash: String,
}

/// One page. The files of a drive that changed after `since`, in path order after the
/// request's `after`, with the large ones named for their chunks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilesPage {
    pub drive: DriveId,
    /// The `syncId` the server was at when it built this page. The first page's is what a
    /// loader passes as `since` to catch up on what changed during the load.
    pub sync_id: u64,
    pub files: Vec<FileState>,
    pub large: Vec<LargeFile>,
    /// The conflicts after `since`, on the last page only.
    pub conflicts: Vec<FileConflict>,
    /// The `after` of the next request; none on the last page.
    pub next: Option<String>,
}

/// Asks for one chunk of a large file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkRequest {
    pub drive: DriveId,
    pub session: SessionId,
    pub actor: Role,
    pub path: String,
    pub version: u64,
    pub index: u32,
}

/// One numbered chunk of a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChunk {
    pub drive: DriveId,
    pub path: String,
    pub version: u64,
    pub index: u32,
    pub chunks: u32,
    #[serde(with = "bytes")]
    pub content: Vec<u8>,
}

/// One numbered chunk of a file a session sends, too large for the batch's message. The
/// chunks are staged on the connection and the file joins the batch with the same `batch`
/// as one more change, with the `base` named here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadChunk {
    pub batch: String,
    pub path: String,
    /// The version the sender started from, as in a [`crate::FileChange`].
    #[serde(default)]
    pub base: Option<u64>,
    pub index: u32,
    pub chunks: u32,
    /// The size and SHA-256 (lowercase hex) of the whole content.
    pub size: u64,
    pub hash: String,
    #[serde(with = "bytes")]
    pub content: Vec<u8>,
}

/// How many chunks a file of `size` bytes crosses in.
pub fn chunks_of(size: u64) -> u32 {
    let page = u64::try_from(PAGE_BYTES).unwrap_or(u64::MAX);
    u32::try_from(size.div_ceil(page)).unwrap_or(u32::MAX)
}

/// The bytes of chunk `index` of `content`, empty past the end.
pub fn chunk_of(content: &[u8], index: u32) -> &[u8] {
    let start = usize::try_from(index)
        .ok()
        .and_then(|index| index.checked_mul(PAGE_BYTES))
        .unwrap_or(usize::MAX)
        .min(content.len());
    let end = start.saturating_add(PAGE_BYTES).min(content.len());
    content.get(start..end).unwrap_or_default()
}

/// SHA-256 in lowercase hex.
pub fn hash_of(content: &[u8]) -> String {
    Sha256::digest(content)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum TransferError {
    #[error("{path}: chunk {index} is not part of this transfer")]
    Foreign { path: String, index: u32 },
    #[error("{path}: chunk {index} never arrived")]
    Missing { path: String, index: u32 },
    #[error("{path}: the chunks do not add up to the file the server named")]
    Hash { path: String },
}

/// A large file being reassembled. A chunk that arrives twice is kept once; a chunk that
/// never arrives, or content that does not match the hash, fails the transfer by naming the
/// file.
#[derive(Debug)]
pub struct Transfer {
    file: LargeFile,
    parts: BTreeMap<u32, Vec<u8>>,
}

impl Transfer {
    pub fn new(file: LargeFile) -> Self {
        Self {
            file,
            parts: BTreeMap::new(),
        }
    }

    pub fn path(&self) -> &str {
        &self.file.path
    }

    /// The chunks still to ask for, in order.
    pub fn missing(&self) -> Vec<u32> {
        (0..self.file.chunks)
            .filter(|index| !self.parts.contains_key(index))
            .collect()
    }

    pub fn accept(&mut self, chunk: FileChunk) -> Result<(), TransferError> {
        if chunk.path != self.file.path
            || chunk.version != self.file.version
            || chunk.chunks != self.file.chunks
            || chunk.index >= self.file.chunks
        {
            return Err(TransferError::Foreign {
                path: chunk.path,
                index: chunk.index,
            });
        }
        self.parts.entry(chunk.index).or_insert(chunk.content);
        Ok(())
    }

    pub fn finish(self) -> Result<Vec<u8>, TransferError> {
        if let Some(index) = self.missing().first() {
            return Err(TransferError::Missing {
                path: self.file.path,
                index: *index,
            });
        }
        let content: Vec<u8> = self.parts.into_values().flatten().collect();
        if hash_of(&content) != self.file.hash {
            return Err(TransferError::Hash {
                path: self.file.path,
            });
        }
        Ok(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn large(content: &[u8]) -> LargeFile {
        LargeFile {
            path: "big.md".to_owned(),
            version: 7,
            size: content.len() as u64,
            chunks: chunks_of(content.len() as u64),
            hash: hash_of(content),
        }
    }

    fn chunk(content: &[u8], index: u32) -> FileChunk {
        FileChunk {
            drive: DriveId::new(1),
            path: "big.md".to_owned(),
            version: 7,
            index,
            chunks: chunks_of(content.len() as u64),
            content: chunk_of(content, index).to_vec(),
        }
    }

    fn five_mib() -> Vec<u8> {
        (0..5 * 1024 * 1024u32).map(|n| (n % 251) as u8).collect()
    }

    #[test]
    fn chunks_reassemble_to_the_same_hash_and_a_repeated_chunk_is_ignored() {
        let content = five_mib();
        let mut transfer = Transfer::new(large(&content));
        assert_eq!(transfer.missing().len(), 20);
        for index in (0..20).rev() {
            transfer.accept(chunk(&content, index)).unwrap();
            transfer.accept(chunk(&content, index)).unwrap();
        }
        assert!(transfer.missing().is_empty());
        assert_eq!(transfer.finish().unwrap(), content);
    }

    #[test]
    fn a_missing_chunk_fails_the_transfer_and_names_the_file() {
        let content = five_mib();
        let mut transfer = Transfer::new(large(&content));
        for index in (0..20).filter(|index| *index != 11) {
            transfer.accept(chunk(&content, index)).unwrap();
        }
        let error = transfer.finish().unwrap_err();
        assert_eq!(
            error,
            TransferError::Missing {
                path: "big.md".to_owned(),
                index: 11
            }
        );
        assert!(error.to_string().contains("big.md"));
    }

    #[test]
    fn a_chunk_that_changed_on_the_way_fails_the_hash_and_a_foreign_chunk_is_refused() {
        let content = five_mib();
        let mut transfer = Transfer::new(large(&content));
        for index in 0..20 {
            let mut one = chunk(&content, index);
            if index == 3 {
                one.content[0] ^= 1;
            }
            transfer.accept(one).unwrap();
        }
        assert_eq!(
            transfer.finish().unwrap_err(),
            TransferError::Hash {
                path: "big.md".to_owned()
            }
        );
        let mut transfer = Transfer::new(large(&content));
        let mut other = chunk(&content, 0);
        other.version = 8;
        assert!(matches!(
            transfer.accept(other),
            Err(TransferError::Foreign { .. })
        ));
        assert!(matches!(
            transfer.accept(chunk(&content, 20)),
            Err(TransferError::Foreign { .. })
        ));
    }
}
