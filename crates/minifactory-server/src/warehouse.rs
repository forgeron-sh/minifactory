//! A project's event warehouse (DEC-0106): the raw tier of DEC-0090 under
//! `<project>/warehouse/`, with the server as its only writer. DuckDB reads it through
//! `minifactory-events`, which runs the `duckdb` binary, so the server links no DuckDB
//! library (a 16 minute clean build, MIS-0125). A query a client sends runs on a
//! read-only, locked connection and is stopped at a time limit; the closed days are
//! compacted into Parquet by the server itself.
//!
//! ```text
//! <project>/warehouse/raw/day=<date>/server-<pid>-<bits>.jsonl
//! <project>/warehouse/compacted/day=<date>/events.parquet
//! ```

use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use minifactory_events::compact::{CONTENT_DAYS, Compacted};
use minifactory_events::query::Table;
use minifactory_events::write::Writer;
use minifactory_events::{Event, EventsError, Warehouse as Files};
use minifactory_protocol::EventsAck;
use serde::Deserialize;
use serde_json::Value;

use crate::alerts::{AlertRun, Alerts};
use crate::error::ServerError;

pub(crate) const DIR: &str = "warehouse";

/// How long a client's query may run: the answer to a view is a scan of the project's
/// files, and nothing a person waits for takes longer.
/// How long the identities of the compacted days may take to read.
const KNOWN_LIMIT: Duration = Duration::from_secs(300);

pub const QUERY_LIMIT: Duration = Duration::from_secs(30);

/// The server's own writer is named after this host label so that, if a second process
/// ever opened the same project, the two would not share a file.
const WRITER: &str = "server";

#[derive(Clone)]
pub struct Warehouse {
    files: Files,
    // `Writer` appends to a file it owns, so one lock makes the server the only writer
    // of the project's warehouse, apart from the state's writer: telemetry never delays a
    // mission's write.
    inner: std::sync::Arc<Mutex<Inner>>,
    alerts: std::sync::Arc<Alerts>,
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
        let alerts = std::sync::Arc::new(Alerts::new(project, files.clone()));
        Ok(Self {
            files,
            alerts,
            inner: std::sync::Arc::new(Mutex::new(Inner {
                writer,
                known: None,
            })),
        })
    }

    /// Evaluates the project's alert rules now, and says what it did (MIS-0259).
    pub fn evaluate_alerts(&self, now_ms: i64) -> Result<AlertRun, ServerError> {
        self.alerts.run(now_ms)
    }

    /// Evaluates the alert rules on a thread of its own, so that the batch just appended
    /// does not wait for them.
    pub fn evaluate_later(&self, now_ms: i64) {
        self.alerts.run_later(now_ms);
    }

    /// Waits until no evaluation runs, up to `limit`, and says whether none does.
    pub fn wait_for_alerts(&self, limit: Duration) -> bool {
        self.alerts.wait(limit)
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

    /// The identities the warehouse holds: the raw files, and the compacted days too, so
    /// an old event sent again after its day became Parquet is a duplicate, not a second
    /// row.
    fn read_known(&self) -> Result<HashSet<String>, ServerError> {
        let mut known = HashSet::new();
        for file in self.files.raw_files()? {
            let text = match std::fs::read_to_string(&file) {
                Ok(text) => text,
                // Compacted since it was listed: the Parquet read below holds its rows.
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
                Err(err) => return Err(ServerError::io(&file)(err)),
            };
            for line in text.lines() {
                if let Ok(identity) = serde_json::from_str::<Identity>(line) {
                    known.insert(key(&identity.source, &identity.id));
                }
            }
        }
        if !self.files.parquet_files()?.is_empty() {
            // Bounded, because the writer's lock is held meanwhile.
            let table = self
                .files
                .connect()?
                .with_limit(KNOWN_LIMIT)
                .table("select source, id from events")?;
            for row in &table.rows {
                if let [Value::String(source), Value::String(id)] = row.as_slice() {
                    known.insert(key(source, id));
                }
            }
        }
        Ok(known)
    }

    /// The answer to `sql`, which reads the view `events`, within [`QUERY_LIMIT`].
    pub fn query(&self, sql: &str) -> Result<Table, ServerError> {
        self.query_within(sql, QUERY_LIMIT)
    }

    /// The answer to `sql` on a connection that can only read this warehouse's files, and
    /// that is stopped after `limit`.
    pub fn query_within(&self, sql: &str, limit: Duration) -> Result<Table, ServerError> {
        Ok(self.files.query_readonly(sql, limit)?)
    }

    /// The nightly work of DEC-0090 on the server's own warehouse: closed days become
    /// Parquet, and content older than the horizon is dropped. Appends go on meanwhile:
    /// compaction only keeps the raw files it counted.
    pub fn compact(&self, now_ms: i64) -> Result<Compacted, ServerError> {
        let compacted = self.files.compact(now_ms)?;
        self.files.drop_content(now_ms, CONTENT_DAYS)?;
        Ok(compacted)
    }
}

/// Compacts the warehouse of `project` every `every`, from the first tick on, so a server
/// that restarts often still closes its days. A failure is said once on stderr and the next
/// tick tries again.
pub fn compact_every(
    project: std::sync::Arc<crate::Project>,
    every: Duration,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut ticks = tokio::time::interval(every);
        loop {
            ticks.tick().await;
            let project = std::sync::Arc::clone(&project);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .ok()
                .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
                .unwrap_or(0);
            let done = tokio::task::spawn_blocking(move || project.warehouse().compact(now)).await;
            match done {
                Ok(Ok(compacted)) => {
                    for mismatch in &compacted.mismatches {
                        eprintln!(
                            "warehouse: day={} stays as JSONL, see compaction.log",
                            mismatch.day
                        );
                    }
                }
                Ok(Err(err)) => eprintln!("warehouse: {err}"),
                Err(err) => eprintln!("warehouse: {err}"),
            }
        }
    })
}
