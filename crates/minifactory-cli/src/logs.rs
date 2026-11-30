//! The log of a session (DEC-0038): what the agent wrote on stdout and stderr, kept on
//! this machine, and `minifactory logs`, which prints it.

use std::fs::{File, OpenOptions};
use std::io::{self, PipeReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use minifactory_model::SessionId;

use crate::output::warn_now;

/// The folder of the logs, under the directory every worktree of the repository shares.
pub fn path(common_dir: &Path, session: SessionId) -> PathBuf {
    common_dir
        .join("minifactory")
        .join("sessions")
        .join(format!("{session}.log"))
}

/// How much of the end of a file is read at a time.
const CHUNK: u64 = 64 * 1024;

/// The last `count` lines of the file at `path`, read from its end. A last line with no
/// newline counts as a line.
pub fn tail(path: &Path, count: usize) -> io::Result<Vec<String>> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    let mut bytes: Vec<u8> = Vec::new();
    let mut from = length;
    // One newline more than the lines wanted, so the first line kept is whole.
    while from > 0 && bytes.iter().filter(|byte| **byte == b'\n').count() <= count {
        let step = from.min(CHUNK);
        from -= step;
        file.seek(SeekFrom::Start(from))?;
        let mut chunk = vec![0; usize::try_from(step).unwrap_or(usize::MAX)];
        file.read_exact(&mut chunk)?;
        chunk.extend_from_slice(&bytes);
        bytes = chunk;
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    // Unless the whole file was read, the first piece is the end of a line cut by a chunk.
    if from > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    let first = lines.len().saturating_sub(count);
    Ok(lines
        .get(first..)
        .unwrap_or_default()
        .iter()
        .map(|line| (*line).to_owned())
        .collect())
}

/// The copy of an agent's output to its log, running until the agent's pipes close.
pub struct Capture {
    threads: Vec<JoinHandle<()>>,
}

/// How long [`Capture::finish`] waits for a pipe that stays open after the agent ended:
/// a descendant the agent left holds it.
const DRAIN: Duration = Duration::from_secs(2);

/// The log, shared by the two copiers; `None` once it cannot be written.
type Shared = Arc<Mutex<Option<File>>>;

/// Pipes the output of `command` through copiers that write each chunk, as it is read,
/// to `log` and to this process's own stdout and stderr. A log that cannot be made or
/// written is one warning on stderr, and the output is still forwarded. The pipes' write
/// ends belong to `command`: drop it once the child is spawned, or the copy never ends.
pub fn capture(command: &mut Command, log: &Path) -> Capture {
    let file = match open(log) {
        Ok(file) => Some(file),
        Err(err) => {
            warn_now(&format!(
                "cannot write the session log {}: {err}",
                log.display()
            ));
            None
        }
    };
    let shared: Shared = Arc::new(Mutex::new(file));
    let mut threads = Vec::new();
    for (stream, error) in [(Stream::Stdout, false), (Stream::Stderr, true)] {
        let Ok((reader, writer)) = io::pipe() else {
            // Without a pipe the stream stays inherited, as before.
            warn_now("cannot pipe the agent's output, so it is not copied to the session log");
            continue;
        };
        match stream {
            Stream::Stdout => command.stdout(writer),
            Stream::Stderr => command.stderr(writer),
        };
        let (shared, log) = (Arc::clone(&shared), log.to_path_buf());
        threads.push(std::thread::spawn(move || {
            copy(reader, error, &shared, &log)
        }));
    }
    Capture { threads }
}

#[derive(Clone, Copy)]
enum Stream {
    Stdout,
    Stderr,
}

fn open(log: &Path) -> io::Result<File> {
    if let Some(folder) = log.parent() {
        std::fs::create_dir_all(folder)?;
    }
    OpenOptions::new().create(true).append(true).open(log)
}

/// Reads `reader` until it closes, writing each chunk to the log and to stdout or stderr.
/// Draining never stops for a failed write: the agent must not block on a full pipe.
fn copy(mut reader: PipeReader, error: bool, shared: &Shared, log: &Path) {
    let mut buffer = vec![0; 8192];
    let mut own: Box<dyn Write> = if error {
        Box::new(io::stderr())
    } else {
        Box::new(io::stdout())
    };
    loop {
        let read = match reader.read(&mut buffer) {
            Ok(0) | Err(_) => return,
            Ok(read) => read,
        };
        let Some(chunk) = buffer.get(..read) else {
            return;
        };
        {
            let mut slot = shared.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(file) = slot.as_mut()
                && let Err(err) = file.write_all(chunk)
            {
                *slot = None;
                warn_now(&format!(
                    "cannot write the session log {}: {err}",
                    log.display()
                ));
            }
        }
        // A closed stdout or stderr is no reason to stop: the log still gets the rest.
        if own.write_all(chunk).and_then(|()| own.flush()).is_err() {
            own = Box::new(io::sink());
        }
    }
}

impl Capture {
    /// Waits for the copy to end: every byte the agent wrote is in the log after it. A
    /// pipe a descendant of the agent still holds is waited for [`DRAIN`] and then left.
    pub fn finish(self) {
        let limit = Instant::now() + DRAIN;
        for thread in self.threads {
            while !thread.is_finished() && Instant::now() < limit {
                std::thread::sleep(Duration::from_millis(10));
            }
            if thread.is_finished() {
                // A copier does not panic; a panic would have lost nothing more.
                thread.join().ok();
            }
        }
    }
}

/// `minifactory logs`.
pub fn run(
    _id: &str,
    _lines: usize,
    _follow: bool,
    _json: bool,
) -> anyhow::Result<crate::output::Output> {
    Ok(crate::output::Output::new(
        Vec::new(),
        serde_json::json!({}),
    ))
}

#[cfg(test)]
mod tests;
