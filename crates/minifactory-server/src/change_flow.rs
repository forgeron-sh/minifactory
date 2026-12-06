//! The server's part of the flow that touches the code host (DEC-0064, DEC-0107): when
//! a coder is done, its mission is in review and has no change yet, so the server opens
//! one, labels it, and moves the mission to `checks`. Later slices read the checks
//! (MIS-0156) and merge (MIS-0158) from here.
//!
//! The server holds no clone of the code: the coder's session pushes the branch, and
//! the host is asked about it by name only.

use std::sync::Arc;

use minifactory_model::{
    CHANGE_LABEL, Change, ChangeReport, EntityId, FixItem, Group, Mission, MissionEvent, MissionId,
    MissionSnapshot, MissionState, Role, Rounds, change_text, mission_branch, round_causes,
};
use minifactory_protocol::{
    Command, Entity, Event, GroupWrite, Kind, Recorded, Refusal, TokenKind, Version, Versioned,
};
use thiserror::Error;
use tokio::task::JoinHandle;

use crate::code::{CodeBackend, CodeError, OpenChange};
use crate::project::Project;
use crate::writer::{Caller, Done, FLOW_TOKEN, Work};

#[derive(Debug, Error)]
pub enum FlowError {
    #[error("{0}")]
    Code(#[from] CodeError),
    #[error("{0}")]
    Refused(#[from] Refusal),
    #[error("the code host call did not finish: {0}")]
    Join(String),
}

/// Whether the mission's log already says a change was opened for it.
fn has_change(history: &[minifactory_protocol::Logged]) -> bool {
    history.iter().any(|logged| {
        matches!(
            &logged.record,
            Recorded::Event(Event::Mission(MissionEvent::ChangeOpened { .. }))
        )
    })
}

async fn blocking<T: Send + 'static>(
    call: impl FnOnce() -> Result<T, CodeError> + Send + 'static,
) -> Result<T, FlowError> {
    tokio::task::spawn_blocking(call)
        .await
        .map_err(|err| FlowError::Join(err.to_string()))?
        .map_err(FlowError::Code)
}

/// Opens the change of `mission` if it is in review and has none: the host first, then
/// the mission's step. A crash between the two is mended by the next call, since the
/// host returns the change already open for the branch. Returns whether it opened one.
pub async fn open_change_for(
    project: &Project,
    backend: &Arc<dyn CodeBackend>,
    repository: &str,
    mission: MissionId,
) -> Result<bool, FlowError> {
    let id = EntityId::Mission(mission);
    let Some(Versioned {
        sequence,
        entity: Entity::Mission(snapshot),
    }) = project.entity(id).await?
    else {
        return Ok(false);
    };
    if snapshot.state != MissionState::Review || has_change(&project.history(id).await?) {
        return Ok(false);
    }
    let text = text_of(project, &snapshot).await?;
    let branch = mission_branch(mission);
    let repository_owned = repository.to_owned();
    let backend_call = Arc::clone(backend);
    let change = blocking(move || {
        let change = backend_call.open_change(&OpenChange {
            repository: &repository_owned,
            branch: &branch,
            text: &text,
        })?;
        backend_call.label_change(&repository_owned, &change, CHANGE_LABEL)?;
        Ok(change)
    })
    .await?;
    // A flow step is written on its mission's board. The server speaks for the coder
    // whose step it follows: the model has no role of its own for it, and the token id
    // says who really wrote.
    let write = GroupWrite {
        actor: Role::Coder,
        mission,
        changes: Group::new(vec![Change::Mission(MissionEvent::ChangeOpened {
            mission,
            change,
        })]),
        read: vec![Version { id, sequence }],
    };
    match project
        .write(
            Caller::new(FLOW_TOKEN, TokenKind::Runner),
            Work::Command(Command::Group(write)),
        )
        .await?
    {
        Done::Written(_) | Done::Replayed(_) => Ok(true),
        Done::Allocated(_)
        | Done::Saved(_)
        | Done::Files(_)
        | Done::Logged { .. }
        | Done::Imported { .. }
        | Done::Claimed { .. }
        | Done::Leased { .. }
        | Done::Expired(_)
        | Done::Released(_) => Ok(false),
    }
}

/// The title and body of a mission's change. The coder's report is not stored on the
/// server yet, so the report part is empty until the session that pushes carries it.
pub(crate) async fn text_of(
    project: &Project,
    snapshot: &MissionSnapshot,
) -> Result<minifactory_model::ChangeText, FlowError> {
    let mut milestones = Vec::new();
    for id in &snapshot.mission.milestones {
        if let Some(Versioned {
            entity: Entity::Milestone(found),
            ..
        }) = project.entity(EntityId::Milestone(*id)).await?
        {
            milestones.push(found.milestone);
        }
    }
    let mission: &Mission = &snapshot.mission;
    // The rounds so far and why each was opened, so a later round's text loses none.
    let mut events = Vec::new();
    for logged in project.history(EntityId::Mission(mission.id)).await? {
        if let Recorded::Event(Event::Mission(event)) = logged.record {
            events.push(event);
        }
    }
    let mut items: Vec<FixItem> = Vec::new();
    for versioned in project.entities(Kind::Fix).await? {
        if let Entity::Fix(fix) = versioned.entity
            && fix.item.mission == mission.id
        {
            items.push(fix.item);
        }
    }
    let report = ChangeReport {
        round_causes: round_causes(&events, &items),
        ..ChangeReport::default()
    };
    Ok(change_text(
        mission,
        &milestones,
        &report,
        Rounds {
            fix: snapshot.round,
            merge: snapshot.merge_rounds,
        },
    ))
}

/// Opens the changes every mission in review is waiting for, now and at each write the
/// project announces from then on. A failure is kept for the next announcement and said
/// once on stderr: a host that is down must not stop the project.
pub fn watch(
    project: Arc<Project>,
    backend: Arc<dyn CodeBackend>,
    repository: String,
) -> JoinHandle<()> {
    let mut announced = project.subscribe();
    tokio::spawn(async move {
        loop {
            match review_missions(&project).await {
                Ok(missions) => {
                    for mission in missions {
                        if let Err(err) =
                            open_change_for(&project, &backend, &repository, mission).await
                        {
                            eprintln!("change of {mission}: {err}");
                        }
                    }
                }
                Err(err) => eprintln!("changes: {err}"),
            }
            // Lagging only means writes were missed: the next pass reads the state.
            if let Err(tokio::sync::broadcast::error::RecvError::Closed) = announced.recv().await {
                return;
            }
        }
    })
}

async fn review_missions(project: &Project) -> Result<Vec<MissionId>, Refusal> {
    Ok(project
        .entities(Kind::Mission)
        .await?
        .into_iter()
        .filter_map(|versioned| {
            if let Entity::Mission(snapshot) = versioned.entity
                && snapshot.state == MissionState::Review
            {
                Some(snapshot.mission.id)
            } else {
                // Any other kind or state is no mission waiting for a change.
                None
            }
        })
        .collect())
}
