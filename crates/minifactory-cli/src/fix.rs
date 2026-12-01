//! `minifactory fix`: the fixer's steps on the items of a round (DEC-0003). The last
//! item done requests the review in the same group.

use anyhow::Result;
use minifactory_model::{Declaration, EntityKind, FixEvent, FixId, FixSnapshot, Role};
use serde_json::json;

use crate::actor::{Actor, require_role};
use crate::drive::at_boundary;
use crate::mission::{declare, moved};
use crate::output::Output;
use crate::shown;
use crate::write::{Fault, now, writer};

/// The role whose step is a command on `id`: the coder's for the item of a merge round,
/// which it works like a fix round (DEC-0042), the fixer's for any other.
fn owner_of(store: &minifactory_store::Store, id: FixId) -> Role {
    match store.read::<FixSnapshot>(id) {
        Ok(Some(fix)) if fix.snapshot.item.merge_round > 0 => Role::Coder,
        // An item that is missing or unreadable is refused below, by the role it would
        // have had: the usual one.
        Ok(_) | Err(_) => Role::Fixer,
    }
}

fn step(
    command: &str,
    input: &str,
    verb: &str,
    boundary: bool,
    event: impl Fn(FixId) -> FixEvent,
) -> Result<Output> {
    let id: FixId = shown::parse(input, EntityKind::Fix)?;
    let store = crate::init::open()?;
    let actor = Actor::from_env()?;
    require_role(actor, owner_of(&store, id), command)?;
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
    step("fix start", input, "started", false, |item| {
        FixEvent::Started { item }
    })
}

pub fn done(input: &str) -> Result<Output> {
    let at = now();
    step("fix done", input, "done", true, |item| FixEvent::Done {
        item,
        at,
    })
}
