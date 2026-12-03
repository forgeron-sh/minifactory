//! The launch of a steward session between two missions (DEC-0051): what `orchestrate`
//! decides after a carried mission, and what it reports.

use std::num::NonZeroU32;
use std::process::Command;

use minifactory_model::rule::StewardDue;
use minifactory_model::{MissionId, Role, Session, SessionId};
use minifactory_store::Store;
use serde_json::{Value, json};

use super::{Request, flat, session_ids};
use crate::failure::Failure;
use crate::session::{Ended, Relay, Watch, exit_code, ignored_signals, spawn_and_wait_with};

/// What `orchestrate` does about the steward after a mission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Decision {
    /// Not due: nothing is said.
    Nothing,
    Launch,
    /// Due, and not launched: `cause` is one line.
    NotLaunched {
        cause: String,
    },
}

/// The decision, from the answer of `steward_due` and whether an earlier attempt of this
/// run recorded no session: a broken configuration would otherwise be retried after
/// every mission.
pub(super) fn decide(every: NonZeroU32, due: &StewardDue, earlier_recorded_none: bool) -> Decision {
    if due.done < every.get() {
        return Decision::Nothing;
    }
    if let Some(running) = due.running {
        return Decision::NotLaunched {
            cause: format!("steward session {running} is running"),
        };
    }
    if earlier_recorded_none {
        return Decision::NotLaunched {
            cause: "an earlier launch of this run recorded no steward session".to_owned(),
        };
    }
    Decision::Launch
}

/// What was said after one mission: the session launched, or why none was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    pub after: MissionId,
    pub outcome: Result<SessionId, String>,
}

impl Entry {
    pub(super) fn line(&self) -> String {
        match &self.outcome {
            Ok(session) => format!("steward {session} after {}", self.after),
            Err(cause) => format!("steward not launched after {}: {cause}", self.after),
        }
    }

    pub(super) fn json(&self) -> Value {
        json!({
            "after": self.after.to_string(),
            "session": self.outcome.as_ref().ok().map(ToString::to_string),
            "cause": self.outcome.as_ref().err(),
        })
    }
}

/// After the mission `after` was carried: launches a steward session when the rules file
/// of this worktree asks for one and one is due. None when nothing is to be said. Never
/// fails: what goes wrong is the cause of an entry, since the steward's outcome does not
/// change what `orchestrate` returns.
pub(super) fn after_mission(
    after: MissionId,
    request: &Request,
    watch: &Watch,
    recorded_none: &mut bool,
) -> Option<Entry> {
    let outcome = match attempt(request, watch, recorded_none) {
        Ok(outcome) => outcome?,
        Err(failure) => Err(flat(&failure.to_string())),
    };
    Some(Entry { after, outcome })
}

fn attempt(
    request: &Request,
    watch: &Watch,
    recorded_none: &mut bool,
) -> Result<Option<Result<SessionId, String>>, Failure> {
    let store = crate::init::open().map_err(|err| Failure::from_error(&err))?;
    let Some(root) = store.workdir() else {
        return Ok(None);
    };
    let Some(steward) = crate::rules::read_set(root)?.and_then(|set| set.steward()) else {
        return Ok(None);
    };
    let due = crate::rules::steward_due_now(&store, steward)?;
    match decide(steward.every, &due, *recorded_none) {
        Decision::Nothing => Ok(None),
        Decision::NotLaunched { cause } => Ok(Some(Err(cause))),
        Decision::Launch => launch(store, request, watch, recorded_none),
    }
}

/// Runs `minifactory run --steward` as `start_session` runs `run`, waits for it, and finds
/// the session it recorded.
fn launch(
    store: Store,
    request: &Request,
    watch: &Watch,
    recorded_none: &mut bool,
) -> Result<Option<Result<SessionId, String>>, Failure> {
    let what = "cannot launch the steward";
    if watch.raised() {
        return Ok(None);
    }
    let known = session_ids(&store)?.into_iter().max();
    let exe = std::env::current_exe()
        .map_err(|err| Failure::new(what, format!("cannot find its own binary: {err}"), None))?;
    let mut command = Command::new(exe);
    command.arg("run").arg("--steward");
    if let Some(seconds) = request.timeout {
        command.arg("--timeout").arg(seconds.to_string());
    }
    let ignored = ignored_signals().map_err(|why| Failure::new(what, why, None))?;
    // The store is closed while the session runs: `run` writes to it.
    drop(store);
    // A signal sent before the fork never reaches the new `run`.
    if watch.raised() {
        return Ok(None);
    }
    let relay = Relay {
        raised: watch.pending(),
        all: true,
    };
    let ended = spawn_and_wait_with(command, None, ignored, relay, Some(watch), &mut || {})
        .map_err(|err| {
            Failure::new(
                what,
                format!("cannot run minifactory run --steward: {err}"),
                None,
            )
        })?;
    let interrupted = matches!(ended, Ended::Interrupted(_));
    let code = match ended {
        Ended::Exited(status) | Ended::Interrupted(status) => exit_code(status),
        Ended::TimedOut => 1,
    };
    let store = crate::init::open().map_err(|err| Failure::from_error(&err))?;
    let mut latest = None;
    for session in session_ids(&store)?
        .into_iter()
        .filter(|each| Some(*each) > known)
    {
        if let Ok(Some(entry)) = store.read::<Session>(session)
            && entry.snapshot.role == Role::Steward
        {
            latest = Some(session);
        }
    }
    match latest {
        Some(session) => Ok(Some(Ok(session))),
        // The signal that killed `run` before it recorded a session ends the queue: it is
        // no failed attempt.
        None if interrupted || watch.raised() => Ok(None),
        None => {
            *recorded_none = true;
            Ok(Some(Err(format!(
                "minifactory run --steward recorded no steward session (exit code {code}); its failure is printed above"
            ))))
        }
    }
}

#[cfg(test)]
mod tests;
