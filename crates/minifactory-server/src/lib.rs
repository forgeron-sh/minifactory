//! `minifactory-server` (DEC-0104): the factory's state for any number of projects, one
//! SQLite database and one writer thread per project, every write judged by
//! `minifactory-model`, drive files and logs on disk, and tokens that say who may pass
//! a human gate.

pub mod backup;
pub mod blobs;
pub mod config;
mod db;
pub mod error;
pub mod http;
pub mod judge;
pub mod mcp;
pub mod project;
pub mod server;
pub mod sync;
#[cfg(feature = "warehouse")]
pub mod warehouse;
pub mod writer;

pub use error::ServerError;
pub use project::Project;
pub use server::{Server, Token};
pub use sync::SyncLimits;
pub use writer::{Caller, Done, Work};
