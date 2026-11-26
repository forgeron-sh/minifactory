//! `minifactory orchestrate`: one mission carried from ready to merged, one session at a
//! time (DEC-0021). The rule that says what comes next is pure; the loop that applies it
//! reaches the world only through [`Ports`].

use std::io::Write;
use std::num::NonZeroU64;
use std::process::Command;

use anyhow::Result;
use minifactory_model::{
    Ending, EntityKind, MissionId, MissionSnapshot, MissionState, Question, QuestionId, Role,
    Session, SessionEnd, SessionId,
};
use minifactory_store::Store;
use serde_json::json;

use crate::actor::{Actor, require_human};
use crate::failure::Failure;
use crate::output::Output;
use crate::run::{Turn, turn, waiting_on};
use crate::session::{Ended, exit_code, ignored_signals, spawn_and_wait};
use crate::{merge, shown, worktree};

/// The most sessions one run launches: the coder, four reviews and three fixers.
pub const MAX_SESSIONS: usize = 8;

/// The exit codes of an agent ended by a hangup, an interrupt or a termination.
const SIGNAL_CODES: [i32; 3] = [129, 130, 143];

/// What a mission's board said at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    pub state: MissionState,
    pub round: u8,
}

impl Seen {
    pub const fn of(snapshot: &MissionSnapshot) -> Self {
        Self {
            state: snapshot.state,
            round: snapshot.round,
        }
    }
}

/// The last session launched, and what the board said before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Launched {
    pub role: Role,
    pub before: Seen,
}

/// Why the orchestrator stops, and the command the human runs next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stop {
    pub reason: String,
    pub next: String,
}

/// What to do next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Launch(Role),
    Merge,
    Stop(Stop),
}

/// The next step on `snapshot`, given the last session launched. A session that left the
/// state and the round as they were stops the run: relaunching blind could loop.
pub fn next_step(snapshot: &MissionSnapshot, last: Option<Launched>) -> Step {
    let id = snapshot.mission.id;
    let board = format!("minifactory board {id}");
    let stop = |reason: &str, next: String| {
        Step::Stop(Stop {
            reason: reason.to_owned(),
            next,
        })
    };
    match turn(snapshot) {
        Turn::Agent(role) => match role {
            Role::Coder | Role::Reviewer | Role::Fixer => {
                match last.filter(|last| last.before == Seen::of(snapshot)) {
                    Some(unmoved) => Step::Stop(Stop {
                        reason: format!("the {} ended without moving the mission", unmoved.role),
                        next: board,
                    }),
                    None => Step::Launch(role),
                }
            }
            Role::Author | Role::Human(_) => stop(
                "a draft is written and validated by the human first",
                format!("minifactory mission ready {id}"),
            ),
        },
        Turn::Milestones => stop("the coder ended with milestones under way", board),
        Turn::Human => stop(
            "a human decides",
            format!("minifactory mission resolve {id} done|abandoned"),
        ),
        Turn::Closed => match snapshot.state {
            MissionState::Done => Step::Merge,
            MissionState::Abandoned => stop("abandoned", board),
            // `turn` closes only these two; any other state would be a mission to look at.
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Running
            | MissionState::Review
            | MissionState::Problem => stop("the mission is not closed", board),
        },
    }
}

/// What happened after a session, when the loop goes on or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum After {
    Continue,
    Stop(Stop),
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Merged,
    Stopped(Stop),
}

/// What the loop needs from the world. A refused merge is its stop, not an error.
pub trait Ports {
    /// The mission's board, read afresh.
    fn read(&mut self) -> Result<MissionSnapshot>;
    /// Runs the session of `role` to its end and says whether to go on.
    fn launch(&mut self, role: Role) -> Result<After>;
    /// Merges the mission: its stop when the merge is refused.
    fn merge(&mut self) -> Result<std::result::Result<(), Stop>>;
    /// Whether an interrupt, a termination or a hangup reached the run since it started.
    fn interrupted(&mut self) -> bool;
}

/// Applies [`next_step`] until the mission merges or a stop. Every pass either ends the
/// run or launches a session, and at most [`MAX_SESSIONS`] launch, so it always ends.
pub fn drive(id: MissionId, ports: &mut impl Ports) -> Result<Outcome> {
    let mut last = None;
    let mut launched = 0_usize;
    loop {
        let snapshot = ports.read()?;
        match next_step(&snapshot, last) {
            Step::Stop(stop) => return Ok(Outcome::Stopped(stop)),
            Step::Merge => {
                return Ok(match ports.merge()? {
                    Ok(()) => Outcome::Merged,
                    Err(stop) => Outcome::Stopped(stop),
                });
            }
            Step::Launch(role) => {
                if launched >= MAX_SESSIONS {
                    return Ok(Outcome::Stopped(Stop {
                        reason: format!("more than {MAX_SESSIONS} sessions"),
                        next: format!("minifactory board {id}"),
                    }));
                }
                launched = launched.saturating_add(1);
                last = Some(Launched {
                    role,
                    before: Seen::of(&snapshot),
                });
                match ports.launch(role)? {
                    After::Continue => {}
                    After::Stop(stop) => return Ok(Outcome::Stopped(stop)),
                }
            }
        }
    }
}

/// What `minifactory orchestrate` was asked.
pub struct Request<'a> {
    pub mission: &'a str,
    pub timeout: Option<NonZeroU64>,
    pub json: bool,
}

pub fn run(request: &Request<'_>) -> Result<Output> {
    require_human(Actor::from_env()?, "orchestrate")?;
    let id: MissionId = shown::parse(request.mission, EntityKind::Mission)?;
    let mut live = Live {
        id,
        text: id.to_string(),
        timeout: request.timeout,
        json: request.json,
        steps: Vec::new(),
    };
    let outcome = drive(id, &mut live)?;
    let stop = match &outcome {
        Outcome::Merged => None,
        Outcome::Stopped(stop) => Some(stop),
    };
    let value = json!({
        "mission": id.to_string(),
        "merged": stop.is_none(),
        "steps": live.steps,
        "stop": stop.map(|stop| json!({ "reason": stop.reason, "next": stop.next })),
    });
    Ok(match stop {
        None => Output::new(Vec::new(), value),
        Some(stop) => Output::new(
            vec![format!("stopped: {}; next: {}", stop.reason, stop.next)],
            value,
        )
        .failed(Failure::new(
            format!("orchestrate {id} stopped"),
            &stop.reason,
            Some(stop.next.clone()),
        )),
    })
}

/// The world: the store, the worktree, `minifactory run` as a child process and the merge.
struct Live {
    id: MissionId,
    text: String,
    timeout: Option<NonZeroU64>,
    json: bool,
    steps: Vec<String>,
}

impl Live {
    fn what(&self) -> String {
        format!("cannot orchestrate {}", self.id)
    }

    /// One line per step, printed as it happens so a long session shows progress; with
    /// `--json` only the final value speaks.
    fn say(&mut self, line: String) {
        if !self.json {
            let mut stdout = std::io::stdout().lock();
            // Nowhere left to say it: a closed pipe. The run goes on, and the final
            // value says the same.
            writeln!(stdout, "{line}")
                .and_then(|()| stdout.flush())
                .ok();
        }
        self.steps.push(line);
    }
}

/// A failure as the stop it is: its cause, and its fix as the next command.
fn stop_of(failure: &Failure, next: &str) -> Stop {
    let _ = next;
    let value = failure.json_value();
    let text = |key: &str| {
        value
            .get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    Stop {
        reason: text("why").unwrap_or_else(|| failure.to_string()),
        next: text("fix").unwrap_or_default(),
    }
}

/// The identifiers of every session of the store.
fn session_ids(store: &Store) -> Result<Vec<SessionId>, Failure> {
    let listing = store
        .list::<SessionId>()
        .map_err(|err| Failure::store("cannot orchestrate: cannot list the sessions", &err))?;
    Ok(listing.ids)
}

/// How a session ended, in a few words.
fn how(end: Option<SessionEnd>) -> String {
    match end {
        Some(SessionEnd::Ended { how, .. }) => match how {
            Ending::Exited { code } => format!("exited {code}"),
            Ending::TimedOut => "timed out".to_owned(),
            Ending::Interrupted => "interrupted".to_owned(),
            Ending::Waiting => "waiting for an answer".to_owned(),
            Ending::Failed => "failed to run".to_owned(),
        },
        Some(SessionEnd::Lost { .. }) => "lost".to_owned(),
        None => "has no end recorded".to_owned(),
    }
}

impl Live {
    /// What to do once `session` of `role` ended: stop on an interrupt or a question,
    /// otherwise go on, and let the board say whether the mission moved.
    fn after(&self, store: &Store, role: Role, session: &Session, interrupted: bool) -> After {
        let id = self.id;
        let ending = match session.end {
            Some(SessionEnd::Ended { how, .. }) => Some(how),
            Some(SessionEnd::Lost { .. }) | None => None,
        };
        if interrupted || ending == Some(Ending::Interrupted) {
            return After::Stop(Stop {
                reason: "interrupted".to_owned(),
                next: format!("minifactory orchestrate {id}"),
            });
        }
        // `run` reads a signal it caught only while the agent still runs, so an agent that
        // ends on the terminal's interrupt within one poll is recorded as exited; its code
        // is 128 and the signal's number (HUP, INT, TERM). The board may have moved
        // before it, and the next step must not be taken on a Ctrl-C.
        if let Some(Ending::Exited { code }) = ending
            && SIGNAL_CODES.contains(&code)
        {
            return After::Stop(Stop {
                reason: format!("interrupted: the {role} ended by a signal (exit code {code})"),
                next: format!("minifactory orchestrate {id}"),
            });
        }
        if ending != Some(Ending::Waiting) {
            return After::Continue;
        }
        let mut questions = Vec::new();
        // A store that cannot list its questions leaves the fallback stop below.
        if let Ok(listing) = store.list::<QuestionId>() {
            for question in listing.ids {
                // One that cannot be read is left to `list questions`, which reports it.
                if let Ok(Some(entry)) = store.read::<Question>(question) {
                    questions.push(entry.snapshot);
                }
            }
        }
        match waiting_on(&questions, id, role) {
            Some(question) => After::Stop(Stop {
                reason: format!(
                    "the {role} waits for the answer to {}: {}",
                    question.id,
                    question.first_line()
                ),
                next: format!("minifactory question answer {} <TEXT>", question.id),
            }),
            None => After::Stop(Stop {
                reason: format!("the {role} waits for an answer"),
                next: "minifactory inbox".to_owned(),
            }),
        }
    }
}

impl Ports for Live {
    fn interrupted(&mut self) -> bool {
        false
    }

    fn read(&mut self) -> Result<MissionSnapshot> {
        let store = crate::init::open()?;
        Ok(shown::read::<MissionSnapshot>(&store, self.id)?)
    }

    fn launch(&mut self, role: Role) -> Result<After> {
        let id = self.id;
        let what = self.what();
        worktree::run(&self.text, false)?;
        let store = crate::init::open()?;
        let path = store
            .mission_worktree(id)
            .map_err(|err| Failure::store(&what, &err))?
            .ok_or_else(|| {
                Failure::new(
                    &what,
                    "its worktree is missing right after it was made",
                    Some(format!("minifactory worktree {id}")),
                )
            })?;
        let known = session_ids(&store)?.into_iter().max();
        let exe = std::env::current_exe().map_err(|err| {
            Failure::new(&what, format!("cannot find its own binary: {err}"), None)
        })?;
        let mut command = Command::new(exe);
        command.arg("run").arg(&self.text).arg(role.as_str());
        if let Some(seconds) = self.timeout {
            command.arg("--timeout").arg(seconds.to_string());
        }
        command.current_dir(&path);
        let ignored = ignored_signals().map_err(|why| {
            Failure::new(
                &what,
                why,
                Some(
                    "run minifactory orchestrate where /proc is mounted: it reads which signals its caller ignores"
                        .to_owned(),
                ),
            )
        })?;
        // The store is closed while the session runs: `run` writes to it.
        drop(store);
        let ended = spawn_and_wait(command, None, ignored, &mut || {}).map_err(|err| {
            Failure::new(&what, format!("cannot launch minifactory run: {err}"), None)
        })?;
        let interrupted = matches!(ended, Ended::Interrupted(_));
        let code = match ended {
            Ended::Exited(status) | Ended::Interrupted(status) => exit_code(status),
            Ended::TimedOut => 1,
        };
        let store = crate::init::open()?;
        let mut latest: Option<Session> = None;
        for session in session_ids(&store)?
            .into_iter()
            .filter(|each| Some(*each) > known)
        {
            if let Ok(Some(entry)) = store.read::<Session>(session)
                && entry.snapshot.mission == id
                && entry.snapshot.role == role
            {
                latest = Some(entry.snapshot);
            }
        }
        let Some(session) = latest else {
            // `run` refused or could not start: its own message was printed above.
            if interrupted {
                return Ok(After::Stop(Stop {
                    reason: "interrupted".to_owned(),
                    next: format!("minifactory orchestrate {id}"),
                }));
            }
            return Ok(After::Stop(Stop {
                reason: format!(
                    "minifactory run launched no {role} session (exit code {code}); its failure is printed above"
                ),
                next: format!("minifactory run {id} {role} --dry-run"),
            }));
        };
        self.say(format!("{role} {} {}", session.id, how(session.end)));
        Ok(self.after(&store, role, &session, interrupted))
    }

    fn merge(&mut self) -> Result<std::result::Result<(), Stop>> {
        let output = match merge::run(&self.text) {
            Ok(output) => output,
            Err(err) => {
                return Ok(Err(stop_of(
                    &Failure::from_error(&err),
                    &format!("minifactory merge {}", self.id),
                )));
            }
        };
        if let Some(failure) = output.failure() {
            return Ok(Err(stop_of(
                failure,
                &format!("minifactory merge {}", self.id),
            )));
        }
        let text = output.text();
        let line = text.lines().next().unwrap_or_default().to_owned();
        self.say(line);
        Ok(Ok(()))
    }
}

#[cfg(test)]
mod tests;
