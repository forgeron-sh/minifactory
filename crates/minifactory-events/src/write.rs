//! The write path: one writer per process, one file per writer per UTC day, append only.
//!
//! No lock is taken (DEC-0034, DEC-0090): two processes never share a file, and each
//! event is written with one `write` of a whole line on a file opened for append, so a
//! reader at worst sees a last line not yet ended, which it skips.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use minifactory_model::event::time::day_of;

use crate::{Event, EventsError, Warehouse};

pub struct Writer {
    warehouse: Warehouse,
    name: String,
    open: Option<(String, File)>,
}

impl Writer {
    /// A writer named `name`, which no other process may use: [`Writer::for_process`]
    /// makes one.
    pub fn new(warehouse: &Warehouse, name: &str) -> Self {
        Self {
            warehouse: warehouse.clone(),
            name: name.to_owned(),
            open: None,
        }
    }

    /// A writer whose name holds the host, this process's id and random bits, so that
    /// no other process on this machine or another one writes its file.
    pub fn for_process(warehouse: &Warehouse, host: &str) -> Result<Self, EventsError> {
        let mut bytes = [0_u8; 4];
        getrandom::fill(&mut bytes).map_err(|err| EventsError::Random(err.to_string()))?;
        let host: String = host
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let name = format!(
            "{host}-{}-{:08x}",
            std::process::id(),
            u32::from_le_bytes(bytes)
        );
        Ok(Self::new(warehouse, &name))
    }

    /// The file the writer appends to on `day`.
    pub fn file(&self, day: &str) -> PathBuf {
        self.warehouse
            .raw_day(day)
            .join(format!("{}.jsonl", self.name))
    }

    /// Validates `event` and appends it, as one line, to the file of the UTC day of
    /// `now_ms`.
    pub fn append(&mut self, event: &Event, now_ms: i64) -> Result<(), EventsError> {
        event.validate()?;
        let mut line = serde_json::to_string(event)?;
        line.push('\n');
        let day = day_of(now_ms);
        let file = self.file_for(&day)?;
        file.write_all(line.as_bytes())
            .map_err(EventsError::io("append to", &self.file(&day)))
    }

    fn file_for(&mut self, day: &str) -> Result<&mut File, EventsError> {
        let current = matches!(&self.open, Some((open_day, _)) if open_day == day);
        if !current {
            let path = self.file(day);
            let dir = self.warehouse.raw_day(day);
            fs::create_dir_all(&dir).map_err(EventsError::io("create", &dir))?;
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .map_err(EventsError::io("open", &path))?;
            self.open = Some((day.to_owned(), file));
        }
        let path = self.file(day);
        match &mut self.open {
            Some((_, file)) => Ok(file),
            // Set just above.
            None => Err(EventsError::Io {
                action: "open",
                path,
                cause: std::io::Error::other("no file"),
            }),
        }
    }
}
