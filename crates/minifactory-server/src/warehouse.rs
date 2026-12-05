//! A project's event warehouse (DEC-0106): the raw tier of DEC-0090 under
//! `<project>/warehouse/`, with the server as its only writer. DuckDB reads it through
//! `minifactory-events`, which runs the `duckdb` binary, so the server links no DuckDB
//! library (a 16 minute clean build, MIS-0125).
//!
//! ```text
//! <project>/warehouse/raw/day=<date>/server-<pid>-<bits>.jsonl
//! ```

use std::path::Path;
use std::sync::Mutex;

use minifactory_events::query::Table;
use minifactory_events::write::Writer;
use minifactory_events::{Event, EventsError, Warehouse as Files};

use crate::error::ServerError;

pub(crate) const DIR: &str = "warehouse";

/// The server's own writer is named after this host label so that, if a second process
/// ever opened the same project, the two would not share a file.
const WRITER: &str = "server";

pub struct Warehouse {
    files: Files,
    // `Writer` appends to a file it owns, so one lock makes the server the only writer
    // of the project's warehouse, apart from the state's writer: telemetry never delays a
    // mission's write.
    writer: Mutex<Writer>,
}

impl Warehouse {
    /// Creates `warehouse/raw/` under a project's directory, or opens it if it exists.
    pub fn open(project: &Path) -> Result<Self, ServerError> {
        let files = Files::new(project.join(DIR));
        let raw = files.raw();
        std::fs::create_dir_all(&raw).map_err(ServerError::io(&raw))?;
        let writer = Writer::for_process(&files, WRITER)?;
        Ok(Self {
            files,
            writer: Mutex::new(writer),
        })
    }

    pub fn files(&self) -> &Files {
        &self.files
    }

    /// Validates `event` and appends it. An event of a `source` and `id` already held is
    /// one event at read time (the view keeps the latest), so a resent batch is safe.
    pub fn append(&self, event: &Event, now_ms: i64) -> Result<(), ServerError> {
        let mut writer = self
            .writer
            .lock()
            .map_err(|_| EventsError::Query("the warehouse writer is poisoned".to_owned()))?;
        writer.append(event, now_ms).map_err(ServerError::from)
    }

    /// The answer to `sql`, which reads the view `events`.
    pub fn query(&self, sql: &str) -> Result<Table, ServerError> {
        self.files.query(sql).map_err(ServerError::from)
    }
}
