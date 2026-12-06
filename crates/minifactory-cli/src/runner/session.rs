//! One claimed job, run as a session: its worktree and drives, the agent launched with the
//! job's model, effort and token, the lease renewed while it runs, and the end written
//! with its log. When the session cannot end, the lease is given back instead.

use std::fs::File;
use std::process::{Child, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use minifactory_model::{
    Ending, MissionSnapshot, Role, Session, SessionEvent, SessionId, Timestamp,
};
use minifactory_protocol::{Claimed, EndSession, Finish, Job, Outcome, Usage};

use super::drives::Drives;
use super::launch::{self, Fill};
use super::serve::{Stop, Target, Tuning};
use crate::failure::Failure;
use crate::machine::Pool;
use crate::output::warn_now;
use crate::run::AgentConfig;
use crate::state::Store;
use minifactory_cli::client::Client;

/// What a session needs besides its job.
pub struct Context<'a> {
    pub pool: &'a Pool,
    pub agent: &'a AgentConfig,
    pub target: &'a Target,
    pub tuning: &'a Tuning,
    pub stop: &'a Stop,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// A random identifier for the agent's own session, shaped as a UUID.
fn agent_session() -> String {
    let mut bytes = [0_u8; 16];
    // A failure leaves zeros, which still names a session: the job's id is the real one.
    getrandom::fill(&mut bytes).ok();
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        hex.get(0..8).unwrap_or_default(),
        hex.get(8..12).unwrap_or_default(),
        hex.get(12..16).unwrap_or_default(),
        hex.get(16..20).unwrap_or_default(),
        hex.get(20..32).unwrap_or_default()
    )
}

/// Runs the job `claimed`. Every way out ends the job or gives its lease back.
pub fn run(ctx: &Context<'_>, claimed: Claimed) -> Result<(), Failure> {
    let Claimed { job, token } = claimed;
    let what = format!("cannot run job {} of {}", job.id, job.mission);
    let own = ctx
        .target
        .client_with(&token)
        .map_err(|err| Failure::new(&what, err, None))?;
    match run_with(ctx, &job, &own, &token) {
        Ok(()) => Ok(()),
        Err(failure) => {
            // The lease is still held: another runner takes the job from the queue.
            if let Err(err) = own.give_back(job.id) {
                warn_now(&format!(
                    "cannot give back the lease of job {}: {err}",
                    job.id
                ));
            }
            Err(Failure::new(&what, failure, None))
        }
    }
}

fn run_with(ctx: &Context<'_>, job: &Job, own: &Client, token: &str) -> Result<(), Failure> {
    let role = job.needs.role;
    let what = format!("cannot prepare {}", job.mission);
    let code = ctx
        .target
        .store()
        .map_err(|err| Failure::store(&what, &err))?;
    let tree = code
        .add_mission_worktree(job.mission)
        .map_err(|err| Failure::store(&what, &err))?;
    let reader = Store::open(&tree.path)
        .map_err(|err| Failure::store(&what, &err))?
        .with_client(ctx.target.client.clone());
    let saver = Store::open(&tree.path)
        .map_err(|err| Failure::store(&what, &err))?
        .with_client(own.clone());
    let mission = reader
        .read::<MissionSnapshot>(job.mission)
        .map_err(|err| Failure::store(&what, &err))?
        .ok_or_else(|| Failure::new(&what, "the mission does not exist", None))?
        .snapshot;
    let mut drives = Drives::restore(&reader, &mission, role, ctx.tuning.quiet)?;

    let model = job
        .needs
        .model
        .as_ref()
        .map(ToString::to_string)
        .or_else(|| ctx.pool.models.first().cloned())
        .unwrap_or_default();
    let difficulty = mission
        .mission
        .difficulty
        .map_or_else(String::new, |difficulty| difficulty.to_string());
    let effort = job.needs.effort.map_or("", launch::effort_word);
    let agent_session = agent_session();
    let fill = Fill {
        mission: job.mission,
        role,
        difficulty: &difficulty,
        model: &model,
        effort,
        agent_session: &agent_session,
    };
    let mut command = launch::command(ctx.agent, &fill, token, job.session, &tree.path)
        .ok_or_else(|| Failure::new(&what, "the agent has no command", None))?;

    // A counter, not the job's number: two projects of one runner can both hand out job 1.
    static LOGS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let log_path = std::env::temp_dir().join(format!(
        "minifactory-runner-{}-{}.log",
        std::process::id(),
        LOGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let log = File::create(&log_path)
        .and_then(|file| file.try_clone().map(|clone| (file, clone)))
        .map_err(|err| Failure::new(format!("cannot keep the log of job {}", job.id), err, None))?;
    command
        .stdout(Stdio::from(log.0))
        .stderr(Stdio::from(log.1));
    group(&mut command);

    let started = Instant::now();
    let spawned = command.spawn();
    let (ending, outcome) = match spawned {
        Err(err) => {
            warn_now(&format!(
                "cannot launch the agent for job {}: {err}",
                job.id
            ));
            (Ending::Failed, Outcome::Failed)
        }
        Ok(child) => watch(ctx, job, own, &saver, &mut drives, child, started)?,
    };
    drives.finish(&saver);
    let bytes = std::fs::read(&log_path).unwrap_or_default();
    std::fs::remove_file(&log_path).ok();
    let Some(ending) = ending_of(ending, ctx.stop) else {
        // Ended by the second request to stop: the work goes back to the queue.
        return Err(Failure::new(
            &what,
            "stopped before the session ended",
            None,
        ));
    };
    end(own, job, role, ending, outcome, &bytes)
}

/// Whether the session ended by the second request to stop is told apart from one that
/// ended on its own.
fn ending_of(ending: Ending, stop: &Stop) -> Option<Ending> {
    match ending {
        Ending::Interrupted if stop.requested() >= 2 => None,
        Ending::Exited { .. }
        | Ending::TimedOut
        | Ending::Interrupted
        | Ending::Waiting
        | Ending::Failed => Some(ending),
    }
}

/// Waits for the agent, renewing the lease and saving the drives, until it ends or the
/// second request to stop ends it.
fn watch(
    ctx: &Context<'_>,
    job: &Job,
    own: &Client,
    saver: &Store,
    drives: &mut Drives,
    mut child: Child,
    started: Instant,
) -> Result<(Ending, Outcome), Failure> {
    let mut beat = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                // What the agent left running goes with it (DEC-0097).
                end_group(&mut child);
                return Ok(match status.code() {
                    Some(0) => (Ending::Exited { code: 0 }, Outcome::Done),
                    Some(code) => (Ending::Exited { code }, Outcome::Failed),
                    None => (Ending::Interrupted, Outcome::Failed),
                });
            }
            Ok(None) => {}
            Err(err) => {
                end_group(&mut child);
                child.wait().ok();
                warn_now(&format!(
                    "cannot wait for the agent of job {}: {err}",
                    job.id
                ));
                return Ok((Ending::Failed, Outcome::Failed));
            }
        }
        if ctx.stop.requested() >= 2 {
            end_group(&mut child);
            child.wait().ok();
            return Ok((Ending::Interrupted, Outcome::Failed));
        }
        let at = Instant::now();
        if at.duration_since(beat) >= ctx.tuning.heartbeat {
            beat = at;
            let usage = Usage {
                minutes: started.elapsed().as_secs() / 60,
                ..Usage::default()
            };
            if let Err(err) = own.heartbeat(job.id, &usage) {
                warn_now(&format!("cannot renew the lease of job {}: {err}", job.id));
            }
        }
        drives.tick(saver, at);
        std::thread::sleep(ctx.tuning.tick);
    }
}

fn end(
    own: &Client,
    job: &Job,
    role: Role,
    how: Ending,
    outcome: Outcome,
    log: &[u8],
) -> Result<(), Failure> {
    let what = format!("cannot end job {}", job.id);
    let session = own_session(own, job.session)?;
    let finish = Finish {
        outcome,
        end: EndSession {
            actor: role,
            id: job.session,
            sequence: session,
            event: SessionEvent::Ended {
                at: Timestamp::from_unix_seconds(now()),
                how,
            },
            log_actor: role,
        },
    };
    own.finish(job.id, &finish, log)
        .map_err(|err| Failure::new(&what, err, None))
}

/// The sequence of the session now: the lease's heartbeats have written to it.
fn own_session(own: &Client, id: SessionId) -> Result<u64, Failure> {
    let what = format!("cannot read {id}");
    own.read::<Session>(id)
        .map_err(|err| Failure::new(&what, err, None))?
        .map(|entry| entry.head.sequence())
        .ok_or_else(|| Failure::new(&what, "the session does not exist", None))
}

#[cfg(unix)]
fn group(command: &mut std::process::Command) {
    use std::os::unix::process::CommandExt;
    // A group of its own, so that the agent and what it started can be ended together.
    command.process_group(0);
}

#[cfg(not(unix))]
fn group(_command: &mut std::process::Command) {}

#[cfg(unix)]
fn end_group(child: &mut Child) {
    use rustix::process::{Pid, Signal, kill_process_group};
    if let Some(pid) = i32::try_from(child.id()).ok().and_then(Pid::from_raw) {
        // A group that is already gone answers an error that needs no word.
        kill_process_group(pid, Signal::KILL).ok();
    }
}

#[cfg(not(unix))]
fn end_group(child: &mut Child) {
    child.kill().ok();
}
