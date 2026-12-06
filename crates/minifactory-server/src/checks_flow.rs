//! The server's part of the flow that reads the checks (DEC-0064, DEC-0085): a mission in
//! `checks` has a change, and the runs of the host's checks at that change's head, and
//! nowhere else, are recorded on the mission. When every run at the head passed, the
//! mission moves to `in review`; a pending run waits. A failed run opens a fix round, with
//! the failed jobs and the end of their logs as its items and no agent reading them first
//! (DEC-0021); the change's text then lists the round and its cause.
//!
//! The runs reach the server by webhook, or by a poll for a server the host cannot reach
//! (DEC-0104). Either way the host is asked for the runs at the head, so a notice only
//! says where to look.

use std::sync::Arc;
use std::time::Duration;

use minifactory_model::{
    Board, Change, ChangeId, ChangeRuns, CheckRun, ChecksOutcome, Declaration, EntityId, FailedJob,
    FixId, Group, Head, MilestoneSnapshot, MissionEvent, MissionId, MissionState, Role, RunState,
    failure_findings,
};
use minifactory_protocol::{
    Allocate, Command, Entity, Event, GroupWrite, Kind, Logged, Recorded, Refusal, TokenKind,
    Version, Versioned,
};
use ring::hmac;
use serde_json::Value;
use tokio::task::JoinHandle;

use crate::change_flow::FlowError;
use crate::code::{CodeBackend, CodeError};
use crate::project::Project;
use crate::writer::{Caller, Done, FLOW_TOKEN, Work};

/// What the server needs to read checks, beside the host's own credentials.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChecksSettings {
    /// The webhook's shared secret. Without one the webhook route answers 404.
    pub secret: Option<String>,
    /// How often to read the checks of every change in `checks`, if the host cannot
    /// reach this server.
    pub poll: Option<Duration>,
}

/// The names of the jobs that gate a project's changes, from its Settings (DEC-0074): the
/// gating workflow is one name or several separated by commas, and none means every job
/// does. Read at each use, so a change of Settings applies to the next look.
pub async fn gating_jobs(project: &Project) -> Result<Vec<String>, Refusal> {
    Ok(project
        .settings()
        .await?
        .settings
        .flow
        .gating_workflow
        .map(|names| {
            names
                .split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default())
}

/// Whether `header` is the host's signature of `body` under `secret`, in constant time.
pub fn signed(secret: &str, body: &[u8], header: &str) -> bool {
    let Some(hex) = header.strip_prefix("sha256=") else {
        return false;
    };
    let Some(expected) = unhex(hex) else {
        return false;
    };
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    hmac::verify(&key, body, &expected).is_ok()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(text.get(at..at + 2)?, 16).ok())
        .collect()
}

/// Where a webhook says to look: the changes it names and the head it saw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub changes: Vec<u64>,
    pub head: Option<Head>,
}

/// Reads a `check_run`, `check_suite` or `pull_request` delivery; any other event, or
/// one about no change, says nothing.
pub fn notice(event: &str, body: &[u8]) -> Option<Notice> {
    let payload: Value = serde_json::from_slice(body).ok()?;
    let numbers = |value: &Value| -> Vec<u64> {
        value
            .get("pull_requests")
            .and_then(Value::as_array)
            .map(|pulls| {
                pulls
                    .iter()
                    .filter_map(|pull| pull.get("number").and_then(Value::as_u64))
                    .collect()
            })
            .unwrap_or_default()
    };
    let (changes, head) = match event {
        "check_run" | "check_suite" => {
            let subject = payload.get(event)?;
            (
                numbers(subject),
                subject.get("head_sha").and_then(Value::as_str),
            )
        }
        "pull_request" => {
            let pull = payload.get("pull_request")?;
            (
                vec![pull.get("number").and_then(Value::as_u64)?],
                pull.pointer("/head/sha").and_then(Value::as_str),
            )
        }
        _ => return None,
    };
    (!changes.is_empty()).then(|| Notice {
        changes,
        head: head.map(|sha| Head(sha.to_owned())),
    })
}

/// What a look at one mission's checks came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    /// The mission is not in `checks`, or has no change.
    NotWaiting,
    /// The notice was about a head that is no longer the change's.
    OtherHead,
    Pending,
    Failed,
    Passed,
}

pub(crate) fn change_of(history: &[Logged]) -> Option<ChangeId> {
    // The latest one: a change opened after another is the one the checks belong to.
    history.iter().rev().find_map(|logged| {
        if let Recorded::Event(Event::Mission(MissionEvent::ChangeOpened { change, .. })) =
            &logged.record
        {
            Some(change.clone())
        } else {
            None
        }
    })
}

/// The last record of `run` at `head`, so an unchanged run is not recorded again.
fn last_recorded<'a>(history: &'a [Logged], run: &CheckRun) -> Option<&'a CheckRun> {
    history.iter().rev().find_map(|logged| {
        if let Recorded::Event(Event::Mission(MissionEvent::ChecksRecorded { run: seen, .. })) =
            &logged.record
            && seen.run == run.run
            && seen.head == run.head
        {
            Some(seen)
        } else {
            None
        }
    })
}

/// The heads whose runs already moved the mission out of `checks`, once or more.
fn judged_heads(history: &[Logged]) -> Vec<Head> {
    let mut judged = Vec::new();
    let mut since = Vec::new();
    for logged in history {
        if let Recorded::Event(Event::Mission(event)) = &logged.record {
            match event {
                MissionEvent::ChecksRecorded { run, .. } => since.push(run.head.clone()),
                MissionEvent::ChecksPassed { .. } | MissionEvent::ChecksFailed { .. } => {
                    judged.append(&mut since);
                }
                MissionEvent::Validated { .. }
                | MissionEvent::Started { .. }
                | MissionEvent::ReviewRequested { .. }
                | MissionEvent::ChangeOpened { .. }
                | MissionEvent::HumanRequested { .. }
                | MissionEvent::HumanApproved { .. }
                | MissionEvent::Merged { .. }
                | MissionEvent::Verdict { .. }
                | MissionEvent::Resolved { .. }
                | MissionEvent::Held { .. }
                | MissionEvent::Released { .. }
                | MissionEvent::Abandoned { .. }
                | MissionEvent::Conflicted { .. }
                | MissionEvent::Contradicted { .. } => {}
            }
        }
    }
    judged
}

pub(crate) async fn blocking<T: Send + 'static>(
    call: impl FnOnce() -> Result<T, CodeError> + Send + 'static,
) -> Result<T, FlowError> {
    tokio::task::spawn_blocking(call)
        .await
        .map_err(|err| FlowError::Join(err.to_string()))?
        .map_err(FlowError::Code)
}

/// Reads the runs at `mission`'s change's head, records those that changed, and moves the
/// mission to review when they all passed. `seen` is the head a webhook named: runs the
/// host reports for another head than the change's now are not the change's.
pub async fn refresh(
    project: &Project,
    backend: &Arc<dyn CodeBackend>,
    repository: &str,
    mission: MissionId,
    seen: Option<&Head>,
) -> Result<Seen, FlowError> {
    let gate = gating_jobs(project).await?;
    let id = EntityId::Mission(mission);
    let Some(Versioned {
        sequence,
        entity: Entity::Mission(snapshot),
    }) = project.entity(id).await?
    else {
        return Ok(Seen::NotWaiting);
    };
    let history = project.history(id).await?;
    let (MissionState::Checks, Some(change)) = (snapshot.state, change_of(&history)) else {
        return Ok(Seen::NotWaiting);
    };
    let repository_owned = repository.to_owned();
    let backend_call = Arc::clone(backend);
    let asked = change.clone();
    let ChangeRuns { head, runs } =
        blocking(move || backend_call.runs(&repository_owned, &asked)).await?;
    if seen.is_some_and(|seen| *seen != head) {
        return Ok(Seen::OtherHead);
    }
    // A round just finished: until the host shows the new push, the head is still the one
    // whose runs already ended the last checks, and those runs say nothing new.
    if judged_heads(&history).contains(&head) {
        return Ok(Seen::Pending);
    }
    // Checked again here, whatever the backend lists: a run at another head says nothing.
    let runs: Vec<CheckRun> = runs
        .into_iter()
        .filter(|run| run.head == head)
        .filter_map(|mut run| {
            if !gate.is_empty() {
                run.jobs.retain(|job| gate.contains(&job.name));
            }
            (!run.jobs.is_empty()).then_some(run)
        })
        .collect();
    let changed: Vec<&CheckRun> = runs
        .iter()
        .filter(|run| last_recorded(&history, run) != Some(*run))
        .collect();
    let mut changes: Vec<Change> = changed
        .iter()
        .map(|run| {
            Change::Mission(MissionEvent::ChecksRecorded {
                mission,
                run: (*run).clone(),
            })
        })
        .collect();
    let seen_state = if runs.iter().any(|run| run.state() == RunState::Failed) {
        Seen::Failed
    } else if runs.is_empty() || runs.iter().any(|run| run.state() == RunState::Pending) {
        Seen::Pending
    } else {
        Seen::Passed
    };
    if seen_state == Seen::Passed {
        // Where a valid review sends the mission is settled now, under the policies of
        // this moment (DEC-0074).
        let settings = project.settings().await?.settings;
        let route = minifactory_model::review_route(
            snapshot.mission.human_gate,
            settings.policy(minifactory_model::Gate::HumanBeforeMerge),
            settings.policy(minifactory_model::Gate::MergeOnValidReview),
        );
        changes.push(Change::Mission(MissionEvent::ChecksPassed {
            mission,
            route: Some(route),
        }));
    }
    if seen_state == Seen::Failed {
        let failed = failed_jobs(backend, repository, &change, &head, &runs).await?;
        let board = board_of(project, &snapshot).await?;
        // Numbers are taken before the group is judged, as the CLI does for a verdict: a
        // lost race wastes numbers and nothing else.
        let mut fixes = Vec::new();
        if board.next_round().is_some() {
            for _ in &failed {
                fixes.push(allocate_fix(project).await?);
            }
        }
        let group = board
            .decide(&Declaration::ChecksFailed {
                failures: failure_findings(&head, &failed),
                fixes,
            })
            .map_err(|err| FlowError::Refused(Refusal::model(err.to_string())))?;
        changes.extend(group.changes().iter().cloned());
    }
    if changes.is_empty() {
        return Ok(seen_state);
    }
    // A flow step is written on its mission's board, as the server speaking for the
    // coder whose step it follows; the token id says who really wrote.
    let write = GroupWrite {
        actor: Role::Coder,
        mission,
        changes: Group::new(changes),
        read: vec![Version { id, sequence }],
    };
    let done = project
        .write(
            Caller::new(FLOW_TOKEN, TokenKind::Runner),
            Work::Command(Command::Group(write)),
        )
        .await?;
    match done {
        Done::Written(_) => {
            let events = events_of(mission, changed.iter().map(|run| (*run).clone()).collect());
            warehoused(project, events).await;
        }
        // A replay was recorded, and warehoused, by the write it repeats.
        Done::Replayed(_)
        | Done::Allocated(_)
        | Done::Saved(_)
        | Done::Files(_)
        | Done::Logged { .. }
        | Done::Imported { .. }
        | Done::Claimed { .. }
        | Done::Leased { .. }
        | Done::Expired(_)
        | Done::Released(_) => {}
    }
    if seen_state == Seen::Failed {
        // The round is written; a host that refuses the new text leaves the old one up
        // until the next round, and the round is not undone for it.
        if let Err(err) = rewrite_text(project, backend, repository, mission, &change).await {
            eprintln!("text of change {change}: {err}");
        }
    }
    Ok(seen_state)
}

/// The failed jobs at `head`, once each, with the end of their logs: the jobs of the
/// failed runs, whose logs the host gives by name. A job whose log the host cannot give is
/// kept with none, since the failure itself is what opens the round.
async fn failed_jobs(
    backend: &Arc<dyn CodeBackend>,
    repository: &str,
    change: &ChangeId,
    head: &Head,
    runs: &[CheckRun],
) -> Result<Vec<FailedJob>, FlowError> {
    let mut names: Vec<&str> = Vec::new();
    for run in runs.iter().filter(|run| run.state() == RunState::Failed) {
        for job in run.jobs.iter().filter(|job| job.state == RunState::Failed) {
            if !names.contains(&job.name.as_str()) {
                names.push(&job.name);
            }
        }
    }
    let repository = repository.to_owned();
    let change = change.clone();
    let backend = Arc::clone(backend);
    let checks = blocking(move || backend.checks(&repository, &change)).await?;
    let logs = match checks.outcome {
        ChecksOutcome::Failed(jobs) if checks.head == *head => jobs,
        ChecksOutcome::Failed(_) | ChecksOutcome::Pending | ChecksOutcome::Passed => Vec::new(),
    };
    Ok(names
        .into_iter()
        .map(|name| FailedJob {
            name: name.to_owned(),
            log_tail: logs
                .iter()
                .find(|job| job.name == name)
                .map(|job| job.log_tail.clone())
                .unwrap_or_default(),
        })
        .collect())
}

/// The mission's board as the writer reads it: its milestones and every fix item of it.
pub(crate) async fn board_of(
    project: &Project,
    snapshot: &minifactory_model::MissionSnapshot,
) -> Result<Board, FlowError> {
    let mut milestones: Vec<MilestoneSnapshot> = Vec::new();
    for id in &snapshot.mission.milestones {
        if let Some(Versioned {
            entity: Entity::Milestone(found),
            ..
        }) = project.entity(EntityId::Milestone(*id)).await?
        {
            milestones.push(found);
        }
    }
    let mut fixes = Vec::new();
    for versioned in project.entities(Kind::Fix).await? {
        if let Entity::Fix(fix) = versioned.entity
            && fix.item.mission == snapshot.mission.id
        {
            fixes.push(fix);
        }
    }
    Board::from_snapshots(snapshot.clone(), milestones, fixes)
        .map_err(|err| FlowError::Refused(Refusal::model(err.to_string())))
}

pub(crate) async fn allocate_fix(project: &Project) -> Result<FixId, FlowError> {
    let done = project
        .write(
            Caller::new(FLOW_TOKEN, TokenKind::Runner),
            Work::Command(Command::Allocate(Allocate {
                kind: Kind::Fix,
                ticket_type: None,
            })),
        )
        .await?;
    match done {
        Done::Allocated(allocated) => match allocated.id {
            EntityId::Fix(id) => Ok(id),
            other => Err(FlowError::Refused(Refusal::internal(format!(
                "a fix number was asked for and {other} came back"
            )))),
        },
        Done::Written(_)
        | Done::Replayed(_)
        | Done::Saved(_)
        | Done::Files(_)
        | Done::Logged { .. }
        | Done::Imported { .. }
        | Done::Claimed { .. }
        | Done::Leased { .. }
        | Done::Expired(_)
        | Done::Released(_) => Err(FlowError::Refused(Refusal::internal(
            "a fix number was asked for and none came back",
        ))),
    }
}

/// Writes the change's title and body again, from the mission as it stands now.
async fn rewrite_text(
    project: &Project,
    backend: &Arc<dyn CodeBackend>,
    repository: &str,
    mission: MissionId,
    change: &ChangeId,
) -> Result<(), FlowError> {
    let Some(Versioned {
        entity: Entity::Mission(snapshot),
        ..
    }) = project.entity(EntityId::Mission(mission)).await?
    else {
        return Ok(());
    };
    let text = crate::change_flow::text_of(project, &snapshot).await?;
    let repository = repository.to_owned();
    let change = change.clone();
    let backend = Arc::clone(backend);
    blocking(move || backend.update_change(&repository, &change, &text)).await
}

/// The source of the events of the host's checks (DEC-0106). Their types are registered
/// with schemas (DEC-0090) even though the source is not a `minifactory://` one.
const CHECKS_SOURCE: &str = "checks://server";
use minifactory_model::event::registry::{CHECKS_JOB as JOB_EVENT, CHECKS_RUN as RUN_EVENT};

/// One event for each run and one for each of its jobs, as the warehouse sees them. A run
/// is recorded on the mission once per change of its state, and so are these.
fn events_of(mission: MissionId, runs: Vec<CheckRun>) -> Vec<minifactory_events::Event> {
    let now = now_ms();
    let time = minifactory_model::event::time::format_rfc3339(now);
    let mut events = Vec::new();
    for run in runs {
        let mut push = |kind: &str, data: Value| {
            // A failed random source loses telemetry, never the flow.
            if let Ok(id) = minifactory_events::new_id(now) {
                let mut event = minifactory_events::Event::new(id, CHECKS_SOURCE, kind, &time);
                event.mission = Some(mission.to_string());
                event.data = Some(data);
                events.push(event);
            }
        };
        push(
            RUN_EVENT,
            serde_json::json!({
                "run": run.run,
                "head": run.head.0,
                "state": run.state().as_str(),
                "jobs": run.jobs.len(),
            }),
        );
        for job in &run.jobs {
            push(
                JOB_EVENT,
                serde_json::json!({
                    "run": run.run,
                    "head": run.head.0,
                    "job": job.name,
                    "state": job.state.as_str(),
                }),
            );
        }
    }
    events
}

/// Appends `events` to the project's warehouse. A failure is said once on stderr: the run
/// is recorded on the mission already, and telemetry never holds a mission back.
async fn warehoused(project: &Project, events: Vec<minifactory_events::Event>) {
    let warehouse = project.warehouse().clone();
    let done = tokio::task::spawn_blocking(move || {
        let now = now_ms();
        let ack = warehouse.append_batch(&events, now)?;
        if ack.accepted > 0 {
            warehouse.evaluate_later(now);
        }
        Ok::<_, crate::ServerError>(ack)
    })
    .await;
    match done {
        Ok(Ok(_)) => {}
        Ok(Err(err)) => eprintln!("checks: cannot warehouse the runs: {err}"),
        Err(err) => eprintln!("checks: cannot warehouse the runs: {err}"),
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or(0)
}

/// The missions in `checks` whose change is one of `numbers`, or every one without them.
async fn waiting(project: &Project, numbers: Option<&[u64]>) -> Result<Vec<MissionId>, FlowError> {
    let mut found = Vec::new();
    for versioned in project.entities(Kind::Mission).await? {
        let Entity::Mission(snapshot) = versioned.entity else {
            // Any other kind is no mission waiting for checks.
            continue;
        };
        if snapshot.state != MissionState::Checks {
            continue;
        }
        let mission = snapshot.mission.id;
        if let Some(numbers) = numbers {
            let history = project.history(EntityId::Mission(mission)).await?;
            let named = change_of(&history)
                .is_some_and(|change| numbers.iter().any(|n| n.to_string() == change.as_str()));
            if !named {
                continue;
            }
        }
        found.push(mission);
    }
    Ok(found)
}

/// Reads the checks of the missions a notice names, or of every mission in `checks`.
pub async fn refresh_waiting(
    project: &Project,
    backend: &Arc<dyn CodeBackend>,
    repository: &str,
    notice: Option<&Notice>,
) -> Result<usize, FlowError> {
    let numbers = notice.map(|notice| notice.changes.as_slice());
    let head = notice.and_then(|notice| notice.head.as_ref());
    let missions = waiting(project, numbers).await?;
    // One mission's failure must not hide the others' checks from this delivery.
    let mut first_failure = None;
    for mission in &missions {
        if let Err(err) = refresh(project, backend, repository, *mission, head).await {
            first_failure.get_or_insert(err);
        }
    }
    match first_failure {
        Some(err) => Err(err),
        None => Ok(missions.len()),
    }
}

/// Reads every change's checks at `every` interval. A failure is said once on stderr and
/// the next tick tries again: a host that is down must not stop the project.
pub fn poll(
    project: Arc<Project>,
    backend: Arc<dyn CodeBackend>,
    repository: String,
    every: Duration,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut ticks = tokio::time::interval(every);
        loop {
            ticks.tick().await;
            if let Err(err) = refresh_waiting(&project, &backend, &repository, None).await {
                eprintln!("checks: {err}");
            }
        }
    })
}
