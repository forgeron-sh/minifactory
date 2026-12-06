//! `minifactory-server` (DEC-0104): the factory's state for any number of projects, one
//! SQLite database and one writer thread per project, every write judged by
//! `minifactory-model`, drive files and logs on disk, and tokens that say who may pass
//! a human gate.

pub mod alerts;
pub mod backup;
pub mod blobs;
pub mod change_flow;
pub mod checks_flow;
pub mod code;
pub mod config;
mod db;
pub mod error;
pub mod github;
pub mod http;
pub mod issues_flow;
pub mod judge;
pub mod mcp;
pub mod merge_flow;
pub mod project;
pub mod research_flow;
pub mod runs_flow;
pub mod server;
pub mod sweep;
pub mod sync;
pub mod usage;
pub mod warehouse;
pub mod writer;

pub use error::ServerError;
pub use project::{JobInfo, Project};
pub use server::{Server, Token};
pub use sync::SyncLimits;
pub use writer::{Caller, Done, FilesDone, Import, Work};
