//! What the view asks of a run of a mission's change (DEC-0078): a job's log by window,
//! the workflow file at the run's head, and a rerun of its failed jobs. Each reads or
//! writes the code host, never the store, and only for a run the mission recorded, so a
//! client cannot make the server read a run of some other repository's history.

use std::sync::Arc;

use minifactory_model::{CheckRun, EntityId, LogWindow, MissionEvent, MissionId, RunState};
use minifactory_protocol::{Event, Logged, Recorded, Refusal, RunWorkflow};

use crate::change_flow::FlowError;
use crate::checks_flow::blocking;
use crate::code::CodeBackend;
use crate::project::Project;

/// Run `run` as the mission last recorded it, or a refusal when it never did.
async fn recorded_run(
    project: &Project,
    mission: MissionId,
    run: u64,
) -> Result<CheckRun, FlowError> {
    let history: Vec<Logged> = project.history(EntityId::Mission(mission)).await?;
    history
        .iter()
        .rev()
        .find_map(|logged| match &logged.record {
            Recorded::Event(Event::Mission(MissionEvent::ChecksRecorded { run: seen, .. }))
                if seen.run == run =>
            {
                Some(seen.clone())
            }
            _ => None,
        })
        .ok_or_else(|| {
            FlowError::Refused(Refusal::not_found(format!(
                "{mission} recorded no run {run}"
            )))
        })
}

/// Which window of which job's log is asked for.
#[derive(Debug, Clone, Copy)]
pub struct Window<'a> {
    pub mission: MissionId,
    pub run: u64,
    pub job: &'a str,
    /// The first line; none asks for the end of the log.
    pub start: Option<usize>,
    pub limit: usize,
}

/// A window of the log of a job of a run.
pub async fn log(
    project: &Project,
    backend: &Arc<dyn CodeBackend>,
    repository: &str,
    window: Window<'_>,
) -> Result<LogWindow, FlowError> {
    let Window {
        mission,
        run,
        job,
        start,
        limit,
    } = window;
    if !recorded_run(project, mission, run)
        .await?
        .jobs
        .iter()
        .any(|recorded| recorded.name == job)
    {
        return Err(FlowError::Refused(Refusal::not_found(format!(
            "run {run} of {mission} has no job {job}"
        ))));
    }
    let (backend, repository, name) = (Arc::clone(backend), repository.to_owned(), job.to_owned());
    let text = blocking(move || backend.job_log(&repository, run, &name)).await?;
    Ok(match start {
        Some(start) => LogWindow::of(job, &text, start, limit),
        None => LogWindow::tail(job, &text, limit),
    })
}

/// The workflow file of run `run`.
pub async fn workflow(
    project: &Project,
    backend: &Arc<dyn CodeBackend>,
    repository: &str,
    mission: MissionId,
    run: u64,
) -> Result<RunWorkflow, FlowError> {
    recorded_run(project, mission, run).await?;
    let (backend, repository) = (Arc::clone(backend), repository.to_owned());
    let found = blocking(move || backend.workflow(&repository, run)).await?;
    Ok(RunWorkflow {
        path: found.path,
        text: found.text,
    })
}

/// Asks the host to run the failed jobs of run `run` again.
pub async fn rerun(
    project: &Project,
    backend: &Arc<dyn CodeBackend>,
    repository: &str,
    mission: MissionId,
    run: u64,
) -> Result<(), FlowError> {
    if recorded_run(project, mission, run).await?.state() != RunState::Failed {
        return Err(FlowError::Refused(Refusal::bad_request(format!(
            "run {run} of {mission} has no failed job to run again"
        ))));
    }
    let (backend, repository) = (Arc::clone(backend), repository.to_owned());
    blocking(move || backend.rerun_failed(&repository, run)).await
}
