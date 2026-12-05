//! The spool: where a machine keeps the events it has scrubbed until the server has
//! acknowledged them (DEC-0106).
//!
//! One run of a source makes one closed file, written whole under a temporary name and
//! renamed, so the sender never reads half a batch. File names sort in the order the
//! files were made, which is the order the server must receive them in.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::write::Writer;
use crate::{Event, EventsError};

const EXTENSION: &str = "jsonl";

/// Where an adapter's events go once they are scrubbed and wrapped.
pub trait Sink {
    fn append(&mut self, event: &Event, now_ms: i64) -> Result<(), EventsError>;
}

impl Sink for Writer {
    fn append(&mut self, event: &Event, now_ms: i64) -> Result<(), EventsError> {
        Writer::append(self, event, now_ms)
    }
}

/// Events waiting to become one closed spool file.
#[derive(Debug)]
pub struct Spool {
    dir: PathBuf,
    pending: Vec<Event>,
}

impl Spool {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            pending: Vec::new(),
        }
    }

    /// Writes what was appended as one closed file at `now_ms`, and says which. Nothing
    /// is written when nothing was appended.
    pub fn close(&mut self, now_ms: i64) -> Result<Option<PathBuf>, EventsError> {
        if self.pending.is_empty() {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        for event in &self.pending {
            serde_json::to_writer(&mut bytes, event)?;
            bytes.push(b'\n');
        }
        fs::create_dir_all(&self.dir).map_err(EventsError::io("create", &self.dir))?;
        let mut random = [0_u8; 4];
        getrandom::fill(&mut random).map_err(|err| EventsError::Random(err.to_string()))?;
        let stem = format!("{:013}-{:08x}", now_ms.max(0), u32::from_le_bytes(random));
        let partial = self.dir.join(format!("{stem}.part"));
        let closed = self.dir.join(format!("{stem}.{EXTENSION}"));
        let mut file = fs::File::create(&partial).map_err(EventsError::io("create", &partial))?;
        file.write_all(&bytes)
            .and_then(|()| file.sync_all())
            .map_err(EventsError::io("write", &partial))?;
        fs::rename(&partial, &closed).map_err(EventsError::io("rename", &partial))?;
        self.pending.clear();
        Ok(Some(closed))
    }
}

impl Sink for Spool {
    /// Validates `event` and keeps it for [`Spool::close`]: the server would refuse it
    /// anyway, and the run should say so while it can still name the source.
    fn append(&mut self, event: &Event, _now_ms: i64) -> Result<(), EventsError> {
        event.validate()?;
        self.pending.push(event.clone());
        Ok(())
    }
}

/// The closed files of `dir`, oldest first. A directory that does not exist is empty.
pub fn closed(dir: &Path) -> Result<Vec<PathBuf>, EventsError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(EventsError::io("read", dir)(err)),
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.map_err(EventsError::io("read", dir))?.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some(EXTENSION) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// The events of one closed file.
pub fn read(path: &Path) -> Result<Vec<Event>, EventsError> {
    let text = fs::read_to_string(path).map_err(EventsError::io("read", path))?;
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).map_err(EventsError::from))
        .collect()
}

/// Removes a file the server acknowledged.
pub fn remove(path: &Path) -> Result<(), EventsError> {
    fs::remove_file(path).map_err(EventsError::io("remove", path))
}

#[cfg(test)]
mod tests {
    use minifactory_model::event::Envelope;

    use super::*;

    fn event(n: u128) -> Event {
        Envelope::new(
            crate::Ulid::from_parts(1_796_464_800_000, n),
            "test://a",
            "test.event.v1",
            "2026-12-05T10:00:00Z",
        )
    }

    #[test]
    fn closed_files_come_back_oldest_first_and_whole() {
        let dir = tempfile::tempdir().unwrap();
        let mut spool = Spool::new(dir.path().join("spool"));
        assert_eq!(spool.close(1).unwrap(), None);
        spool.append(&event(1), 0).unwrap();
        spool.append(&event(2), 0).unwrap();
        let first = spool.close(10).unwrap().unwrap();
        spool.append(&event(3), 0).unwrap();
        let second = spool.close(20).unwrap().unwrap();
        let files = closed(&dir.path().join("spool")).unwrap();
        assert_eq!(files, vec![first.clone(), second]);
        assert_eq!(read(&first).unwrap().len(), 2);
        remove(&first).unwrap();
        assert_eq!(closed(&dir.path().join("spool")).unwrap().len(), 1);
    }

    #[test]
    fn an_invalid_event_is_refused_before_it_is_spooled() {
        let dir = tempfile::tempdir().unwrap();
        let mut spool = Spool::new(dir.path());
        let mut bad = event(1);
        bad.source = String::new();
        assert!(spool.append(&bad, 0).is_err());
        assert_eq!(spool.close(1).unwrap(), None);
    }
}
