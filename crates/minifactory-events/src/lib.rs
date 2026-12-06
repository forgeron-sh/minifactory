//! Minifactory's local warehouse of events (DEC-0090).
//!
//! Events are appended as JSONL, one file per writer per UTC day, with no lock; secrets
//! are masked before a line is written; a closed day becomes one zstd Parquet file; and
//! every read is SQL through the DuckDB command line over the files. Every path is a parameter: nothing
//! here decides where the user's directories are.

pub mod alert;
pub mod claude_code_source;
pub mod cli_source;
pub mod compact;
pub mod engine;
mod error;
pub mod git_source;
pub mod otlp;
pub mod query;
pub mod scrub;
pub mod session_cost;
pub mod source;
pub mod spool;
pub mod transcript_source;
pub mod usage;
pub mod views;
pub mod warehouse;
pub mod write;

pub use error::EventsError;
pub use minifactory_model::event::{Actor, Envelope, Ulid};
pub use warehouse::Warehouse;

/// An event as the warehouse holds it: the payload is any JSON value.
pub type Event = Envelope<serde_json::Value>;

/// A ULID for `ms` with fresh random bits.
pub fn new_id(ms: i64) -> Result<Ulid, EventsError> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|err| EventsError::Random(err.to_string()))?;
    Ok(Ulid::from_parts(
        u64::try_from(ms).unwrap_or(0),
        u128::from_le_bytes(bytes),
    ))
}
