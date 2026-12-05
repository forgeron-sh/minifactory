//! The log of a session (DEC-0038): what the agent wrote on stdout and stderr, kept on
//! this machine, and `minifactory logs`, which prints it.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Duration;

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
        | EntityId::Product(_)
        | EntityId::Research(_)
        | EntityId::Bench(_)
        | EntityId::Architecture(_) => {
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
