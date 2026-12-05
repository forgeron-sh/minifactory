//! The server's part of the flow that merges (DEC-0064, DEC-0085): a mission that is `done`
//! with a change open and not merged yet has its change squash-merged through the host,
//! once the checks at the change's head are green. A conflict the host reports is a merge
//! round for the coder (DEC-0042), not a hold. A mission that goes through a human gate is
//! `human` until a human approves, which makes it `done` and so merges it here.
//!
//! The server holds no clone of the code: the base moves on the host, and a local clone
//! follows it by fetch.

use std::sync::Arc;

use minifactory_model::{
    ChangeId, ChangeRuns, CheckRun, Declaration, EntityId, Group, Head, Mergeability, MissionEvent,
    MissionId, MissionState, Role, RunState, mission_branch,
};
use minifactory_protocol::{
    Command, Entity, Event, GroupWrite, Kind, Logged, Recorded, Refusal, TokenKind, Version,
    Versioned,
};
use tokio::task::JoinHandle;

use crate::change_flow::FlowError;
use crate::checks_flow::{allocate_fix, blocking, board_of, change_of};
use crate::code::CodeBackend;
use crate::project::Project;
use crate::writer::{Caller, Done, FLOW_TOKEN, Work};

/// What a look at one mission's merge came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Merging {
    /// The mission is not `done`, has no change, or was merged already.
    NotWaiting,
    /// The checks at the head are not all green: nothing merges on a red or pending run.
    ChecksNotGreen,
    /// The change's head is no longer the one whose checks passed before the review: the
    /// code at the head was not reviewed, so nothing merges.
    HeadMoved,
    /// The host has not worked out whether the change merges: ask again later.
    Unknown,
    Merged,
    /// The host reported a conflict and a merge round is open.
    Conflicted,
}

/// The head of the last run recorded for the change: the one the review followed.
fn reviewed_head(history: &[Logged]) -> Option<&Head> {
    history
        .iter()
        .rev()
        .find_map(|logged| match &logged.record {
            Recorded::Event(Event::Mission(MissionEvent::ChecksRecorded { run, .. })) => {
                Some(&run.head)
            }
            Recorded::Event(_) | Recorded::Created(_) => None,
        })
}

fn merged(history: &[Logged]) -> bool {
    history.iter().any(|logged| {
        matches!(
            &logged.record,
            Recorded::Event(Event::Mission(MissionEvent::Merged { .. }))
        )
    })
}

/// Whether every run at the head passed, restricted to the gating jobs when some are named.
fn green(runs: &ChangeRuns, gate: &[String]) -> bool {
    let at_head: Vec<CheckRun> = runs
        .runs
        .iter()
        .filter(|run| run.head == runs.head)
        .filter_map(|run| {
            let mut run = run.clone();
            if !gate.is_empty() {
                run.jobs.retain(|job| gate.contains(&job.name));
            }
            (!run.jobs.is_empty()).then_some(run)
        })
        .collect();
    !at_head.is_empty() && at_head.iter().all(|run| run.state() == RunState::Passed)
}

async fn write_flow(
    project: &Project,
    mission: MissionId,
    changes: Vec<minifactory_model::Change>,
    read: Version,
) -> Result<(), FlowError> {
    // A flow step is written on its mission's board, as the server speaking for the
    // coder whose step it follows; the token id says who really wrote.
    let write = GroupWrite {
        actor: Role::Coder,
        mission,
        changes: Group::new(changes),
        read: vec![read],
    };
    match project
        .write(
            Caller::new(FLOW_TOKEN, TokenKind::Runner),
            Work::Command(Command::Group(write)),
        )
        .await?
    {
        Done::Written(_)
        | Done::Replayed(_)
        | Done::Allocated(_)
        | Done::Saved(_)
        | Done::Logged { .. }
        | Done::Imported { .. } => Ok(()),
    }
}

/// Merges `mission`'s change if it is done, has one, and its checks are green; a conflict
/// opens a merge round instead.
pub async fn merge_for(
    project: &Project,
    backend: &Arc<dyn CodeBackend>,
    repository: &str,
    gate: &[String],
    mission: MissionId,
) -> Result<Merging, FlowError> {
    let id = EntityId::Mission(mission);
    let Some(Versioned {
        sequence,
        entity: Entity::Mission(snapshot),
    }) = project.entity(id).await?
    else {
        return Ok(Merging::NotWaiting);
    };
    let history = project.history(id).await?;
    let (MissionState::Done, Some(change)) = (snapshot.state, change_of(&history)) else {
        return Ok(Merging::NotWaiting);
    };
    if merged(&history) {
        return Ok(Merging::NotWaiting);
    }
    let read = Version { id, sequence };
    let runs = {
        let repository = repository.to_owned();
        let change = change.clone();
        let backend = Arc::clone(backend);
        blocking(move || backend.runs(&repository, &change)).await?
    };
    if reviewed_head(&history) != Some(&runs.head) {
        return Ok(Merging::HeadMoved);
    }
    if !green(&runs, gate) {
        return Ok(Merging::ChecksNotGreen);
    }
    let mergeability = {
        let repository = repository.to_owned();
        let change = change.clone();
        let backend = Arc::clone(backend);
        blocking(move || backend.mergeability(&repository, &change)).await?
    };
    match mergeability {
        Mergeability::Unknown => Ok(Merging::Unknown),
        Mergeability::Clean => {
            let repository = repository.to_owned();
            let backend = Arc::clone(backend);
            let head = runs.head;
            blocking(move || backend.merge(&repository, &change, &head)).await?;
            write_flow(
                project,
                mission,
                vec![minifactory_model::Change::Mission(MissionEvent::Merged {
                    mission,
                })],
                read,
            )
            .await?;
            Ok(Merging::Merged)
        }
        Mergeability::Conflicting => {
            open_merge_round(project, backend, repository, &snapshot, &change, read).await?;
            Ok(Merging::Conflicted)
        }
    }
}

async fn open_merge_round(
    project: &Project,
    backend: &Arc<dyn CodeBackend>,
    repository: &str,
    snapshot: &minifactory_model::MissionSnapshot,
    change: &ChangeId,
    read: Version,
) -> Result<(), FlowError> {
    let mission = snapshot.mission.id;
    let base = {
        let repository = repository.to_owned();
        let backend = Arc::clone(backend);
        blocking(move || backend.base(&repository)).await?
    };
    let board = board_of(project, snapshot).await?;
    let fix = allocate_fix(project).await?;
    let branch = mission_branch(mission);
    let group = board
        .decide(&Declaration::Conflict {
            base: base.clone(),
            // The host says that the change conflicts, not where.
            paths: Vec::new(),
            fix,
            title: format!("Merge {base} into {branch}"),
            body: format!(
                "The host reports that change {change} no longer merges into `{base}`. \
                 Merge `{base}` into `{branch}`, resolve the conflicts, run the checks and \
                 push; the checks then run again on the new head."
            ),
        })
        .map_err(|err| FlowError::Refused(Refusal::model(err.to_string())))?;
    write_flow(project, mission, group.changes().to_vec(), read).await
}

async fn done_missions(project: &Project) -> Result<Vec<MissionId>, Refusal> {
    Ok(project
        .entities(Kind::Mission)
        .await?
        .into_iter()
        .filter_map(|versioned| {
            if let Entity::Mission(snapshot) = versioned.entity
                && snapshot.state == MissionState::Done
            {
                Some(snapshot.mission.id)
            } else {
                // Any other kind or state has nothing to merge.
                None
            }
        })
        .collect())
}

/// Merges every done mission's change now, and again at each write the project announces
/// and at each `every` tick when given, since a run that turns green or a conflict the
/// host finally works out is no write of this project. A failure is said once on stderr:
/// a host that is down must not stop the project.
pub fn watch(
    project: Arc<Project>,
    backend: Arc<dyn CodeBackend>,
    repository: String,
    gate: Vec<String>,
    every: Option<std::time::Duration>,
) -> JoinHandle<()> {
    let mut announced = project.subscribe();
    tokio::spawn(async move {
        loop {
            match done_missions(&project).await {
                Ok(missions) => {
                    for mission in missions {
                        if let Err(err) =
                            merge_for(&project, &backend, &repository, &gate, mission).await
                        {
                            eprintln!("merge of {mission}: {err}");
                        }
                    }
                }
                Err(err) => eprintln!("merges: {err}"),
            }
            let next = async {
                match every {
                    Some(every) => tokio::time::sleep(every).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                received = announced.recv() => {
                    if let Err(tokio::sync::broadcast::error::RecvError::Closed) = received {
                        return;
                    }
                }
                () = next => {}
            }
        }
    })
}
