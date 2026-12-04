//! Compaction and retention (DEC-0090).
//!
//! A closed day, any day before today in UTC, becomes one zstd Parquet file once DuckDB
//! reads back as many rows as the day's files hold lines; otherwise the day stays as
//! JSONL and the mismatch is logged. Past the content horizon, a compacted day is
//! rewritten without its content and with a new `recordedtime`.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use minifactory_model::event::registry::registered;
use minifactory_model::event::time::{DAY_MS, format_rfc3339, parse_day};
use serde_json::Value;

use crate::engine::Engine;
use crate::query::{literal, parquet_select, raw_select};
use crate::warehouse::{PARQUET, PARQUET_NO_CONTENT};
use crate::{Event, EventsError, Warehouse};

/// Days of content kept by default.
pub const CONTENT_DAYS: i64 = 90;

/// A day compaction left as JSONL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    pub day: String,
    /// Lines in the day's raw files, plus the rows of a Parquet file already there.
    pub expected: u64,
    /// Rows DuckDB read back.
    pub read: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Compacted {
    pub days: Vec<String>,
    pub mismatches: Vec<Mismatch>,
}

impl Warehouse {
    /// Compacts every closed day still held as JSONL. `now_ms` decides which days are
    /// closed and stamps the log.
    pub fn compact(&self, now_ms: i64) -> Result<Compacted, EventsError> {
        let today = now_ms.div_euclid(DAY_MS);
        let mut report = Compacted::default();
        for day in Self::days_in(&self.raw())? {
            if parse_day(&day).is_none_or(|number| number >= today) {
                continue;
            }
            let raw_dir = self.raw_day(&day);
            let raw = Self::files_in(&raw_dir, ".jsonl")?;
            if raw.is_empty() {
                continue;
            }
            let compacted_dir = self.compacted_day(&day);
            let existing = Self::files_in(&compacted_dir, ".parquet")?;
            let engine = Engine::default();
            let mut expected = 0;
            let mut sizes = Vec::with_capacity(raw.len());
            for file in &raw {
                sizes.push(size_of(file)?);
                expected += count_lines(file)?;
            }
            if !existing.is_empty() {
                expected += count(
                    &engine,
                    &format!("select count(*) from ({})", parquet_select(&existing)),
                )?;
            }
            let mut select = raw_select(&raw);
            if !existing.is_empty() {
                select = format!("{select} union all by name {}", parquet_select(&existing));
            }
            // A line DuckDB cannot read whole comes back with its attributes empty: it is
            // left out, so the count tells.
            let select = format!(
                "select * from ({select}) where id is not null and source is not null and type is not null and time is not null"
            );
            fs::create_dir_all(&compacted_dir)
                .map_err(EventsError::io("create", &compacted_dir))?;
            let aside = compacted_dir.join(format!("{PARQUET}.tmp"));
            copy_to_parquet(&engine, &select, &aside)?;
            let read = count(
                &engine,
                &format!(
                    "select count(*) from read_parquet({})",
                    literal(&aside.to_string_lossy())
                ),
            )?;
            if read != expected {
                fs::remove_file(&aside).map_err(EventsError::io("remove", &aside))?;
                self.log(&format!(
                    "{} day={day} stays as JSONL: {expected} lines, {read} rows read back",
                    format_rfc3339(now_ms)
                ))?;
                report.mismatches.push(Mismatch {
                    day,
                    expected,
                    read,
                });
                continue;
            }
            // The rename replaces the day's Parquet file in one step: a crash leaves the old
            // rows or the new ones, never neither.
            let target = compacted_dir.join(PARQUET);
            fs::rename(&aside, &target).map_err(EventsError::io("rename", &aside))?;
            for file in existing.iter().filter(|file| **file != target) {
                fs::remove_file(file).map_err(EventsError::io("remove", file))?;
            }
            // Only the files counted, and only if nothing was appended since: a writer
            // still on this day keeps its lines, which the next compaction merges (the
            // view keeps one row per source and id meanwhile).
            for (file, size) in raw.iter().zip(sizes) {
                if size_of(file)? == size {
                    fs::remove_file(file).map_err(EventsError::io("remove", file))?;
                }
            }
            match fs::remove_dir(&raw_dir) {
                Ok(()) => {}
                // A file appended to or created since stays, and so does its folder.
                Err(err) if err.kind() == std::io::ErrorKind::DirectoryNotEmpty => {}
                Err(err) => return Err(EventsError::io("remove", &raw_dir)(err)),
            }
            report.days.push(day);
        }
        Ok(report)
    }

    /// Rewrites every compacted day older than `content_days` without its content: the
    /// `data` fields its type marks as content and the `dataref` blob pointer. Every
    /// other attribute, number and category stays, and `recordedtime` becomes `now_ms`.
    pub fn drop_content(&self, now_ms: i64, content_days: i64) -> Result<Vec<String>, EventsError> {
        let horizon = now_ms.div_euclid(DAY_MS) - content_days;
        let mut dropped = Vec::new();
        for day in Self::days_in(&self.compacted())? {
            if parse_day(&day).is_none_or(|number| number >= horizon) {
                continue;
            }
            let dir = self.compacted_day(&day);
            let source = dir.join(PARQUET);
            if !source.is_file() {
                continue;
            }
            let engine = Engine::default();
            let rows = engine
                .table(&format!(
                    "select cast(to_json(t) as varchar) as r from ({}) as t",
                    parquet_select(std::slice::from_ref(&source))
                ))?
                .rows;
            let aside = dir.join("events.nocontent.jsonl.tmp");
            let mut out = fs::File::create(&aside).map_err(EventsError::io("create", &aside))?;
            let mut written = 0;
            for row in rows {
                let line = row.first().and_then(Value::as_str).unwrap_or("null");
                let mut event: Event = serde_json::from_str(line)?;
                strip(&mut event);
                event.recordedtime = Some(format_rfc3339(now_ms));
                let mut text = serde_json::to_string(&event)?;
                text.push('\n');
                out.write_all(text.as_bytes())
                    .map_err(EventsError::io("write", &aside))?;
                written += 1;
            }
            drop(out);
            let target_aside = dir.join(format!("{PARQUET_NO_CONTENT}.tmp"));
            copy_to_parquet(
                &engine,
                &raw_select(std::slice::from_ref(&aside)),
                &target_aside,
            )?;
            let read = count(
                &engine,
                &format!(
                    "select count(*) from read_parquet({})",
                    literal(&target_aside.to_string_lossy())
                ),
            )?;
            fs::remove_file(&aside).map_err(EventsError::io("remove", &aside))?;
            if read != written {
                fs::remove_file(&target_aside).map_err(EventsError::io("remove", &target_aside))?;
                self.log(&format!(
                    "{} day={day} keeps its content: {written} rows rewritten, {read} read back",
                    format_rfc3339(now_ms)
                ))?;
                continue;
            }
            let target = dir.join(PARQUET_NO_CONTENT);
            fs::rename(&target_aside, &target).map_err(EventsError::io("rename", &target_aside))?;
            fs::remove_file(&source).map_err(EventsError::io("remove", &source))?;
            dropped.push(day);
        }
        Ok(dropped)
    }

    fn log(&self, line: &str) -> Result<(), EventsError> {
        let path = self.compaction_log();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(EventsError::io("create", dir))?;
        }
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(EventsError::io("open", &path))?;
        file.write_all(format!("{line}\n").as_bytes())
            .map_err(EventsError::io("append to", &path))
    }
}

/// Removes the content of `event`: the keys its registered type marks, at any depth of
/// `data`, and `dataref`.
pub fn strip(event: &mut Event) {
    event.dataref = None;
    let Some(known) = registered(&event.kind) else {
        return;
    };
    if let Some(data) = &mut event.data {
        remove_keys(data, known.content);
    }
}

fn remove_keys(value: &mut Value, keys: &[&str]) {
    match value {
        Value::Object(map) => {
            map.retain(|key, _| !keys.contains(&key.as_str()));
            for item in map.values_mut() {
                remove_keys(item, keys);
            }
        }
        Value::Array(items) => {
            for item in items {
                remove_keys(item, keys);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

fn copy_to_parquet(engine: &Engine, select: &str, target: &Path) -> Result<(), EventsError> {
    engine.execute(&format!(
        "copy ({select}) to {} (format parquet, compression zstd);",
        literal(&target.to_string_lossy())
    ))
}

fn count(engine: &Engine, sql: &str) -> Result<u64, EventsError> {
    engine.count(sql)
}

fn size_of(file: &Path) -> Result<u64, EventsError> {
    fs::metadata(file)
        .map(|meta| meta.len())
        .map_err(EventsError::io("read", file))
}

/// The lines of `file` that hold something: what a writer appended.
fn count_lines(file: &PathBuf) -> Result<u64, EventsError> {
    let reader = BufReader::new(fs::File::open(file).map_err(EventsError::io("open", file))?);
    let mut lines = 0;
    for line in reader.lines() {
        if !line
            .map_err(EventsError::io("read", file))?
            .trim()
            .is_empty()
        {
            lines += 1;
        }
    }
    Ok(lines)
}
