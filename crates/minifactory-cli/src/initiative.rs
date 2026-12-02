//! `minifactory initiative`: create an initiative (DEC-0048), and the human gates that
//! move it. `show` and `list` are the generic reads, called from `main`.

use anyhow::Result;
use minifactory_model::{EntityKind, Initiative, InitiativeEvent, InitiativeId, Snapshot};
use minifactory_store::{Head, Record, Store};
use serde_json::json;

use crate::actor::{Actor, require_human};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;
use crate::write::{Fault, retried, writer};

/// The output of an initiative written by a command.
fn written(initiative: &Initiative) -> Output {
    Output::new(
        vec![format!(
            "initiative {} {} {}",
            initiative.id,
            initiative.status.as_str(),
            initiative.title
        )],
        json!({
            "id": initiative.id.to_string(),
            "state": initiative.status.as_str(),
            "title": initiative.title,
            "goal": initiative.goal,
        }),
    )
}

pub fn new(title: &str, goal: &str) -> Result<Output> {
    let what = "cannot create an initiative";
    // Checked before an identifier is allocated: the model refuses the same when the
    // initiative is written, which would burn the number.
    Initiative::check(title, goal).map_err(|err| {
        Failure::new(
            what,
            err,
            Some("minifactory initiative new --title <one line> --goal <a few lines>".to_owned()),
        )
    })?;
    // Open to every role (DEC-0010): a draft waits on the human, which is the gate.
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let initiative = retried(what, "minifactory list initiatives", || {
        let id = writer.allocate::<InitiativeId>(actor)?;
        let initiative = Initiative::new(id, title, goal).map_err(|err| {
            Failure::new(
                what,
                err,
                Some("minifactory initiative new --help".to_owned()),
            )
        })?;
        writer.append::<Initiative>(id, None, &Record::Created(initiative.clone()), actor)?;
        Ok(initiative)
    })?;
    let mut output = written(&initiative);
    output.push_line(format!(
        "next minifactory initiative activate {}",
        initiative.id
    ));
    Ok(output)
}

/// An initiative read for a command, or the failure that names why it cannot be.
fn read(store: &Store, id: InitiativeId) -> Result<(Head, Initiative), Fault> {
    match store.read::<Initiative>(id)? {
        Some(entry) => Ok((entry.head, entry.snapshot)),
        None => Err(shown::missing(&id, EntityKind::Initiative).into()),
    }
}

/// A human gate on one initiative: the event `make` builds from it is appended to its
/// ref, after the head is read under the store lock. The gate and the identifier are
/// checked before the store is opened.
fn gate(
    input: &str,
    command: &str,
    verb: &str,
    make: impl Fn(&Store, &Initiative) -> Result<InitiativeEvent, Fault>,
) -> Result<Output> {
    let actor = Actor::from_env()?;
    require_human(actor, command)?;
    let id: InitiativeId = shown::parse(input, EntityKind::Initiative)?;
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let what = format!("cannot {verb} {id}");
    let after = retried(&what, &format!("minifactory show {id}"), || {
        let (head, initiative) = read(writer.store(), id)?;
        let event = make(writer.store(), &initiative)?;
        let after = initiative.apply(&event)?;
        writer.append::<Initiative>(id, Some(head), &Record::Event(event), role_of(actor))?;
        Ok(after)
    })?;
    Ok(crate::sync::unsent(written(&after)))
}

pub fn activate(input: &str) -> Result<Output> {
    gate(input, "initiative activate", "activate", |_, initiative| {
        Ok(InitiativeEvent::Activated {
            initiative: initiative.id,
        })
    })
}

pub fn done(input: &str) -> Result<Output> {
    gate(input, "initiative done", "finish", |_, initiative| {
        Ok(InitiativeEvent::Done {
            initiative: initiative.id,
        })
    })
}

pub fn abandon(input: &str) -> Result<Output> {
    gate(input, "initiative abandon", "abandon", |_, initiative| {
        Ok(InitiativeEvent::Abandoned {
            initiative: initiative.id,
        })
    })
}
