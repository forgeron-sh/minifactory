//! The log of a session (DEC-0038): what the agent wrote on stdout and stderr, kept on
//! this machine, and `minifactory logs`, which prints it.

use std::fs::{File, OpenOptions};
use std::io::{self, PipeReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::state::Store;
use anyhow::Result;
use minifactory_model::{EntityId, Session, SessionId, SessionState};
use serde_json::json;

use crate::failure::Failure;
use crate::output::{Output, warn_now};
use crate::shown;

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
    tail_within(&mut file, length, count)
}

/// [`tail`] of the first `length` bytes of `file`, so a caller that goes on from there
/// misses nothing and repeats nothing.
fn tail_within(file: &mut File, length: u64, count: usize) -> io::Result<Vec<String>> {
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

/// The last `count` lines of the log of `session` as `minifactory logs` shows them: the
/// file on this machine, else the log kept in the store (DEC-0039). `None` when there is
/// neither.
pub(crate) fn shown(
    store: &Store,
    session: SessionId,
    count: usize,
) -> Result<Option<Vec<String>>, Failure> {
    let path = path(store.common_dir(), session);
    match tail(&path, count) {
        Ok(lines) => Ok(Some(lines)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => match store.read_log(session) {
            Ok(Some(bytes)) => Ok(Some(tail_of(&bytes, count))),
            Ok(None) => Ok(None),
            Err(err) => Err(Failure::store(
                format!("cannot read the log of {session} in the store"),
                &err,
            )),
        },
        Err(err) => Err(Failure::new(
            format!("cannot read the log {}", path.display()),
            err,
            None,
        )),
    }
}

/// The last `count` lines of the log of `session`; nothing when it has none or it cannot
/// be read, for a view that shows what there is.
pub fn last_lines(store: &Store, session: SessionId, count: usize) -> Vec<String> {
    tail(&path(store.common_dir(), session), count).unwrap_or_default()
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
    let forward = if std::env::var_os(crate::live::QUIET_VAR).is_some() {
        Forward::Nowhere
    } else {
        Forward::Own
    };
    capture_to(command, log, forward)
}

/// Where a copier writes besides the log.
#[derive(Clone, Copy)]
enum Forward {
    /// This process's own stdout and stderr, as `run` does.
    Own,
    /// Nowhere: the log only. A test must not write what it captures to the test runner's
    /// output, where a megabyte line on one CI runner broke the job and its log; and a
    /// run whose caller draws the screen shows the last lines of the log instead.
    Nowhere,
}

fn capture_to(command: &mut Command, log: &Path, forward: Forward) -> Capture {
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
            copy(reader, error, forward, &shared, &log)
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

/// The longest piece of a line written to the log at once.
const PIECE: usize = 64 * 1024;

/// What a stream has written and not yet finished as a line.
#[derive(Default)]
struct LineBuffer {
    pending: Vec<u8>,
}

impl LineBuffer {
    /// Takes `chunk`; gives what may be written now: every complete line, and from a line
    /// that goes on, the pieces of [`PIECE`] bytes it already has. The log holds the two
    /// streams in arrival order (DEC-0038), so a line is written whole, and a line too long
    /// to wait for is the one case where the other stream may come between its pieces.
    fn push(&mut self, chunk: &[u8]) -> Vec<u8> {
        self.pending.extend_from_slice(chunk);
        let mut ready: Vec<u8> = match self.pending.iter().rposition(|byte| *byte == b'\n') {
            Some(last) => self.pending.drain(..=last).collect(),
            None => Vec::new(),
        };
        while self.pending.len() >= PIECE {
            ready.extend(self.pending.drain(..PIECE));
        }
        ready
    }

    /// What is left when the stream closes: a last line with no newline.
    fn rest(self) -> Vec<u8> {
        self.pending
    }
}

/// Writes `bytes` to `out` in pieces of at most [`PIECE`] bytes.
fn write_pieces(out: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    bytes
        .chunks(PIECE)
        .try_for_each(|piece| out.write_all(piece))
}

/// Writes `ready` to the shared log under its lock, so no other stream comes between.
fn write_log(shared: &Shared, ready: &[u8], log: &Path) {
    if ready.is_empty() {
        return;
    }
    let mut slot = shared.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(file) = slot.as_mut()
        && let Err(err) = write_pieces(file, ready)
    {
        *slot = None;
        warn_now(&format!(
            "cannot write the session log {}: {err}",
            log.display()
        ));
    }
}

/// Reads `reader` until it closes, writing each line whole to the log and each chunk, as
/// it comes, to stdout or stderr. Draining never stops for a failed write: the agent must
/// not block on a full pipe.
fn copy(mut reader: PipeReader, error: bool, forward: Forward, shared: &Shared, log: &Path) {
    let mut buffer = vec![0; 8192];
    let mut own: Box<dyn Write> = match (forward, error) {
        (Forward::Own, true) => Box::new(io::stderr()),
        (Forward::Own, false) => Box::new(io::stdout()),
        (Forward::Nowhere, _) => Box::new(io::sink()),
    };
    let mut lines = LineBuffer::default();
    loop {
        let read = match reader.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => read,
        };
        let Some(chunk) = buffer.get(..read) else {
            break;
        };
        write_log(shared, &lines.push(chunk), log);
        // A closed stdout or stderr is no reason to stop: the log still gets the rest.
        if own.write_all(chunk).and_then(|()| own.flush()).is_err() {
            own = Box::new(io::sink());
        }
    }
    write_log(shared, &lines.rest(), log);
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

/// How often `-f` looks for what was appended.
const POLL: Duration = Duration::from_millis(500);

/// The session `id` names: itself, or the latest by start of a mission.
fn resolve(store: &Store, id: &str) -> Result<Session, Failure> {
    match shown::parse_any(id)? {
        EntityId::Session(session) => shown::read::<Session>(store, session),
        EntityId::Mission(mission) => {
            let sessions = crate::run::sessions(store)
                .map_err(|err| Failure::store("cannot read the sessions", &err))?;
            sessions
                .into_iter()
                .filter(|session| session.mission == Some(mission))
                .max_by_key(|session| (session.started_at, session.id))
                .ok_or_else(|| {
                    Failure::new(
                        format!("cannot show the log of {mission}"),
                        format!("{mission} has no session"),
                        Some(format!("minifactory show {mission}")),
                    )
                })
        }
        EntityId::Milestone(_)
        | EntityId::Fix(_)
        | EntityId::Decision(_)
        | EntityId::Drive(_)
        | EntityId::Question(_)
        | EntityId::Debt(_)
        | EntityId::Defect(_)
        | EntityId::Risk(_)
        | EntityId::Note(_)
        | EntityId::Trap(_)
        | EntityId::Alert(_)
        | EntityId::Initiative(_)
        | EntityId::Delivery(_)
        | EntityId::StrategicInitiative(_)
        | EntityId::Ticket(_)
        | EntityId::Product(_) => {
            let kind = shown::parse_any(id)?.kind();
            Err(Failure::new(
                format!("cannot show the log of {id}"),
                format!("it is a {kind}, and only a session or a mission has a log"),
                Some(
                    "give a session or a mission, such as SES-0001 or MIS-0001; minifactory list sessions"
                        .to_owned(),
                ),
            ))
        }
    }
}

/// `minifactory logs`: the last `lines` lines of the log of a session or a mission's
/// latest session; with `follow`, then what is appended until the session has ended.
pub fn run(id: &str, lines: usize, follow: bool, json: bool) -> Result<Output> {
    if follow && json {
        return Err(Failure::new(
            "cannot follow a log with --json",
            "a followed log never ends as one value",
            Some("use --json without -f, or -f without --json".to_owned()),
        )
        .into());
    }
    let store = crate::init::open()?;
    let session = resolve(&store, id)?;
    let path = path(store.common_dir(), session.id);
    let none = || {
        Failure::new(
            format!(
                "cannot show the log of {session_id}",
                session_id = session.id
            ),
            format!("{} has no log on this machine", session.id),
            // The steward's session names no mission to point at.
            Some(match session.mission {
                Some(mission) => format!("minifactory show {mission}"),
                None => format!("minifactory show {}", session.id),
            }),
        )
    };
    let mut file = match File::open(&path) {
        Ok(file) => file,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return match from_store(&store, session.id, lines, follow) {
                Some(output) => output,
                None => Err(none().into()),
            };
        }
        Err(err) => {
            return Err(
                Failure::new(format!("cannot read the log {}", path.display()), err, None).into(),
            );
        }
    };
    let length = file
        .metadata()
        .map_err(|err| Failure::new(format!("cannot read the log {}", path.display()), err, None))?
        .len();
    let last = tail_within(&mut file, length, lines).map_err(|err| {
        Failure::new(format!("cannot read the log {}", path.display()), err, None)
    })?;
    if follow {
        let text: String = last.iter().map(|line| format!("{line}\n")).collect();
        crate::output::print(&text)?;
        follow_from(&store, session.id, &mut file, length)?;
        return Ok(Output::new(Vec::new(), json!({})));
    }
    let data = json!({ "session": session.id.to_string(), "source": "file", "path": path.display().to_string(), "lines": last });
    Ok(Output::new(last, data))
}

/// The last `count` lines of `bytes`, as [`tail`] reads them from a file.
fn tail_of(bytes: &[u8], count: usize) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    let first = lines.len().saturating_sub(count);
    lines
        .get(first..)
        .unwrap_or_default()
        .iter()
        .map(|line| (*line).to_owned())
        .collect()
}

/// The log kept in the store (DEC-0039), when the file is not on this machine; `None`
/// when the store has none either. With `follow`, the last lines are printed and that is
/// all: nothing more is appended here.
fn from_store(
    store: &Store,
    session: SessionId,
    lines: usize,
    follow: bool,
) -> Option<Result<Output>> {
    let bytes = match store.read_log(session) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return None,
        Err(err) => {
            return Some(Err(Failure::store(
                format!("cannot read the log of {session} in the store"),
                &err,
            )
            .into()));
        }
    };
    let last = tail_of(&bytes, lines);
    if follow {
        let text: String = last.iter().map(|line| format!("{line}\n")).collect();
        return Some(
            crate::output::print(&text)
                .map(|()| Output::new(Vec::new(), json!({})))
                .map_err(anyhow::Error::from),
        );
    }
    let data =
        json!({ "session": session.to_string(), "source": "store", "path": null, "lines": last });
    Some(Ok(Output::new(last, data)))
}

/// Prints what `file` holds after `offset` until the session has an end recorded, or is
/// stale by the reader's clock (it then says so), then what remains. The state is read
/// before the file, so nothing written before it is missed. It reads and never writes: a
/// stale session is recorded lost by the `run` that next launches (DEC-0053).
fn follow_from(store: &Store, id: SessionId, file: &mut File, mut offset: u64) -> Result<()> {
    loop {
        let state = shown::read::<Session>(store, id)?.state(crate::write::now());
        file.seek(SeekFrom::Start(offset))?;
        let mut added = Vec::new();
        file.read_to_end(&mut added)?;
        if !added.is_empty() {
            crate::output::print(&added)?;
            offset += u64::try_from(added.len()).unwrap_or(0);
        }
        match state {
            SessionState::Running => std::thread::sleep(POLL),
            SessionState::Ended | SessionState::Lost => return Ok(()),
            SessionState::Stale => {
                warn_now(&format!(
                    "{id} is stale, so it is not followed any more; its end is not recorded"
                ));
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests;
