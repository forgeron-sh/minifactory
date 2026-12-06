//! One claimed job, run as a session: its worktree and drives, the agent launched with the
//! job's model, effort and token, the lease renewed while it runs, and the end written
//! with its log. The workspace is loaded before the agent starts and the drives are kept in
//! step by the watcher while it runs; a session that ends without `finish` is held to the
//! same rules (DEC-0117). When the session cannot end, the lease is given back instead.

use std::fs::File;
use std::path::Path;
use std::process::{Child, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use minifactory_cli::client::FilesLink;
use minifactory_events::otlp::{Receiver, wants_receiver};
use minifactory_events::session_cost::cost_of;
use minifactory_events::usage::{Span, usage_events};
use minifactory_model::stored::Record;
use minifactory_model::{
    Ending, MissionSnapshot, Role, Session, SessionEvent, SessionId, Timestamp,
};
use minifactory_protocol::{Claimed, EndSession, Finish, Job, Outcome, Usage};

use super::launch::{self, Fill};
use super::serve::{Stop, Target, Tuning};
use crate::events::host;
use crate::failure::Failure;
use crate::machine::{Account, Pool};
use crate::output::warn_now;
use crate::run::AgentConfig;
use crate::state::Store;
use crate::watch::Watcher;
use minifactory_cli::client::Client;

/// How long the watcher gets to send what is left when the agent has ended, as for `finish`.
const PATIENCE: Duration = Duration::from_secs(15);

/// What a session needs besides its job.
pub struct Context<'a> {
    pub pool: &'a Pool,
    /// The account of the pool: its provider and default billing stamp the usage records.
    pub account: &'a Account,
    pub agent: &'a AgentConfig,
    pub target: &'a Target,
    pub tuning: &'a Tuning,
    pub stop: &'a Stop,
    /// Where this project's events wait for its server (DEC-0106).
    pub spool: &'a Path,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// A random identifier for the agent's own session, shaped as a UUID.
pub(super) fn agent_session() -> String {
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
pub fn run(ctx: &Context<'_>, claimed: Claimed) -> Result<Outcome, Failure> {
    let Claimed { job, token } = claimed;
    let what = format!("cannot run job {} of {}", job.id, label(&job));
    let own = ctx
        .target
        .client_with(&token)
        .map_err(|err| Failure::new(&what, err, None))?;
    match run_with(ctx, &job, &own, &token) {
        Ok(outcome) => Ok(outcome),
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

/// What a job is for, in a message: its mission, or the project for the triage job.
pub(super) fn label(job: &Job) -> String {
    job.mission
        .map_or_else(|| "the project".to_owned(), |mission| mission.to_string())
}

fn run_with(ctx: &Context<'_>, job: &Job, own: &Client, token: &str) -> Result<Outcome, Failure> {
    let role = job.needs.role;
    let what = format!("cannot prepare {}", label(job));
    let Some(mission_id) = job.mission else {
        return super::project::run(ctx, job, own, token);
    };
    let code = ctx
        .target
        .store()
        .map_err(|err| Failure::store(&what, &err))?;
    let tree = code
        .add_mission_worktree(mission_id)
        .map_err(|err| Failure::store(&what, &err))?;
    let reader = Store::open(&tree.path)
        .map_err(|err| Failure::store(&what, &err))?
        .with_client(ctx.target.client.clone());
    let saver = Store::open(&tree.path)
        .map_err(|err| Failure::store(&what, &err))?
        .with_client(own.clone());
    let mission = reader
        .read::<MissionSnapshot>(mission_id)
        .map_err(|err| Failure::store(&what, &err))?
        .ok_or_else(|| Failure::new(&what, "the mission does not exist", None))?
        .snapshot;
    // The workspace is written before the agent starts, the way `minifactory start` would
    // write it for the session, and the watcher takes the drives from there.
    crate::start::prepare(
        &saver,
        &tree.path,
        mission_id,
        role,
        Some(ctx.agent),
        false,
        &what,
    )?;
    let folder = tree.path.join(crate::start::FOLDER);
    let mut notes: Vec<String> = Vec::new();
    let mut say = |line: &str| {
        warn_now(line);
        notes.push(line.to_owned());
    };
    let mut watcher = crate::watch::open(&saver, &folder, job.session, role, ctx.tuning.quiet)
        .map_err(|err| Failure::new(&what, format!("the drives: {err}"), None))?;
    // A server that cannot be reached now is tried again by the watcher's own passes.
    if let Err(err) = watcher.attach(&mut say) {
        say(&format!("the drives are not loaded yet: {err}"));
    }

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
        mission: &mission_id.to_string(),
        role,
        difficulty: &difficulty,
        model: &model,
        effort,
        agent_session: &agent_session,
    };
    let command = launch::command(ctx.agent, &fill, token, job.session, &tree.path)
        .ok_or_else(|| Failure::new(&what, "the agent has no command", None))?;

    let (ending, outcome, mut bytes, heard) =
        execute(ctx, job, own, command, Some(&mut watcher), &mut say, &what)?;
    // An agent with no receiver exported nothing as far as the runner can tell.
    settle(ctx, job, own, role, heard, &mut bytes);
    let (ending, outcome) = if outcome == Outcome::Done {
        held_to_finish(
            &reader,
            own,
            job,
            &mut watcher,
            &tree.path,
            &mut say,
            (ending, outcome),
        )
    } else {
        // Whatever the agent left in its drives still goes, but the job has failed already.
        flush(&mut watcher, &mut say);
        (ending, outcome)
    };
    for note in &notes {
        bytes.extend_from_slice(format!("minifactory: {note}\n").as_bytes());
    }
    end(ctx, own, job, role, ending, outcome, &bytes)?;
    Ok(outcome)
}

/// Runs `command` as the job's agent: its output kept as the session's log, its telemetry
/// received, the lease renewed and the drives kept in step while it runs. Returns how it
/// ended, the log, and what the telemetry heard. A second request to stop ends it and gives
/// the job back.
pub(super) fn execute(
    ctx: &Context<'_>,
    job: &Job,
    own: &Client,
    mut command: std::process::Command,
    watcher: Option<&mut Watcher<FilesLink>>,
    say: &mut dyn FnMut(&str),
    what: &str,
) -> Result<
    (
        Ending,
        Outcome,
        Vec<u8>,
        Option<minifactory_events::otlp::Received>,
    ),
    Failure,
> {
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

    // Only Claude Code exports what the receiver reads; another agent ends as before.
    let receiver = start_receiver(&mut command, job.session);

    let started = Instant::now();
    let spawned = command.spawn();
    let watched = match spawned {
        Err(err) => {
            warn_now(&format!(
                "cannot launch the agent for job {}: {err}",
                job.id
            ));
            Ok((Ending::Failed, Outcome::Failed))
        }
        Ok(child) => watch(ctx, job, own, watcher, say, child, started),
    };
    // Closed whatever the watch said, so no port outlives its session.
    let heard = receiver.map(Receiver::finish);
    let (ending, outcome) = watched?;
    let bytes = std::fs::read(&log_path).unwrap_or_default();
    std::fs::remove_file(&log_path).ok();
    let Some(ending) = ending_of(ending, ctx.stop) else {
        // Ended by the second request to stop: the work goes back to the queue, and the
        // next session of the job exports its own events, so what this one heard is dropped.
        return Err(Failure::new(what, "stopped before the session ended", None));
    };
    Ok((ending, outcome, bytes, heard))
}

/// Starts the receiver of a session when its agent is Claude Code, and points the agent's
/// export at it. A receiver that cannot start leaves the session without telemetry, not
/// without its run.
fn start_receiver(command: &mut std::process::Command, session: SessionId) -> Option<Receiver> {
    if !wants_receiver(&command.get_program().to_string_lossy()) {
        return None;
    }
    match Receiver::start(&session.to_string()) {
        Ok(receiver) => {
            command.envs(receiver.env());
            Some(receiver)
        }
        Err(err) => {
            warn_now(&format!("cannot start the telemetry receiver: {err}"));
            None
        }
    }
}

/// Sends what the agent exported through the spool and records the session's cost, the
/// sums of those events. Telemetry never fails a session: what goes wrong is said in the
/// log, which the end keeps.
pub(super) fn settle(
    ctx: &Context<'_>,
    job: &Job,
    own: &Client,
    role: Role,
    heard: Option<minifactory_events::otlp::Received>,
    log: &mut Vec<u8>,
) {
    let mut say = |line: String| {
        warn_now(&line);
        log.extend_from_slice(format!("minifactory: {line}\n").as_bytes());
    };
    let heard = heard.unwrap_or_default();
    for line in &heard.refused {
        say(format!("telemetry of job {} not read: {line}", job.id));
    }
    if heard.events.is_empty() {
        say(format!(
            "the agent of job {} exported no telemetry: no tokens recorded",
            job.id
        ));
    }
    let span = Span {
        session: job.session.to_string(),
        job: Some(job.id.to_string()),
        mission: job.mission.map(|mission| mission.to_string()),
        account: Some(ctx.account.name.clone()),
        provider: ctx.account.provider.clone(),
        billing: ctx.account.billing,
    };
    let mut spooled = heard.events.clone();
    let at_ms = i64::try_from(now().saturating_mul(1000)).unwrap_or(i64::MAX);
    match usage_events(
        &heard.events,
        &span,
        &format!("minifactory://runner/{}", host()),
        at_ms,
    ) {
        Ok(usage) => spooled.extend(usage),
        Err(err) => say(format!("cannot make the usage of job {}: {err}", job.id)),
    }
    match super::telemetry::spool(ctx.spool, spooled) {
        Ok(refused) => {
            for line in refused {
                say(format!("an event of job {} was refused: {line}", job.id));
            }
        }
        Err(failure) => say(format!(
            "cannot spool the events of job {}: {failure}",
            job.id
        )),
    }
    let Some(cost) = cost_of(&heard.events) else {
        return;
    };
    let costed = own
        .read::<Session>(job.session)
        .map_err(|err| err.to_string())
        .and_then(|entry| entry.ok_or_else(|| "the session does not exist".to_owned()))
        .and_then(|entry| {
            let event = SessionEvent::Costed {
                at: Timestamp::from_unix_seconds(now()),
                cost,
            };
            // The job's token is spent once the agent ended the session itself: the
            // runner's own writes the cost then.
            let writer = if entry.snapshot.end.is_some() {
                &ctx.target.client
            } else {
                own
            };
            writer
                .append::<Session>(job.session, Some(entry.head), &Record::Event(event), role)
                .map(|_| ())
                .map_err(|err| err.to_string())
        });
    if let Err(err) = costed {
        say(format!("cannot record the cost of job {}: {err}", job.id));
    }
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

/// Sends what the agent left in its drives. A watcher that fails is a note, not a failure
/// of the job: the checks that follow say what is still unsent.
fn flush(watcher: &mut Watcher<FilesLink>, say: &mut dyn FnMut(&str)) {
    // A reborrow of `say` for each call: the watcher takes it as a plain closure.
    let mut log = |line: &str| say(line);
    if let Err(err) = watcher.flush(PATIENCE, &mut log) {
        say(&format!("the drives cannot be sent: {err}"));
    }
}

/// The end of a session whose agent exited cleanly, held to the rules of `finish` unless the
/// agent ran `finish` itself, which wrote its end after the same checks. A reason that
/// stands fails the job, and the reasons go to the log, which is the job's failure reason.
fn held_to_finish(
    reader: &Store,
    own: &Client,
    job: &Job,
    watcher: &mut Watcher<FilesLink>,
    root: &Path,
    say: &mut dyn FnMut(&str),
    ended: (Ending, Outcome),
) -> (Ending, Outcome) {
    flush(watcher, say);
    let role = job.needs.role;
    let session = match own.read::<Session>(job.session) {
        Ok(Some(entry)) => entry.snapshot,
        // Without the session the rules cannot be read, and a job is not done on a guess.
        Ok(None) => {
            say(&format!(
                "cannot finish {}: the session does not exist",
                job.session
            ));
            return (Ending::Failed, Outcome::Failed);
        }
        Err(err) => {
            say(&format!(
                "cannot finish {}: cannot read it: {err}",
                job.session
            ));
            return (Ending::Failed, Outcome::Failed);
        }
    };
    if session.end.is_some() {
        return ended;
    }
    let now = Instant::now();
    let (unsynced, conflicts) = (watcher.unsynced(now), watcher.conflicts(now));
    let facts =
        match crate::finish::facts_of(reader, root, role, session.mission, unsynced, conflicts) {
            Ok(facts) => facts,
            Err(err) => {
                say(&format!("cannot finish {}: {err}", job.session));
                return (Ending::Failed, Outcome::Failed);
            }
        };
    let reasons = minifactory_model::check_finish(&facts);
    if reasons.is_empty() {
        return ended;
    }
    for reason in &reasons {
        say(&format!("cannot finish {}: {reason}", job.session));
    }
    (Ending::Failed, Outcome::Failed)
}

/// Waits for the agent, renewing the lease and passing the watcher over the drives, until
/// it ends or the second request to stop ends it.
fn watch(
    ctx: &Context<'_>,
    job: &Job,
    own: &Client,
    mut watcher: Option<&mut Watcher<FilesLink>>,
    say: &mut dyn FnMut(&str),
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
        if let Some(watcher) = watcher.as_deref_mut()
            && let Err(err) = watcher.step(at, &mut |line: &str| say(line))
        {
            say(&format!("the drives cannot be kept in step: {err}"));
        }
        std::thread::sleep(ctx.tuning.tick);
    }
}

pub(super) fn end(
    ctx: &Context<'_>,
    own: &Client,
    job: &Job,
    role: Role,
    how: Ending,
    outcome: Outcome,
    log: &[u8],
) -> Result<(), Failure> {
    let what = format!("cannot end job {}", job.id);
    let found = own
        .read::<Session>(job.session)
        .map_err(|err| Failure::new(&what, err, None))?
        .ok_or_else(|| Failure::new(&what, "the session does not exist", None))?;
    if found.snapshot.end.is_some() {
        // `minifactory finish` wrote the end, and the server closed the job with it: the
        // job's token is spent, so the log goes by the runner's own, and no second end is
        // written.
        if !log.is_empty()
            && let Err(err) = ctx.target.client.append_log(job.session, log, role)
        {
            warn_now(&format!("cannot keep the log of job {}: {err}", job.id));
        }
        return Ok(());
    }
    let finish = Finish {
        outcome,
        end: EndSession {
            actor: role,
            id: job.session,
            sequence: found.head.sequence(),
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
