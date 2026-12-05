//! A project's event warehouse (DEC-0106): a DuckDB database in the project's directory,
//! written only by the server, beside the raw tier of DEC-0090 as files.
//!
//! ```text
//! <project>/warehouse/raw/          raw events, JSONL per day, from which the database
//!                                   can always be rebuilt
//! <project>/warehouse/warehouse.duckdb
//! ```

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use duckdb::{Connection, params};

use crate::error::ServerError;

pub(crate) const DIR: &str = "warehouse";
const RAW: &str = "raw";
const DATABASE: &str = "warehouse.duckdb";

/// The columns every source shares; what a source adds stays in `content`.
const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS events (
    source  VARCHAR NOT NULL,
    id      VARCHAR NOT NULL,
    happened_at BIGINT NOT NULL,
    content JSON    NOT NULL,
    PRIMARY KEY (source, id)
)";

/// One event as the server stores it. `source` and `id` identify it for deduplication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawEvent {
    pub source: String,
    pub id: String,
    /// Unix seconds.
    pub at: i64,
    /// A JSON text.
    pub content: String,
}

/// DuckDB lets one process write a database file and the server is that process, so one
/// connection behind a lock is the project's only writer. Telemetry has its own, apart
/// from the state's, so it never delays a mission's write.
pub struct Warehouse {
    path: PathBuf,
    writer: Mutex<Connection>,
}

fn duck(path: &Path) -> impl FnOnce(duckdb::Error) -> ServerError {
    let path = path.to_owned();
    move |err| ServerError::Warehouse {
        path,
        message: err.to_string(),
    }
}

impl Warehouse {
    /// Creates `warehouse/raw/` and the database under a project's directory, or opens
    /// them if they exist.
    pub fn open(project: &Path) -> Result<Self, ServerError> {
        let root = project.join(DIR);
        let raw = root.join(RAW);
        fs::create_dir_all(&raw).map_err(ServerError::io(&raw))?;
        let path = root.join(DATABASE);
        let connection = Connection::open(&path).map_err(duck(&path))?;
        connection.execute_batch(SCHEMA).map_err(duck(&path))?;
        Ok(Self {
            path,
            writer: Mutex::new(connection),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Stores events, skipping those whose `source` and `id` are already held, and
    /// returns how many were new.
    pub fn insert(&self, events: &[RawEvent]) -> Result<usize, ServerError> {
        let connection = self.writer.lock().map_err(|_| ServerError::Warehouse {
            path: self.path.clone(),
            message: "the warehouse's writer is poisoned".to_owned(),
        })?;
        let mut added = 0;
        // One commit for the batch, so it is stored whole or not at all.
        let batch = connection
            .unchecked_transaction()
            .map_err(duck(&self.path))?;
        let mut insert = batch
            .prepare(
                "INSERT INTO events (source, id, happened_at, content) VALUES (?, ?, ?, ?)
                 ON CONFLICT DO NOTHING",
            )
            .map_err(duck(&self.path))?;
        for event in events {
            added += insert
                .execute(params![event.source, event.id, event.at, event.content])
                .map_err(duck(&self.path))?;
        }
        drop(insert);
        batch.commit().map_err(duck(&self.path))?;
        Ok(added)
    }

    /// How many events the warehouse holds.
    pub fn count(&self) -> Result<u64, ServerError> {
        let connection = self.writer.lock().map_err(|_| ServerError::Warehouse {
            path: self.path.clone(),
            message: "the warehouse's writer is poisoned".to_owned(),
        })?;
        connection
            .query_row("SELECT count(*) FROM events", [], |row| row.get(0))
            .map_err(duck(&self.path))
    }
}
