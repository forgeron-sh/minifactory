//! A project's event warehouse (DEC-0106): the raw tier of DEC-0090 under
//! `<project>/warehouse/`, with the server as its only writer. DuckDB reads it through
//! `minifactory-events`, which runs the `duckdb` binary, so the server links no DuckDB
//! library (a 16 minute clean build, MIS-0125).
//!
//! ```text
//! <project>/warehouse/raw/day=<date>/server-<pid>-<bits>.jsonl
//! ```

use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;

use minifactory_events::query::Table;
use minifactory_events::write::Writer;
use minifactory_events::{Event, EventsError, Warehouse as Files};
use minifactory_protocol::EventsAck;
use serde::Deserialize;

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
    inner: Mutex<Inner>,
}

struct Inner {
    writer: Writer,
    /// The `source` and `id` of every event written, read from the raw files at the first
    /// batch so that opening a project stays cheap.
    known: Option<HashSet<String>>,
}

/// The key of an event in the deduplication set. The ULID has no NUL, so two events never
/// share a key by concatenation.
fn key(source: &str, id: &str) -> String {
    format!("{source}\0{id}")
}

/// Only the two attributes deduplication reads, so a line of any other shape is skipped
/// by the reader that validated it when it was written.
#[derive(Deserialize)]
struct Identity {
    source: String,
    id: String,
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
            inner: Mutex::new(Inner {
                writer,
                known: None,
            }),
        })
    }

    pub fn files(&self) -> &Files {
        &self.files
    }

    /// Appends the events whose `source` and `id` the warehouse does not hold yet, in
    /// order, and says how many were written, held already, or refused by validation. A
    /// batch sent twice after a cut acknowledgement therefore stores once (DEC-0106).
    pub fn append_batch(&self, events: &[Event], now_ms: i64) -> Result<EventsAck, ServerError> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| EventsError::Query("the warehouse writer is poisoned".to_owned()))?;
        let Inner { writer, known } = &mut *inner;
        let known = match known {
            Some(known) => known,
            None => known.insert(self.read_known()?),
        };
        let mut ack = EventsAck::default();
        for event in events {
            if known.contains(&key(&event.source, &event.id)) {
                ack.duplicates += 1;
                continue;
            }
            match writer.append(event, now_ms) {
                Ok(()) => {
                    known.insert(key(&event.source, &event.id));
                    ack.accepted += 1;
                }
                Err(EventsError::Invalid(issue)) => {
                    ack.refused.push(format!("{}: {issue}", event.id));
                }
                Err(err) => return Err(err.into()),
            }
        }
        Ok(ack)
    }

    /// The identities in the raw files. A closed day that became Parquet is not read: an
    /// event older than its compaction, sent again, would be stored once more, and the
    /// view keeps the latest (MIS-0176 closes this with the server's own compaction).
    fn read_known(&self) -> Result<HashSet<String>, ServerError> {
        let mut known = HashSet::new();
        for file in self.files.raw_files()? {
            let text = std::fs::read_to_string(&file).map_err(ServerError::io(&file))?;
            for line in text.lines() {
                if let Ok(identity) = serde_json::from_str::<Identity>(line) {
                    known.insert(key(&identity.source, &identity.id));
                }
            }
        }
        Ok(known)
    }

    /// The answer to `sql`, which reads the view `events`.
    pub fn query(&self, sql: &str) -> Result<Table, ServerError> {
        self.files.query(sql).map_err(ServerError::from)
    }
}
