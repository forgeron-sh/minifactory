//! The contract between `minifactory-server` and every client (DEC-0105): the commands,
//! the queries, their answers and their refusals, as serde types. JSON on the wire.
//!
//! Entities travel as the model's own types. This crate does no I/O and holds no rule:
//! the server judges every write with `minifactory-model`.

mod bundle;
mod export;
mod files;
mod job;
mod kinds;
mod message;
mod pages;
mod refusal;
mod sync;
mod tools;

pub use bundle::{Bundle, BundleError, BundleFile};
pub use export::{
    ExportManifest, ExportPage, ExportState, ExportedEvent, ExportedFile, ExportedSave,
    ExportedSetting,
};
pub use files::{
    FileChange, FileConflict, FileOutcome, FileResult, FileState, FilesAnswer, FilesBatch,
    FilesDelta, FilesRestore,
};
pub use job::{
    Claim, Claimed, Finish, InboxEntry, Job, JobScope, Lease, Outcome, PoolBusy, Release, Released,
    Usage, Waiting,
};
pub use kinds::{Definition, Entity, Event, Kind, Recorded};
pub use message::{
    Activate, Allocate, Allocated, Append, ChangeSettings, CleanDrive, Command, Create,
    CreateProject, CreateWithDrive, EndSession, EventsAck, EventsBatch, EventsQuery, EventsTable,
    GroupWrite, Logged, MintToken, Minted, Numbering, ProjectCreated, Query, Rerun, RevokeToken,
    Revoked, RunWorkflow, SaveInfo, Saved, ServerCommand, SettingsRead, SyncId, TokenKind, Version,
    Versioned, Workspace, WorkspaceFile, Written,
};
pub use pages::{
    ChunkRequest, ENTRY_COST, FileChunk, FilesPage, FilesRequest, LargeFile, PAGE_BYTES, Transfer,
    TransferError, UploadChunk, chunk_of, chunks_of, hash_of,
};
pub use refusal::Refusal;
pub use sync::{ClientMessage, Delta, ServerMessage, SyncGroup};
pub use tools::{Call, TOOLS, Tool};

/// The version of this contract. Raised when a message changes in a way an older client
/// cannot read (DEC-0105).
pub const PROTOCOL_VERSION: u32 = 1;

/// The HTTP header a client names its protocol version in.
pub const VERSION_HEADER: &str = "minifactory-protocol";
