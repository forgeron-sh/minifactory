//! Where the warehouse keeps its files, under one root the caller gives:
//!
//! - `raw/day=<date>/<writer>.jsonl`: what writers append, one file per writer per day;
//! - `compacted/day=<date>/events.parquet`: a closed day, once its row count is checked;
//!   `events.nocontent.parquet` once its content is dropped;
//! - `key`: the HMAC key of joinable identifiers;
//! - `alerts.json`: the state of the alert rules;
//! - `compaction.log`: the days compaction left alone, and why.

use std::fs;
use std::path::{Path, PathBuf};

use crate::EventsError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warehouse {
    root: PathBuf,
}

pub(crate) const PARQUET: &str = "events.parquet";
pub(crate) const PARQUET_NO_CONTENT: &str = "events.nocontent.parquet";

impl Warehouse {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn raw(&self) -> PathBuf {
        self.root.join("raw")
    }

    pub fn compacted(&self) -> PathBuf {
        self.root.join("compacted")
    }

    pub fn raw_day(&self, day: &str) -> PathBuf {
        self.raw().join(format!("day={day}"))
    }

    pub fn compacted_day(&self, day: &str) -> PathBuf {
        self.compacted().join(format!("day={day}"))
    }

    pub fn compaction_log(&self) -> PathBuf {
        self.root.join("compaction.log")
    }

    pub fn alert_state(&self) -> PathBuf {
        self.root.join("alerts.json")
    }

    /// The days under `dir`, from their `day=<date>` folders, in date order.
    pub(crate) fn days_in(dir: &Path) -> Result<Vec<String>, EventsError> {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(EventsError::io("read", dir)(err)),
        };
        let mut days = Vec::new();
        for entry in entries {
            let entry = entry.map_err(EventsError::io("read", dir))?;
            let name = entry.file_name();
            if let Some(day) = name.to_str().and_then(|name| name.strip_prefix("day="))
                && minifactory_model::event::time::parse_day(day).is_some()
            {
                days.push(day.to_owned());
            }
        }
        days.sort();
        Ok(days)
    }

    /// The files of `dir` whose name ends with `suffix`, in name order.
    pub(crate) fn files_in(dir: &Path, suffix: &str) -> Result<Vec<PathBuf>, EventsError> {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(EventsError::io("read", dir)(err)),
        };
        let mut files = Vec::new();
        for entry in entries {
            let entry = entry.map_err(EventsError::io("read", dir))?;
            let path = entry.path();
            if path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with(suffix))
            {
                files.push(path);
            }
        }
        files.sort();
        Ok(files)
    }

    /// Every raw file, every day, in name order.
    pub fn raw_files(&self) -> Result<Vec<PathBuf>, EventsError> {
        let mut files = Vec::new();
        for day in Self::days_in(&self.raw())? {
            files.extend(Self::files_in(&self.raw_day(&day), ".jsonl")?);
        }
        Ok(files)
    }

    /// Every compacted file, every day.
    pub(crate) fn parquet_files(&self) -> Result<Vec<PathBuf>, EventsError> {
        let mut files = Vec::new();
        for day in Self::days_in(&self.compacted())? {
            files.extend(Self::files_in(&self.compacted_day(&day), ".parquet")?);
        }
        Ok(files)
    }
}
