//! `minifactory milestone`: the coder's steps (DEC-0003). Each goes through the board of
//! the milestone's mission, so the first start also starts the mission and the last
//! done also requests the review, in one group.

use std::path::PathBuf;

use anyhow::Result;
use minifactory_model::{
    ContentHash, Declaration, EntityKind, MilestoneEvent, MilestoneId, MilestoneSnapshot, Role,
};
use serde_json::json;

use crate::actor::{Actor, owned_by};
use crate::drive::at_boundary;
use crate::failure::Failure;
use crate::mission::{declare as declare_on, moved};
use crate::output::Output;
use crate::shown;
use crate::write::{Fault, now, writer};

/// Declares the event `make` builds on the board of the milestone's mission.
fn declare(
    actor: Actor,
    input: &str,
    step: &str,
    hash: Option<&ContentHash>,
    boundary: bool,
    make: impl Fn(MilestoneId) -> MilestoneEvent,
) -> Result<Output> {
    let id: MilestoneId = shown::parse(input, EntityKind::Milestone)?;
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let (read, group) = declare_on(
        &writer,
        &format!("cannot record {step} on {id}"),
        &format!("minifactory show {id}"),
        |store| {
            store
                .read::<MilestoneSnapshot>(id)?
                .map(|milestone| milestone.snapshot.milestone.mission)
                .ok_or_else(|| Fault::Stop(shown::missing(&id, EntityKind::Milestone)))
        },
        &Declaration::Milestone(make(id)),
        actor,
    )?;
    let state = read
        .board()
        .milestone(id)
        .map_or("missing", |milestone| milestone.state.name());
    let mission = read.board().mission();
    let hashed = hash.map_or_else(String::new, |hash| format!(" hash {hash}"));
    let mut output = moved(
        &read,
        &group,
        format!(
            "milestone {id} {step} {} {}{hashed}",
            mission.mission.id,
            mission.state.as_str()
        ),
        json!({
            "id": id.to_string(),
            "state": state,
            "hash": hash.map(ToString::to_string),
        }),
    );
    if boundary {
        at_boundary(
            &writer,
            mission.mission.drive,
            actor,
            &format!("{id} {step}"),
            &mut output,
        );
    }
    Ok(output)
}

/// The hash of the files given, computed here so an agent never types one. With
/// `committed`, only of files that `HEAD` holds as they are.
fn hash(input: &str, files: &[PathBuf], committed: bool) -> Result<ContentHash> {
    let store = crate::init::open()?;
    let hashed = if committed {
        store.committed_content_hash(files)
    } else {
        store.content_hash(files)
    };
    hashed.map_err(|err| {
        Failure::new(
            format!("cannot hash the files given for {input}"),
            &err,
            Some(if committed {
                "give files or directories of the working tree to --files, and git commit them first"
            } else {
                "give files or directories of the working tree to --files"
            }
            .to_owned()),
        )
        .into()
    })
}

pub fn start(input: &str) -> Result<Output> {
    let actor = owned_by(Role::Coder, "milestone start")?;
    declare(actor, input, "started", None, true, |milestone| {
        MilestoneEvent::Started { milestone }
    })
}

pub fn tests_written(input: &str, files: &[PathBuf]) -> Result<Output> {
    let actor = owned_by(Role::Coder, "milestone tests-written")?;
    let tests = hash(input, files, true)?;
    declare(
        actor,
        input,
        "tests written",
        Some(&tests),
        false,
        |milestone| MilestoneEvent::TestsWritten {
            milestone,
            tests: tests.clone(),
        },
    )
}

pub fn implementation_done(input: &str, files: &[PathBuf]) -> Result<Output> {
    let actor = owned_by(Role::Coder, "milestone implementation-done")?;
    let tree = hash(input, files, false)?;
    declare(
        actor,
        input,
        "implementation done",
        Some(&tree),
        false,
        |milestone| MilestoneEvent::ImplementationDone {
            milestone,
            tree: tree.clone(),
        },
    )
}

pub fn done(input: &str) -> Result<Output> {
    let actor = owned_by(Role::Coder, "milestone done")?;
    let at = now();
    declare(actor, input, "done", None, true, |milestone| {
        MilestoneEvent::Done { milestone, at }
    })
}
