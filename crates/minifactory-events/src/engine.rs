//! DuckDB, through its command line (DEC-0090's fallback): MIS-0125 measured the bundled
//! library at a 16-minute clean build, rebuilt for each feature set of the workspace, so
//! the warehouse runs the `duckdb` binary found on `PATH` instead.
//!
//! Each call starts one process on an in-memory database, feeds it the SQL on standard
//! input and reads its JSON output: no state is shared between calls, and no database
//! file is ever written, so any number of processes may read the warehouse at once.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::EventsError;
use crate::query::Table;

/// The binary's name on `PATH`.
#[cfg(windows)]
const BINARY: &str = "duckdb.exe";
#[cfg(not(windows))]
const BINARY: &str = "duckdb";

/// Where to get the binary, for the refusal when it is missing.
pub const INSTALL: &str =
    "install the DuckDB command line, https://duckdb.org/docs/installation, and put duckdb on PATH";

/// A DuckDB command line with SQL run before every script, such as the view `events`.
#[derive(Debug, Clone, Default)]
pub struct Engine {
    prelude: String,
    /// How long one call may run before the process is killed.
    limit: Option<Duration>,
}

/// The binary on `PATH`.
pub fn locate() -> Result<PathBuf, EventsError> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .map(|dir| dir.join(BINARY))
        .find(|candidate| candidate.is_file())
        .ok_or(EventsError::NoDuckDb)
}

/// An empty file for `-init`, so that the user's `~/.duckdbrc` changes no answer.
fn empty_init() -> Result<PathBuf, EventsError> {
    let path = std::env::temp_dir().join("minifactory-events-duckdbrc");
    if std::fs::metadata(&path).map(|meta| meta.len()).ok() != Some(0) {
        std::fs::write(&path, b"").map_err(EventsError::io("write", &path))?;
    }
    Ok(path)
}

impl Engine {
    pub fn with_prelude(prelude: String) -> Self {
        Self {
            prelude,
            limit: None,
        }
    }

    /// Stops any call that runs longer than `limit`, so one query cannot hold the server.
    #[must_use]
    pub fn with_limit(mut self, limit: Duration) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Runs `sql` after the prelude and returns each result the binary printed, one JSON
    /// array per statement that returns rows.
    pub fn script(&self, sql: &str) -> Result<Vec<Value>, EventsError> {
        let binary = locate()?;
        let init = empty_init()?;
        let mut child = Command::new(&binary)
            .arg("-json")
            .arg("-bail")
            .arg("-init")
            .arg(&init)
            // An agent's environment turns on a mode that changes what is printed.
            .env_remove("AI_AGENT")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(EventsError::io("run", &binary))?;
        let script = format!("{}\n{sql}\n", self.prelude);
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(script.as_bytes())
                .map_err(EventsError::io("write to", &binary))?;
        }
        let stdout = drain(child.stdout.take());
        let stderr = drain(child.stderr.take());
        let started = Instant::now();
        let status = loop {
            match child.try_wait().map_err(EventsError::io("run", &binary))? {
                Some(status) => break status,
                None => {
                    if let Some(limit) = self.limit
                        && started.elapsed() >= limit
                    {
                        child.kill().map_err(EventsError::io("stop", &binary))?;
                        child.wait().map_err(EventsError::io("stop", &binary))?;
                        return Err(EventsError::Timeout(limit));
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        };
        let stdout = stdout.join().unwrap_or_default();
        let stderr = stderr.join().unwrap_or_default();
        if !status.success() {
            let stderr = String::from_utf8_lossy(&stderr);
            let first = stderr
                .lines()
                .find(|line| !line.trim().is_empty())
                .unwrap_or("duckdb failed with no message");
            return Err(EventsError::Query(first.trim().to_owned()));
        }
        serde_json::Deserializer::from_slice(&stdout)
            .into_iter::<Value>()
            .collect::<Result<Vec<_>, _>>()
            .map_err(EventsError::from)
    }

    /// Runs statements that return nothing to read.
    pub fn execute(&self, sql: &str) -> Result<(), EventsError> {
        self.script(sql).map(|_| ())
    }

    /// The answer to one query: its columns in order and each row as JSON values.
    pub fn table(&self, sql: &str) -> Result<Table, EventsError> {
        let sql = sql.trim().trim_end_matches(';').trim();
        let results = self.script(&format!(
            "describe select * from ({sql});\nselect cast(to_json(t) as varchar) as r from ({sql}) as t;"
        ))?;
        let mut results = results.into_iter();
        let columns: Vec<String> = rows_of(results.next())
            .iter()
            .filter_map(|row| row.get("column_name").and_then(Value::as_str))
            .map(str::to_owned)
            .collect();
        let mut rows = Vec::new();
        for row in rows_of(results.next()) {
            let text = row.get("r").and_then(Value::as_str).unwrap_or("null");
            let value: Value = serde_json::from_str(text)?;
            rows.push(
                columns
                    .iter()
                    .map(|column| value.get(column).cloned().unwrap_or(Value::Null))
                    .collect(),
            );
        }
        Ok(Table { columns, rows })
    }

    /// The first value of the first row of `sql`, as a count.
    pub fn count(&self, sql: &str) -> Result<u64, EventsError> {
        let table = self.table(sql)?;
        Ok(table
            .rows
            .first()
            .and_then(|row| row.first())
            .and_then(Value::as_u64)
            .unwrap_or(0))
    }
}

/// Reads a pipe on its own thread, so a full pipe never blocks the process that fills it.
fn drain(pipe: Option<impl Read + Send + 'static>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            // A pipe that breaks leaves what was read; the exit status tells the rest.
            if pipe.read_to_end(&mut bytes).is_err() {
                bytes.clear();
            }
        }
        bytes
    })
}

fn rows_of(result: Option<Value>) -> Vec<Value> {
    match result {
        Some(Value::Array(rows)) => rows,
        Some(_) | None => Vec::new(),
    }
}
