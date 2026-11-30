//! `minifactory fix`: the fixer's steps on the items of a round (DEC-0003). The last
//! item done requests the review in the same group.

use anyhow::Result;
use minifactory_model::{Declaration, EntityKind, FixEvent, FixId, FixSnapshot, Role};
use serde_json::json;

use crate::actor::{Actor, owned_by};
use crate::drive::at_boundary;
use crate::mission::{declare, moved};
use crate::output::Output;
use crate::shown;
use crate::write::{Fault, now, writer};

fn step(
    actor: Actor,
    input: &str,
    verb: &str,
    boundary: bool,
    event: impl Fn(FixId) -> FixEvent,
) -> Result<Output> {
    let id: FixId = shown::parse(input, EntityKind::Fix)?;
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let (read, group) = declare(
        &writer,
        &format!("cannot record {id} {verb}"),
        &format!("minifactory show {id}"),
        |store| {
            store
                .read::<FixSnapshot>(id)?
                .map(|fix| fix.snapshot.item.mission)
                .ok_or_else(|| Fault::Stop(shown::missing(&id, EntityKind::Fix)))
        },
        &Declaration::Fix(event(id)),
        actor,
    )?;
    let state = read
        .board()
        .fix(id)
        .map_or("missing", |fix| fix.state.name());
    let mission = read.board().mission();
    let mut output = moved(
        &read,
        &group,
        format!("fix {id} {verb} {} {}", mission.mission.id, mission.state),
        json!({ "id": id.to_string(), "state": state }),
    );
    if boundary {
        at_boundary(
            &writer,
            mission.mission.drive,
            actor,
            &format!("{id} {verb}"),
            &mut output,
        );
    }
    Ok(output)
}

pub fn start(input: &str) -> Result<Output> {
    let actor = owned_by(Role::Fixer, "fix start")?;
    step(actor, input, "started", false, |item| FixEvent::Started {
        item,
    })
}

pub fn done(input: &str) -> Result<Output> {
    let actor = owned_by(Role::Fixer, "fix done")?;
    let at = now();
    step(actor, input, "done", true, |item| FixEvent::Done {
        item,
        at,
    })
}
