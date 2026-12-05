//! `minifactory run` (missions, or one phase) and `minifactory orchestrate` (the queue): missions
//! carried from ready to merged, one session at a time (DEC-0021, DEC-0040). The rule that says what comes next is pure; the loop that applies it
//! reaches the world only through [`Ports`].

use std::num::NonZeroU64;
use std::process::Command;

use crate::state::Store;
use anyhow::Result;
use minifactory_model::{
    Ending, EntityKind, MAX_MERGE_ROUNDS, MissionEvent, MissionId, MissionSnapshot, MissionState,
    Question, QuestionId, Role, Session, SessionEnd, SessionId,
};
use minifactory_store::Record;
use serde_json::json;

use crate::actor::{Actor, require_human};
use crate::failure::Failure;
use crate::output::{Output, warn_now};
use crate::run::{Turn, held_fix, held_why, turn, waiting_on};
use crate::session::{
    Ended, Relay, SessionError, Watch, exit_code, ignored_signals, spawn_and_wait_with,
};
use crate::{merge, mission, shown, worktree};
use queue::{Candidate, Disposition, Fate};

/// The most sessions one run launches: the coder, four reviews and three fixers.
pub const MAX_SESSIONS: usize = 8;

/// The sessions one merge round adds to a run: the coder's and the reviewer's.
const MERGE_ROUND_SESSIONS: usize = 2;

/// The exit codes of an agent ended by a hangup, an interrupt or a termination.
const SIGNAL_CODES: [i32; 3] = [129, 130, 143];

/// Starts the reason of every stop caused by an interrupt, a termination or a hangup.
const INTERRUPTED: &str = "interrupted";

/// The stop after an interrupt, a termination or a hangup: nothing more starts.
fn interrupt_stop(id: MissionId) -> Stop {
    Stop {
        reason: INTERRUPTED.to_owned(),
        next: format!("minifactory run {id}"),
    }
}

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
    let board = format!("minifactory show {id}");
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
            // Never a mission's turn: the steward is bound to the project (DEC-0051).
            Role::Steward => stop("the steward has no turn on a mission", board),
        },
        // Milestones under way at the start of a run are resumed; after a session of this
        // run they are something the human looks at before more sessions are spent.
        Turn::Milestones => match last {
            None => Step::Launch(Role::Coder),
            Some(_) => stop("the coder ended with milestones under way", board),
        },
        Turn::Human => stop(
            "a human decides",
            format!("minifactory mission resolve {id} done|abandoned"),
        ),
        Turn::Held => stop(&held_why(snapshot), held_fix(id)),
        Turn::Closed => match snapshot.state {
            MissionState::Done => Step::Merge,
            MissionState::Abandoned => stop("abandoned", board),
            // `turn` closes only these two; any other state would be a mission to look at.
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Problem
            | MissionState::Held => stop("the mission is not closed", board),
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

/// How a merge of a done mission ended, for the loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeEnd {
    Merged,
    /// The merge conflicted and a merge round is open (DEC-0042): the mission is running
    /// again, and the coder has the next turn.
    Reopened,
    /// The merge was refused: its stop, not an error.
    Stopped(Stop),
}

/// What the loop needs from the world.
pub trait Ports {
    /// The mission's board, read afresh.
    fn read(&mut self) -> Result<MissionSnapshot>;
    /// Runs the session of `role` to its end and says whether to go on.
    fn launch(&mut self, role: Role) -> Result<After>;
    /// Merges the mission.
    fn merge(&mut self) -> Result<MergeEnd>;
    /// Whether an interrupt, a termination or a hangup reached the run since it started.
    fn interrupted(&mut self) -> bool;
}

/// Applies [`next_step`] until the mission merges or a stop. Every pass either ends the
/// run or launches a session, and at most [`MAX_SESSIONS`] launch, plus the two of each of
/// the at most [`MAX_MERGE_ROUNDS`] merge rounds, so it always ends.
pub fn drive(id: MissionId, ports: &mut impl Ports) -> Result<Outcome> {
    let mut last = None;
    let mut launched = 0_usize;
    let mut allowed = MAX_SESSIONS;
    let mut reopened = 0_u8;
    loop {
        let snapshot = ports.read()?;
        match next_step(&snapshot, last) {
            Step::Stop(stop) => return Ok(Outcome::Stopped(stop)),
            Step::Merge => {
                if ports.interrupted() {
                    return Ok(Outcome::Stopped(interrupt_stop(id)));
                }
                match ports.merge()? {
                    MergeEnd::Merged => return Ok(Outcome::Merged),
                    MergeEnd::Stopped(stop) => return Ok(Outcome::Stopped(stop)),
                    MergeEnd::Reopened => {
                        reopened = reopened.saturating_add(1);
                        if reopened > MAX_MERGE_ROUNDS {
                            return Ok(Outcome::Stopped(Stop {
                                reason: format!("more than {MAX_MERGE_ROUNDS} merge rounds"),
                                next: format!("minifactory show {id}"),
                            }));
                        }
                        allowed = allowed.saturating_add(MERGE_ROUND_SESSIONS);
                    }
                }
            }
            Step::Launch(role) => {
                // Checked before the bound, so an interrupt is what the human is told.
                if ports.interrupted() {
                    return Ok(Outcome::Stopped(interrupt_stop(id)));
                }
                if launched >= allowed {
                    return Ok(Outcome::Stopped(Stop {
                        reason: format!("more than {allowed} sessions"),
                        next: format!("minifactory show {id}"),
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

/// What comes after a phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// `run --step` again: a session or the merge.
    Step,
    /// Only a human goes on, with this command.
    Human(Stop),
}

/// How a `--step` ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepEnd {
    /// A session ran and the mission may go on.
    Ran(Next),
    Merged,
    Stopped(Stop),
}

/// Whether, on `turn`, nothing is left for an agent: only a human can go on.
const fn human_turn(turn: Turn) -> bool {
    match turn {
        Turn::Human | Turn::Held | Turn::Closed => true,
        Turn::Agent(role) => match role {
            Role::Author | Role::Steward | Role::Human(_) => true,
            Role::Coder | Role::Reviewer | Role::Fixer => false,
        },
        Turn::Milestones => false,
    }
}

/// Takes the next phase on the mission: one session, or the merge of a done mission, and
/// says what comes after. A session that left the mission as it was is a stop, as in
/// [`drive`]; milestones still under way are the coder's to resume with the next step.
pub fn drive_step(id: MissionId, ports: &mut impl Ports) -> Result<StepEnd> {
    let snapshot = ports.read()?;
    let role = match next_step(&snapshot, None) {
        Step::Stop(stop) => return Ok(StepEnd::Stopped(stop)),
        Step::Merge => {
            if ports.interrupted() {
                return Ok(StepEnd::Stopped(interrupt_stop(id)));
            }
            return Ok(match ports.merge()? {
                MergeEnd::Merged => StepEnd::Merged,
                // The coder's turn is the next step.
                MergeEnd::Reopened => StepEnd::Ran(Next::Step),
                MergeEnd::Stopped(stop) => StepEnd::Stopped(stop),
            });
        }
        Step::Launch(role) => role,
    };
    if ports.interrupted() {
        return Ok(StepEnd::Stopped(interrupt_stop(id)));
    }
    match ports.launch(role)? {
        After::Continue => {}
        After::Stop(stop) => return Ok(StepEnd::Stopped(stop)),
    }
    let after = ports.read()?;
    let launched = Launched {
        role,
        before: Seen::of(&snapshot),
    };
    if turn(&after) == Turn::Milestones {
        return Ok(StepEnd::Ran(Next::Step));
    }
    Ok(match next_step(&after, Some(launched)) {
        Step::Launch(_) | Step::Merge => StepEnd::Ran(Next::Step),
        Step::Stop(stop) if human_turn(turn(&after)) => StepEnd::Ran(Next::Human(stop)),
        Step::Stop(stop) => StepEnd::Stopped(stop),
    })
}

/// What `minifactory run` was asked, with missions given.
pub struct Carry<'a> {
    pub ids: &'a [String],
    pub step: bool,
    pub dry_run: bool,
    pub timeout: Option<NonZeroU64>,
    pub json: bool,
}

/// What `minifactory orchestrate` was asked.
pub struct Request {
    pub timeout: Option<NonZeroU64>,
    pub json: bool,
}

/// The command that names the verb in every failure: `run` for missions, `orchestrate`
/// for the queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verb {
    Run,
    Orchestrate,
}

impl Verb {
    const fn name(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::Orchestrate => "orchestrate",
        }
    }
}

/// `minifactory run <MIS-ID>...`: each mission carried in the order given, or with `--step`
/// one phase of one mission. A stop on one mission ends the run.
pub fn carry_missions(request: &Carry<'_>) -> Result<Output> {
    require_human(Actor::from_env()?, "run")?;
    let ids: Vec<MissionId> = request
        .ids
        .iter()
        .map(|mission| shown::parse(mission, EntityKind::Mission))
        .collect::<Result<_, _>>()?;
    if request.dry_run {
        let mut outputs = Vec::new();
        for id in &ids {
            let output = dry_run_of(*id, request)?;
            let stopped = output.failure().is_some();
            outputs.push((*id, output));
            if stopped {
                break;
            }
        }
        return Ok(combine(outputs, false));
    }
    // Before the first read, so no signal of the whole run goes unseen.
    let watch = Watch::start().map_err(|why| {
        Failure::new(
            "cannot run",
            why,
            Some("run minifactory run where /proc is mounted".to_owned()),
        )
    })?;
    let mut outputs: Vec<(MissionId, Output)> = Vec::new();
    for id in &ids {
        if ids.len() > 1 && !request.json {
            crate::output::progress(&format!("carrying {id}"));
        }
        let output = if request.step {
            step_one(*id, request, &watch)?
        } else {
            run_one(*id, request, &watch)?
        };
        let stopped = output.failure().is_some();
        outputs.push((*id, output));
        if stopped {
            break;
        }
    }
    Ok(combine(outputs, true))
}

/// The output of a run over several missions: one mission's own, or the lines of each and
/// one value that lists them. The failure of the mission that stopped the run is the run's.
fn combine(mut outputs: Vec<(MissionId, Output)>, carried: bool) -> Output {
    if outputs.len() == 1
        && let Some((_, only)) = outputs.pop()
    {
        return only;
    }
    let mut text = Vec::new();
    let mut missions = Vec::new();
    let mut failure = None;
    let mut warnings = Vec::new();
    for (id, output) in &outputs {
        if !carried {
            text.push(format!("{id}:"));
        }
        text.extend(output.lines().iter().cloned());
        missions.push(output.value().clone());
        warnings.extend(output.warnings().iter().cloned());
        if failure.is_none() {
            failure = output.failure().cloned();
        }
    }
    let merged = failure.is_none()
        && outputs
            .iter()
            .all(|(_, o)| o.value()["merged"] == json!(true));
    let value = if carried {
        json!({ "merged": merged, "missions": missions })
    } else {
        json!({ "missions": missions })
    };
    let mut output = Output::new(text, value);
    for warning in warnings {
        output.warn(warning);
    }
    match failure {
        Some(failure) => output.failed(failure),
        None => output,
    }
}

/// The next phase of `id`, as a dry run says it: the launch command of the role whose turn
/// it is, the merge command, or the stop.
fn dry_run_of(id: MissionId, request: &Carry<'_>) -> Result<Output> {
    let store = crate::init::open()?;
    let snapshot = shown::read::<MissionSnapshot>(&store, id)?;
    drop(store);
    match next_step(&snapshot, None) {
        Step::Launch(role) => crate::run::run(&crate::run::Request {
            mission: &id.to_string(),
            role,
            timeout: request.timeout,
            dry_run: true,
            warn_outside: false,
        }),
        // The wording of `merge` for the same case; `merge.rs` is not shared with this file.
        Step::Merge if branch_merged(id)? => Ok(Output::new(
            vec![format!("already-merged {id}")],
            json!({ "mission": id.to_string(), "phase": null, "already_merged": true }),
        )
        .with_human(vec![
            crate::ui::ok(&format!("{id} already merged")),
            crate::ui::note("its branch is in the base, and nothing changed"),
        ])),
        Step::Merge => {
            let command = format!("minifactory run {id} --step");
            Ok(Output::new(
                vec![command.clone()],
                json!({ "mission": id.to_string(), "phase": "merge", "command": command }),
            ))
        }
        Step::Stop(stop) => Ok(stopped_output(Verb::Run, id, &stop, &[])),
    }
}

/// Whether the mission's branch is already in the base, so a merge has nothing to do.
fn branch_merged(id: MissionId) -> Result<bool> {
    let store = crate::init::open()?;
    store
        .branch_merged(id)
        .map_err(|err| Failure::store(format!("cannot read the branch of {id}"), &err).into())
}

/// The output of a mission that stopped: the stop line, and the failure that gives the exit.
fn stopped_output(verb: Verb, id: MissionId, stop: &Stop, steps: &[String]) -> Output {
    let value = json!({
        "mission": id.to_string(),
        "merged": false,
        "steps": steps,
        "stop": { "reason": stop.reason, "next": stop.next },
    });
    let mut output = Output::new(
        vec![
            format!("stopped {}", flat(&stop.reason)),
            format!("next {}", flat(&stop.next)),
        ],
        value,
    );
    // The human form says a stop once: the failure on stderr has `✗`, its reason and the
    // `→` line, whether or not the live screen was drawn. Saying it again on stdout would
    // repeat it.
    if crate::form::reader().form == crate::form::Form::Human {
        output = output.with_human(Vec::new());
    }
    output.failed(Failure::new(
        format!("{} {id} stopped", verb.name()),
        &stop.reason,
        Some(stop.next.clone()),
    ))
}

/// `minifactory orchestrate`: the queue.
pub fn run(request: &Request) -> Result<Output> {
    require_human(Actor::from_env()?, "orchestrate")?;
    // Before the first read, so no signal of the whole run goes unseen.
    let watch = Watch::start().map_err(|why| {
        Failure::new(
            "cannot orchestrate",
            why,
            Some("run minifactory orchestrate where /proc is mounted".to_owned()),
        )
    })?;
    run_queue(request, &watch)
}

fn run_one(id: MissionId, request: &Carry<'_>, watch: &Watch) -> Result<Output> {
    let mut live = Live::new(id, Verb::Run, request.timeout, request.json, watch);
    let outcome = match drive(id, &mut live) {
        Ok(outcome) => outcome,
        // A failure of the first read of the mission is the command's own error.
        Err(err) if !live.read_once => return Err(err),
        // Whatever fails after it is a stop, as for each mission of the queue.
        Err(_) if watch.raised() => Outcome::Stopped(interrupt_stop(id)),
        Err(err) => Outcome::Stopped(stop_of(
            &Failure::from_error(&err),
            &format!("minifactory show {id}"),
        )),
    };
    let stop = match &outcome {
        Outcome::Merged => None,
        Outcome::Stopped(stop) => Some(stop),
    };
    if stop.is_some() {
        live.leave_screen();
    }
    // A merge that stopped holds the mission as done, as in the queue (DEC-0042); a signal
    // seen first holds nothing (DEC-0026).
    let held = match stop {
        Some(stop) if live.merge_stopped && !watch.raised() => hold_stop(id, stop).err(),
        Some(_) | None => None,
    };
    let output = Ok(match stop {
        // The merge had started when the signal was seen, so it finished.
        None if watch.raised() => Output::new(
            vec![format!("merged {id} then-interrupted")],
            json!({ "mission": id.to_string(), "merged": true, "steps": live.steps, "stop": null }),
        )
        .failed(Failure::new(
            format!("run {id} interrupted"),
            "merged, then interrupted",
            None,
        )),
        None => Output::new(
            Vec::new(),
            json!({ "mission": id.to_string(), "merged": true, "steps": live.steps, "stop": null }),
        ),
        Some(stop) => stopped_output(Verb::Run, id, stop, &live.steps),
    });
    output.map(|mut output| {
        if let Some((_, why)) = held {
            output.warn(format!("{id} was not held: {}", flat(&why)));
        }
        output
    })
}

/// What `run <MIS-ID> --step` did: one phase, and what comes after it.
fn step_one(id: MissionId, request: &Carry<'_>, watch: &Watch) -> Result<Output> {
    let mut live = Live::new(id, Verb::Run, request.timeout, request.json, watch);
    let end = match drive_step(id, &mut live) {
        Ok(end) => end,
        Err(err) if !live.read_once => return Err(err),
        Err(_) if watch.raised() => StepEnd::Stopped(interrupt_stop(id)),
        Err(err) => StepEnd::Stopped(stop_of(
            &Failure::from_error(&err),
            &format!("minifactory show {id}"),
        )),
    };
    if matches!(end, StepEnd::Stopped(_)) {
        live.leave_screen();
    }
    let value = |merged: bool, next: Option<&str>, stop: Option<&Stop>| {
        json!({
            "mission": id.to_string(),
            "merged": merged,
            "steps": live.steps,
            "next": next,
            "stop": stop.map(|stop| json!({ "reason": stop.reason, "next": stop.next })),
        })
    };
    Ok(match end {
        StepEnd::Stopped(stop) => {
            let held = if live.merge_stopped && !watch.raised() {
                hold_stop(id, &stop).err()
            } else {
                None
            };
            let mut output = stopped_output(Verb::Run, id, &stop, &live.steps);
            output.insert("next", json!(null));
            if let Some((_, why)) = held {
                output.warn(format!("{id} was not held: {}", flat(&why)));
            }
            output
        }
        StepEnd::Merged if watch.raised() => Output::new(
            vec![format!("merged {id} then-interrupted")],
            value(true, None, None),
        )
        .failed(Failure::new(
            format!("run {id} interrupted"),
            "merged, then interrupted",
            None,
        )),
        StepEnd::Merged => Output::new(Vec::new(), value(true, None, None)),
        StepEnd::Ran(Next::Step) => {
            let command = format!("minifactory run {id} --step");
            Output::new(
                vec![format!("next {command}")],
                value(false, Some(&command), None),
            )
        }
        StepEnd::Ran(Next::Human(stop)) => Output::new(
            vec![
                format!("stopped {}", flat(&stop.reason)),
                format!("next {}", flat(&stop.next)),
            ],
            value(false, Some(&stop.next), Some(&stop)),
        ),
    })
}

/// The missions of the store as the queue sees them.
fn candidates_of(store: &Store) -> Result<Vec<Candidate>> {
    let what = "cannot orchestrate: cannot read the missions";
    let listing = store
        .list::<MissionId>()
        .map_err(|err| Failure::store(what, &err))?;
    let mut candidates = Vec::new();
    for id in listing.ids {
        let Some(entry) = store
            .read::<MissionSnapshot>(id)
            .map_err(|err| Failure::store(what, &err))?
        else {
            continue;
        };
        // The event log holds when the human validated it, as `minifactory log` shows.
        let validated = store
            .log::<MissionSnapshot>(id)
            .map_err(|err| Failure::store(what, &err))?
            .into_iter()
            .find_map(|logged| {
                matches!(logged.record, Record::Event(MissionEvent::Validated { .. }))
                    .then_some(logged.at)
            });
        // Only a done mission is tested: a running mission's fresh branch has no commit
        // of its own either, and must stay queued.
        let merged = entry.snapshot.state == MissionState::Done
            && store
                .branch_merged(id)
                .map_err(|err| Failure::store(what, &err))?;
        candidates.push(Candidate {
            snapshot: entry.snapshot,
            validated,
            merged,
        });
    }
    Ok(candidates)
}

/// The missions to carry, in order, as the store holds them now.
pub(crate) fn queue_of(store: &Store, questions: &[Question]) -> Result<Vec<MissionId>> {
    Ok(queue::build(&candidates_of(store)?, questions))
}

/// The next mission to carry that this run has not carried yet, read afresh: a mission
/// validated while the run goes is found here (DEC-0040).
fn next_of(store: &Store, carried: &[MissionId]) -> Result<Option<MissionId>> {
    Ok(queue::next(
        &candidates_of(store)?,
        &questions_of(store),
        carried,
    ))
}

/// A line of one line: runs of whitespace, newlines included, become one space.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Carries `id` with the loop of [`run_one`] and says what it became. A mission stopped
/// for any reason but an interrupt, a question or `problem` is held (DEC-0025).
fn carry(id: MissionId, request: &Request, watch: &Watch) -> Result<(Fate, Vec<String>)> {
    let mut live = Live::new(id, Verb::Orchestrate, request.timeout, request.json, watch);
    let outcome = match drive(id, &mut live) {
        Ok(outcome) => outcome,
        // A failure of one mission does not end the queue; a signal is its cause when seen.
        Err(_) if watch.raised() => Outcome::Stopped(interrupt_stop(id)),
        Err(err) => Outcome::Stopped(stop_of(
            &Failure::from_error(&err),
            &format!("minifactory show {id}"),
        )),
    };
    let stop = match outcome {
        Outcome::Merged => return Ok((Fate::Merged, live.steps)),
        Outcome::Stopped(stop) => stop,
    };
    let read = || -> Result<(MissionSnapshot, Vec<Question>)> {
        let store = crate::init::open()?;
        let snapshot = shown::read::<MissionSnapshot>(&store, id)?;
        Ok((snapshot, questions_of(&store)))
    };
    let (snapshot, questions) = match read() {
        Ok(read) => read,
        // The queue goes on: the stop is reported with what could not be done about it.
        Err(err) => {
            let fate = Fate::NotHeld {
                reason: flat(&stop.reason),
                why: flat(&Failure::from_error(&err).to_string()),
            };
            return Ok((fate, live.steps));
        }
    };
    let interrupted = watch.raised() || stop.reason.starts_with(INTERRUPTED);
    let fate = match queue::dispose(interrupted, &snapshot, &questions) {
        Disposition::Interrupted => Fate::Interrupted,
        Disposition::Waiting {
            question,
            first_line,
        } => Fate::Waiting {
            question,
            first_line,
        },
        Disposition::Problem => Fate::Problem,
        Disposition::Left(state) => Fate::Left(state),
        // Checked again right before the write: a hold decided before an interrupt is not
        // written after it (DEC-0026). Only the write of the record itself cannot be split.
        Disposition::Hold if watch.raised() => Fate::Interrupted,
        Disposition::Hold => match hold_stop(id, &stop) {
            Ok((reason, next)) => Fate::Held { reason, next },
            Err((reason, why)) => Fate::NotHeld { reason, why },
        },
    };
    Ok((fate, live.steps))
}

/// Records `stop` as the hold of `id` (DEC-0025): its reason and next command, one line
/// each, or the reason and why it could not be recorded.
fn hold_stop(id: MissionId, stop: &Stop) -> Result<(String, String), (String, String)> {
    let reason = match flat(&stop.reason) {
        blank if blank.is_empty() => "stopped".to_owned(),
        reason => reason,
    };
    let next = match flat(&stop.next) {
        blank if blank.is_empty() => format!("minifactory show {id}"),
        next => next,
    };
    let held = mission::hold(&id.to_string(), &reason, &next)
        .map_err(|err| Failure::from_error(&err).to_string())
        .and_then(|output| match output.failure() {
            Some(failure) => Err(failure.to_string()),
            None => Ok(()),
        });
    match held {
        Ok(()) => Ok((reason, next)),
        Err(why) => Err((reason, why)),
    }
}

/// The summary line of a mission. A merge or a hold that finished when a signal was seen
/// says so (DEC-0026): it was one write, and the signal stopped what came after.
fn line_of(id: MissionId, fate: &Fate, then: bool) -> String {
    match fate {
        Fate::Merged if then => format!("mission {id} merged then-interrupted"),
        Fate::Held { reason, .. } if then => {
            format!("mission {id} held then-interrupted {reason}")
        }
        Fate::Merged
        | Fate::Held { .. }
        | Fate::Waiting { .. }
        | Fate::Problem
        | Fate::Left(_)
        | Fate::NotHeld { .. }
        | Fate::Interrupted
        | Fate::NotReached => fate.line(id),
    }
}

fn run_queue(request: &Request, watch: &Watch) -> Result<Output> {
    let store = crate::init::open()?;
    let mut carried: Vec<MissionId> = Vec::new();
    // What passed its delay while nobody ran is assumed before the queue is read.
    crate::question::assume_due(&store)?;
    let mut next = next_of(&store, &carried)?;
    drop(store);
    if next.is_none() {
        return Ok(Output::new(
            vec!["queue empty".to_owned()],
            json!({ "merged": true, "missions": [] }),
        ));
    }
    let mut fates: Vec<(MissionId, Fate, Vec<String>)> = Vec::new();
    // For each fate, whether a signal was seen by the time it was complete.
    let mut then: Vec<bool> = Vec::new();
    let mut interrupted = false;
    // What was said about the steward after each mission, and whether an attempt of this
    // run recorded no session.
    let mut stewards: Vec<steward::Entry> = Vec::new();
    let mut recorded_none = false;
    while let Some(id) = next {
        // An interrupt between two missions, or during one, starts nothing more.
        interrupted = interrupted || watch.raised();
        if interrupted {
            break;
        }
        carried.push(id);
        if !request.json {
            crate::output::progress(&format!("carrying {id}"));
        }
        let (fate, steps) = carry(id, request, watch)?;
        interrupted = fate == Fate::Interrupted;
        then.push(watch.raised());
        fates.push((id, fate, steps));
        // Between two missions, a steward is launched when it is due; not after an
        // interrupt, which starts nothing more (DEC-0026).
        if !interrupted
            && !watch.raised()
            && let Some(entry) = steward::after_mission(id, request, watch, &mut recorded_none)
        {
            stewards.push(entry);
            // A signal seen during the steward ends the queue as between two missions.
            interrupted = watch.raised();
        }
        // Read again: a mission validated while this one ran is carried too.
        let store = crate::init::open()?;
        crate::question::assume_due(&store)?;
        next = next_of(&store, &carried)?;
    }
    if interrupted && next.is_some() {
        // After an interrupt, the missions still queued were not reached.
        let store = crate::init::open()?;
        let questions = questions_of(&store);
        let rest = queue_of(&store, &questions)?;
        for id in rest.into_iter().filter(|each| !carried.contains(each)) {
            fates.push((id, Fate::NotReached, Vec::new()));
            then.push(false);
        }
    }
    interrupted = interrupted || watch.raised();
    let merged = fates.iter().all(|(_, fate, _)| fate.merged());
    let lines: Vec<String> = fates
        .iter()
        .zip(&then)
        .map(|((id, fate, _), then)| line_of(*id, fate, *then))
        .collect();
    // The line of a steward follows the line of the mission it came after.
    let mut text = Vec::new();
    for ((id, ..), line) in fates.iter().zip(&lines) {
        text.push(line.clone());
        text.extend(
            stewards
                .iter()
                .filter(|entry| entry.after == *id)
                .map(steward::Entry::line),
        );
    }
    let mut value = json!({
        "merged": merged,
        "missions": fates
            .iter()
            .zip(&lines)
            .map(|((id, fate, steps), line)| {
                let mut entry = json!({
                    "mission": id.to_string(),
                    "result": fate.name(),
                    "line": line,
                    "steps": steps,
                });
                if let (Fate::Held { reason, next }, serde_json::Value::Object(map)) =
                    (fate, &mut entry)
                {
                    map.insert("reason".to_owned(), json!(reason));
                    map.insert("next".to_owned(), json!(next));
                }
                entry
            })
            .collect::<Vec<_>>(),
    });
    if !stewards.is_empty()
        && let serde_json::Value::Object(map) = &mut value
    {
        map.insert(
            "stewards".to_owned(),
            stewards.iter().map(steward::Entry::json).collect(),
        );
    }
    let output = Output::new(text, value);
    if merged && watch.raised() {
        // The last mission merged and the signal came with it: the run was interrupted.
        return Ok(output.failed(Failure::new(
            "orchestrate interrupted",
            "the last mission merged, then interrupted",
            None,
        )));
    }
    if merged {
        return Ok(output);
    }
    let unmerged: Vec<String> = fates
        .iter()
        .filter(|(_, fate, _)| !fate.merged())
        .map(|(id, fate, _)| format!("{id} {}", fate.name()))
        .collect();
    let fix = if interrupted {
        "minifactory orchestrate"
    } else {
        "minifactory status"
    };
    Ok(output.failed(Failure::new(
        format!(
            "orchestrate left {} of {} missions unmerged",
            unmerged.len(),
            fates.len()
        ),
        unmerged.join(", "),
        Some(fix.to_owned()),
    )))
}

/// The world: the store, the worktree, `minifactory run` as a child process and the merge.
struct Live<'a> {
    id: MissionId,
    verb: Verb,
    text: String,
    timeout: Option<NonZeroU64>,
    json: bool,
    /// When the mission was taken up, for the total on the screen's last line.
    begun: std::time::Instant,
    steps: Vec<String>,
    /// Whether the mission was read once: what fails before is not a stop.
    read_once: bool,
    /// Whether the merge ended in a stop, which holds the mission as `done` (DEC-0042).
    merge_stopped: bool,
    /// Signals noticed since the run started, in any step, not only during a session.
    watch: &'a Watch,
    /// The screen drawn in place while the mission is carried, when the reader is a
    /// person at a terminal (DEC-0041).
    screen: Option<crate::live::Screen>,
    /// How `checks` and `merge` ended, for the screen that stays on the last drawing.
    ending: (crate::live::Ended, crate::live::Ended),
}

impl<'a> Live<'a> {
    fn new(
        id: MissionId,
        verb: Verb,
        timeout: Option<NonZeroU64>,
        json: bool,
        watch: &'a Watch,
    ) -> Self {
        Self {
            id,
            verb,
            text: id.to_string(),
            timeout,
            json,
            begun: std::time::Instant::now(),
            steps: Vec::new(),
            read_once: false,
            merge_stopped: false,
            watch,
            ending: (crate::live::Ended::NotRun, crate::live::Ended::NotRun),
            screen: (crate::live::enabled() && !json).then(|| {
                crate::live::Screen::new(crate::live::Frame {
                    id: id.to_string(),
                    ..crate::live::Frame::default()
                })
            }),
        }
    }
}

impl Live<'_> {
    /// Before a stop is printed: the screen with the mission's history, drawn if nothing was
    /// yet, and a blank line under it.
    fn leave_screen(&mut self) {
        if let Some(screen) = &mut self.screen {
            screen.stop();
        }
    }

    fn what(&self) -> String {
        format!("cannot {} {}", self.verb.name(), self.id)
    }

    /// One line per step, printed as it happens so a long session shows progress; with
    /// `--json` only the final value speaks.
    fn say(&mut self, line: String) {
        if let Some(screen) = &mut self.screen {
            // The screen speaks for the phases; the merge ends it.
            if let Some(merged) = line.strip_prefix("merged ") {
                let (checks, merge) = self.ending;
                let frame = crate::live::with_ending(screen.frame_mut().clone(), checks, merge);
                *screen.frame_mut() = frame;
                // `<id> into <base> at <commit>`: the commit as git abbreviates it.
                let short = match merged.rsplit_once(" at ") {
                    Some((head, commit)) => {
                        format!("{head} at {}", commit.chars().take(7).collect::<String>())
                    }
                    None => merged.to_owned(),
                };
                let total = crate::live::elapsed(self.begun.elapsed().as_secs(), false);
                screen.finish(&crate::ui::ok(&format!("merged {short}  {total}")));
            }
        } else if !self.json {
            crate::output::progress(&line);
        }
        self.steps.push(line);
    }
}

/// The phases `snapshot`'s mission went through before this call, from its recorded
/// sessions. The screen is only a view: sessions that cannot be read are left out.
fn history_of(store: &Store, snapshot: &MissionSnapshot) -> Vec<crate::live::Phase> {
    let id = snapshot.mission.id;
    let sessions: Vec<Session> = session_ids(store)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|each| store.read::<Session>(each).ok().flatten())
        .filter(|entry| entry.snapshot.mission == Some(id))
        .map(|entry| entry.snapshot)
        .collect();
    // Only a done mission can have been merged; a store that cannot say has not merged.
    let merged = snapshot.state == MissionState::Done && store.branch_merged(id).unwrap_or(false);
    crate::live::history(&sessions, merged, crate::write::now())
}

/// How the checks and the merge ended, from what the merge reported and the seconds the
/// whole attempt took: the checks took what their entries say, the merge the rest. A
/// check that did not pass is the failure, and the merge never ran; otherwise a failure
/// is the merge's.
fn ending_of(output: &Output, total: u64) -> (crate::live::Ended, crate::live::Ended) {
    use crate::live::Ended;
    let value: serde_json::Value = serde_json::from_str(&output.json_line()).unwrap_or_default();
    let entries = value
        .get("checks")
        .and_then(serde_json::Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let seconds: f64 = entries
        .iter()
        .filter_map(|entry| entry.get("seconds").and_then(serde_json::Value::as_f64))
        .sum();
    // Rounded down to the whole seconds the screen shows, and never past the total.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a sum of durations: not negative, and far below u64"
    )]
    let checks = (seconds.max(0.0) as u64).min(total);
    let check_failed = entries
        .iter()
        .any(|entry| entry.get("result").and_then(serde_json::Value::as_str) != Some("passed"));
    match (check_failed, output.failure().is_some()) {
        (true, _) => (Ended::Failed(checks), Ended::NotRun),
        (false, true) => (Ended::Passed(checks), Ended::Failed(total - checks)),
        (false, false) => (Ended::Passed(checks), Ended::Passed(total - checks)),
    }
}

/// A failure as the stop it is: its cause, and its fix as the next command, or `next`
/// when it has none.
fn stop_of(failure: &Failure, next: &str) -> Stop {
    let value = failure.json_value();
    let text = |key: &str| {
        value
            .get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    Stop {
        reason: text("why").unwrap_or_else(|| failure.to_string()),
        // A failure with no fix still tells the human what to run: every stop does.
        next: text("fix")
            .filter(|fix| !fix.trim().is_empty())
            .unwrap_or_else(|| next.to_owned()),
    }
}

/// The identifiers of every session of the store.
fn session_ids(store: &Store) -> Result<Vec<SessionId>, Failure> {
    let listing = store
        .list::<SessionId>()
        .map_err(|err| Failure::store("cannot orchestrate: cannot list the sessions", &err))?;
    Ok(listing.ids)
}

/// Every question of the store. A store that cannot list them gives none, and a question
/// that cannot be read is left to `list questions`, which reports it: callers have a
/// fallback for a question they do not find.
pub(crate) fn questions_of(store: &Store) -> Vec<Question> {
    let mut questions = Vec::new();
    if let Ok(listing) = store.list::<QuestionId>() {
        for question in listing.ids {
            if let Ok(Some(entry)) = store.read::<Question>(question) {
                questions.push(entry.snapshot);
            }
        }
    }
    questions
}

/// Redraws the screen with the session that runs now and the tail of its log, if the
/// refresh time has passed.
fn redraw(
    screen: &mut crate::live::Screen,
    id: MissionId,
    role: Role,
    known: Option<SessionId>,
    common_dir: &std::path::Path,
    started: std::time::Instant,
) {
    if !screen.due() {
        return;
    }
    let mut frame = screen.frame_mut().clone();
    let Ok(store) = crate::init::open() else {
        return;
    };
    // The phase runs once its session is recorded: a launch `run` refuses leaves none, and
    // is never drawn as running.
    let Some(session) = latest_session(&store, id, role, known) else {
        return;
    };
    let tail = crate::logs::tail(
        &crate::logs::path(common_dir, session.id),
        crate::live::TAIL_LINES,
    )
    .unwrap_or_default();
    frame.phases.push(crate::live::Phase {
        label: role.to_string(),
        state: crate::live::PhaseState::Running {
            session: session.id.to_string(),
            seconds: started.elapsed().as_secs(),
        },
    });
    frame.tail = tail;
    screen.draw_frame(&crate::live::with_pending(frame));
}

/// The newest session of `role` on `id` started after `known`, which `run` made.
fn latest_session(
    store: &Store,
    id: MissionId,
    role: Role,
    known: Option<SessionId>,
) -> Option<Session> {
    let mut latest = None;
    for session in session_ids(store)
        .ok()?
        .into_iter()
        .filter(|each| Some(*each) > known)
    {
        if let Ok(Some(entry)) = store.read::<Session>(session)
            && entry.snapshot.mission == Some(id)
            && entry.snapshot.role == role
        {
            latest = Some(entry.snapshot);
        }
    }
    latest
}

/// How many seconds a session ran: until its end, or until now while it has none.
fn seconds_of(session: &Session) -> u64 {
    let until = match session.end {
        Some(SessionEnd::Ended { at, .. } | SessionEnd::Lost { at }) => at,
        None => crate::write::now(),
    };
    until
        .as_unix_seconds()
        .saturating_sub(session.started_at.as_unix_seconds())
}

impl Live<'_> {
    /// What to do once `session` of `role` ended: stop on an interrupt or a question,
    /// otherwise go on, and let the board say whether the mission moved.
    fn after(&self, store: &Store, role: Role, session: &Session, interrupted: bool) -> After {
        let id = self.id;
        let ending = match session.end {
            Some(SessionEnd::Ended { how, .. }) => Some(how),
            Some(SessionEnd::Lost { .. }) | None => None,
        };
        if interrupted || ending == Some(Ending::Interrupted) {
            return After::Stop(interrupt_stop(id));
        }
        // `run` reads a signal it caught only while the agent still runs, so an agent that
        // ends on the terminal's interrupt within one poll is recorded as exited; its code
        // is 128 and the signal's number (HUP, INT, TERM). The board may have moved
        // before it, and the next step must not be taken on a Ctrl-C.
        if let Some(Ending::Exited { code }) = ending
            && SIGNAL_CODES.contains(&code)
        {
            return After::Stop(Stop {
                reason: format!("{INTERRUPTED}: the {role} ended by a signal (exit code {code})"),
                next: format!("minifactory run {id}"),
            });
        }
        if ending != Some(Ending::Waiting) {
            return After::Continue;
        }
        let questions = questions_of(store);
        match waiting_on(&questions, id, role) {
            Some(question) => After::Stop(Stop {
                reason: format!(
                    "the {role} waits for the answer to {}: {}",
                    question.id,
                    question.first_line()
                ),
                next: format!("minifactory answer {} <TEXT>", question.id),
            }),
            None => After::Stop(Stop {
                reason: format!("the {role} waits for an answer"),
                next: "minifactory status".to_owned(),
            }),
        }
    }
}

impl Ports for Live<'_> {
    fn interrupted(&mut self) -> bool {
        self.watch.raised()
    }

    fn read(&mut self) -> Result<MissionSnapshot> {
        let store = crate::init::open()?;
        let snapshot = shown::read::<MissionSnapshot>(&store, self.id)?;
        let first = !self.read_once;
        self.read_once = true;
        if let Some(screen) = &mut self.screen {
            if first {
                // What the mission went through before this call opens the screen.
                screen.frame_mut().phases = history_of(&store, &snapshot);
            }
            let mission = &snapshot.mission;
            let word = |value: Option<String>| value.unwrap_or_else(|| "none".to_owned());
            let frame = screen.frame_mut();
            frame.title.clone_from(&mission.title);
            frame.meta = format!(
                "difficulty {} · model {}",
                word(mission.difficulty.map(|difficulty| difficulty.to_string())),
                word(mission.model.as_ref().map(ToString::to_string)),
            );
            if snapshot.merge_rounds > 0 {
                frame
                    .meta
                    .push_str(&format!(" · merge round {}", snapshot.merge_rounds));
            }
        }
        Ok(snapshot)
    }

    fn launch(&mut self, role: Role) -> Result<After> {
        // A signal seen by the watch is the cause of whatever ended this step: `git` or
        // the new `run` killed by it, a store read cut short. The human is told so.
        match self.start_session(role) {
            Err(_) if self.watch.raised() => Ok(After::Stop(interrupt_stop(self.id))),
            other => other,
        }
    }

    fn merge(&mut self) -> Result<MergeEnd> {
        let end = self.merge_end();
        if matches!(end, Ok(MergeEnd::Stopped(_))) {
            self.merge_stopped = true;
        }
        end
    }
}

impl Live<'_> {
    fn merge_end(&mut self) -> Result<MergeEnd> {
        let run = format!("minifactory run {}", self.id);
        let began = std::time::Instant::now();
        let tried = merge::try_said(&self.text);
        let (output, said) = match tried {
            Ok(merge::Tried::Merged(output, said)) => (output, said),
            Ok(merge::Tried::Conflicted(conflict)) => return self.conflicted(&conflict),
            Err(err) => {
                return Ok(MergeEnd::Stopped(stop_of(&Failure::from_error(&err), &run)));
            }
        };
        self.ending = ending_of(&output, began.elapsed().as_secs());
        if let Some(failure) = output.failure() {
            // The screen that stays shows which phase failed and the one that never ran.
            if let Some(screen) = &mut self.screen {
                let (checks, merge) = self.ending;
                let frame = crate::live::with_ending(screen.frame_mut().clone(), checks, merge);
                screen.draw_frame(&frame);
            }
            return Ok(MergeEnd::Stopped(stop_of(failure, &run)));
        }
        for warning in output.warnings() {
            warn_now(warning);
        }
        for line in said {
            self.say(line);
        }
        Ok(MergeEnd::Merged)
    }
}

impl Live<'_> {
    /// A merge that conflicted: the mission goes back to its coder for a merge round, or
    /// stops once it has had its last (DEC-0042).
    fn conflicted(&mut self, conflict: &merge::Conflict) -> Result<MergeEnd> {
        let id = self.id;
        let store = crate::init::open()?;
        let snapshot = shown::read::<MissionSnapshot>(&store, id)?;
        if snapshot.merge_rounds >= MAX_MERGE_ROUNDS {
            return Ok(MergeEnd::Stopped(Stop {
                reason: format!(
                    "the merge of {id} into {} conflicted again after {MAX_MERGE_ROUNDS} merge rounds, in {}",
                    conflict.base,
                    conflict.paths.join(", ")
                ),
                next: format!(
                    "resolve on minifactory/{id}, then minifactory mission release {id} and minifactory run {id}"
                ),
            }));
        }
        mission::open_merge_round(&store, id, &conflict.base, &conflict.tip, &conflict.paths)?;
        self.say(format!(
            "conflict {id} merge round {} {}",
            snapshot.merge_rounds.saturating_add(1),
            conflict.paths.join(" ")
        ));
        Ok(MergeEnd::Reopened)
    }

    fn start_session(&mut self, role: Role) -> Result<After> {
        let id = self.id;
        let what = self.what();
        // A signal that came while nothing ran leaves nothing started.
        if self.watch.raised() {
            return Ok(After::Stop(interrupt_stop(id)));
        }
        worktree::run(&self.text, false)?;
        if self.watch.raised() {
            return Ok(After::Stop(interrupt_stop(id)));
        }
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
        command
            .arg("run")
            .arg(&self.text)
            .arg("--launch")
            .arg(role.as_str());
        if let Some(seconds) = self.timeout {
            command.arg("--timeout").arg(seconds.to_string());
        }
        command.current_dir(&path);
        // The launch is ours: `run --launch` refuses a caller that did not set this.
        command.env(crate::run::LAUNCHED_BY_VAR, std::process::id().to_string());
        if self.screen.is_some() {
            command.env(crate::live::QUIET_VAR, "1");
        }
        let ignored = ignored_signals().map_err(|why| {
            Failure::new(
                &what,
                why,
                Some(
                    "run minifactory where /proc is mounted: it reads which signals its caller ignores"
                        .to_owned(),
                ),
            )
        })?;
        let common_dir = store.common_dir().to_path_buf();
        // The store is closed while the session runs: `run` writes to it.
        drop(store);
        // Checked again as late as possible: a signal sent before the fork never reaches
        // the new `run`, whose agent would then do its whole step.
        if self.watch.raised() {
            return Ok(After::Stop(interrupt_stop(id)));
        }
        // A signal that lands between the check above and the fork is raised by now and
        // was sent before the child existed: the new `run` gets it from the spawn. Every
        // signal reaches the session while it runs, as a `kill` aimed at this pid alone
        // would not reach it otherwise.
        let relay = Relay {
            raised: self.watch.pending(),
            all: true,
        };
        let watch = self.watch;
        let mut screen = self.screen.take();
        let started = std::time::Instant::now();
        let mut tick = || {
            if let Some(screen) = &mut screen {
                redraw(screen, id, role, known, &common_dir, started);
            }
        };
        let ended = spawn_and_wait_with(command, None, ignored, relay, Some(watch), &mut tick);
        self.screen = screen;
        let ended = ended.map_err(|err| {
            let why = match err {
                SessionError::NotStarted(_) => {
                    format!("cannot launch minifactory run: {err}")
                }
                SessionError::NotWaited(_) => {
                    format!("cannot wait for minifactory run: {err}")
                }
            };
            Failure::new(&what, why, None)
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
                && entry.snapshot.mission == Some(id)
                && entry.snapshot.role == role
            {
                latest = Some(entry.snapshot);
            }
        }
        let Some(session) = latest else {
            // `run` refused or could not start: its own message was printed above. Or the
            // signal killed it before it recorded a session.
            if interrupted || self.watch.raised() {
                return Ok(After::Stop(interrupt_stop(id)));
            }
            return Ok(After::Stop(Stop {
                reason: format!(
                    "minifactory run launched no {role} session (exit code {code}); its failure is printed above"
                ),
                next: format!("minifactory run {id} --dry-run"),
            }));
        };
        if let Some(screen) = &mut self.screen {
            let how = shown::session_words(&session);
            let state = if how == "exited 0" {
                crate::live::PhaseState::Done {
                    session: session.id.to_string(),
                    seconds: seconds_of(&session),
                }
            } else {
                crate::live::PhaseState::Stopped {
                    session: session.id.to_string(),
                    seconds: seconds_of(&session),
                    how,
                }
            };
            screen.frame_mut().phases.push(crate::live::Phase {
                label: role.to_string(),
                state,
            });
            let frame = crate::live::with_pending(screen.frame_mut().clone());
            screen.draw_frame(&frame);
        }
        self.say(format!(
            "phase {role} {} {} {}s",
            session.id,
            shown::session_words(&session),
            seconds_of(&session)
        ));
        Ok(self.after(&store, role, &session, interrupted))
    }
}

pub mod queue;
mod steward;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod ending_tests {
    use super::*;
    use crate::live::Ended;

    fn merged(results: &[(&str, f64)]) -> Output {
        let checks: Vec<_> = results
            .iter()
            .map(|(result, seconds)| json!({ "result": result, "seconds": seconds }))
            .collect();
        Output::new(Vec::new(), json!({ "merged": true, "checks": checks }))
    }

    #[test]
    fn a_merge_that_passed_gives_the_checks_their_seconds_and_the_merge_the_rest() {
        let output = merged(&[("passed", 4.4), ("passed", 3.0)]);
        assert_eq!(ending_of(&output, 9), (Ended::Passed(7), Ended::Passed(2)));
    }

    #[test]
    fn a_failing_check_is_the_failure_and_the_merge_never_ran() {
        let output = merged(&[("passed", 2.0), ("failed", 5.0)]).failed(Failure::new(
            "cannot merge",
            "a check failed",
            None,
        ));
        assert_eq!(ending_of(&output, 8), (Ended::Failed(7), Ended::NotRun));
    }

    #[test]
    fn a_failure_after_passing_checks_is_the_merges() {
        let output = merged(&[("passed", 2.0)]).failed(Failure::new("cannot merge", "why", None));
        assert_eq!(ending_of(&output, 5), (Ended::Passed(2), Ended::Failed(3)));
    }

    #[test]
    fn checks_never_take_longer_than_the_whole_attempt() {
        let output = merged(&[("passed", 30.0)]);
        assert_eq!(ending_of(&output, 4), (Ended::Passed(4), Ended::Passed(0)));
    }
}
