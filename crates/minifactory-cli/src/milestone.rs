//! `minifactory milestone`: the coder's steps (DEC-0003). Each goes through the board of
//! the milestone's mission, so the first start also starts the mission and the last
//! done also requests the review, in one group.

use std::path::PathBuf;

use anyhow::Result;
use minifactory_model::{
    ContentHash, Declaration, EntityKind, MilestoneEvent, MilestoneId, MilestoneSnapshot,
};
use serde_json::json;

use crate::failure::Failure;
use crate::mission::{board, moved};
use crate::output::Output;
use crate::shown;
use crate::write::{Fault, now, retried, writer};

/// Declares the event `make` builds on the board of the milestone's mission.
fn declare(
    input: &str,
    step: &str,
    hash: Option<&ContentHash>,
    make: impl Fn(MilestoneId) -> MilestoneEvent,
) -> Result<Output> {
    let id: MilestoneId = shown::parse(input, EntityKind::Milestone)?;
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let what = format!("cannot record {step} on {id}");
    let (read, group) = retried(&what, &format!("minifactory show {id}"), || {
        let milestone = writer
            .store()
            .read::<MilestoneSnapshot>(id)?
            .ok_or_else(|| Fault::Stop(shown::missing(&id, EntityKind::Milestone)))?;
        let read = board(writer.store(), milestone.snapshot.milestone.mission, &what)?;
        let group = read.board().decide(&Declaration::Milestone(make(id)))?;
        Ok((writer.write_group(&read, &group)?, group))
    })?;
    let state = read
        .board()
        .milestone(id)
        .map_or("missing", |milestone| milestone.state.name());
    let mission = read.board().mission();
    let hashed = hash.map_or_else(String::new, |hash| format!(" with hash {hash}"));
    Ok(moved(
        &read,
        &group,
        format!(
            "{id} {step}{hashed}; {} {}",
            mission.mission.id,
            mission.state.as_str()
        ),
        json!({
            "id": id.to_string(),
            "state": state,
            "hash": hash.map(ToString::to_string),
        }),
    ))
}

/// The hash of the files given, computed here so an agent never types one.
fn hash(input: &str, files: &[PathBuf]) -> Result<ContentHash> {
    let store = crate::init::open()?;
    store.content_hash(files).map_err(|err| {
        Failure::new(
            format!("cannot hash the files given for {input}"),
            &err,
            Some("give files or directories of the working tree to --files".to_owned()),
        )
        .into()
    })
}

pub fn start(input: &str) -> Result<Output> {
    declare(input, "started", None, |milestone| {
        MilestoneEvent::Started { milestone }
    })
}

pub fn tests_written(input: &str, files: &[PathBuf]) -> Result<Output> {
    let tests = hash(input, files)?;
    declare(input, "tests written", Some(&tests), |milestone| {
        MilestoneEvent::TestsWritten {
            milestone,
            tests: tests.clone(),
        }
    })
}

pub fn implementation_done(input: &str, files: &[PathBuf]) -> Result<Output> {
    let tree = hash(input, files)?;
    declare(input, "implementation done", Some(&tree), |milestone| {
        MilestoneEvent::ImplementationDone {
            milestone,
            tree: tree.clone(),
        }
    })
}

pub fn done(input: &str) -> Result<Output> {
    let at = now();
    declare(input, "done", None, |milestone| MilestoneEvent::Done {
        milestone,
        at,
    })
}
