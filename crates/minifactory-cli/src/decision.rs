//! `minifactory decision`: propose a decision, and the human gates that settle it.

use anyhow::Result;
use minifactory_model::{Decision, DecisionEvent, DecisionId, EntityKind, Snapshot};
use minifactory_store::{Record, Store};
use serde_json::json;

use crate::actor::{Actor, require_human};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;
use crate::write::{Fault, retried, writer};

/// The output of a decision written by a command.
fn written(decision: &Decision, verb: &str) -> Output {
    Output::new(
        vec![format!(
            "decision {} {} {}",
            decision.id,
            decision.status.as_str(),
            decision.title
        )],
        json!({
            "id": decision.id.to_string(),
            "state": decision.status.as_str(),
            "title": decision.title,
        }),
    )
}

pub fn propose(title: &str, body: &str) -> Result<Output> {
    let what = "cannot propose a decision";
    if title.trim().is_empty() {
        return Err(Failure::new(
            what,
            "its title is empty",
            Some("minifactory decision propose --title <title> --body <reasoning>".to_owned()),
        )
        .into());
    }
    // Checked before an identifier is allocated, as an empty title is: the model refuses it
    // when the decision is written, which would burn the number.
    if title.chars().any(char::is_control) {
        return Err(Failure::new(
            what,
            "its title holds a control character, such as a line break",
            Some("minifactory decision propose --title <one line> --body <reasoning>".to_owned()),
        )
        .into());
    }
    // Open to every role (DEC-0010): the agent's role under a marker, the human without.
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let decision = retried(what, "minifactory list decisions", || {
        let id = writer.allocate::<DecisionId>(actor)?;
        let decision = Decision::new(id, title).with_body(body);
        writer.append::<Decision>(id, None, &Record::Created(decision.clone()), actor)?;
        Ok(decision)
    })?;
    let mut output = written(&decision, "proposed");
    output.push_line(format!("next minifactory decision accept {}", decision.id));
    Ok(output)
}

/// A decision read for a command, or the failure that names why it cannot be.
fn read(store: &Store, id: DecisionId) -> Result<(minifactory_store::Head, Decision), Fault> {
    match store.read::<Decision>(id)? {
        Some(entry) => Ok((entry.head, entry.snapshot)),
        None => Err(shown::missing(&id, EntityKind::Decision).into()),
    }
}

/// A human gate on one decision: the event `make` builds from it is appended to its ref.
/// `store` is opened where the process is when it is `None`, after the gate and the id
/// are checked.
fn gate(
    store: Option<&Store>,
    actor: Actor,
    input: &str,
    command: &str,
    verb: &str,
    make: impl Fn(&Store, &Decision) -> Result<DecisionEvent, Fault>,
) -> Result<(Decision, DecisionEvent)> {
    require_human(actor, command)?;
    let id: DecisionId = shown::parse(input, EntityKind::Decision)?;
    let opened;
    let store = match store {
        Some(store) => store,
        None => {
            opened = crate::init::open()?;
            &opened
        }
    };
    let writer = writer(store)?;
    let what = format!("cannot {verb} {id}");
    let written = retried(&what, &format!("minifactory show {id}"), || {
        let (head, decision) = read(writer.store(), id)?;
        let event = make(writer.store(), &decision)?;
        let after = decision.apply(&event)?;
        writer.append::<Decision>(
            id,
            Some(head),
            &Record::Event(event.clone()),
            role_of(actor),
        )?;
        Ok((after, event))
    })?;
    Ok(written)
}

pub fn accept(input: &str) -> Result<Output> {
    accepted(None, Actor::from_env()?, input).map(crate::sync::unsent)
}

/// [`accept`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn accept_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    accepted(Some(store), actor, input)
}

fn accepted(store: Option<&Store>, actor: Actor, input: &str) -> Result<Output> {
    let (decision, _) = gate(
        store,
        actor,
        input,
        "decision accept",
        "accept",
        |_, decision| {
            Ok(DecisionEvent::Accepted {
                decision: decision.id,
            })
        },
    )?;
    let mut output = written(&decision, "accepted");
    // After the decision is recorded: a file that cannot be written is a warning, since
    // the acceptance stands and `minifactory agents` writes the file again.
    let opened;
    let store = match store {
        Some(store) => Some(store),
        None => match crate::init::open() {
            Ok(store) => {
                opened = store;
                Some(&opened)
            }
            Err(err) => {
                output.warn(format!(
                    "{}: run minifactory agents",
                    Failure::from_error(&err)
                ));
                None
            }
        },
    };
    if let Some(store) = store {
        match crate::agents::write_main(store) {
            Ok(Some(line)) => output.push_line(line),
            // The base already holds the file as written: nothing to commit.
            Ok(None) => {}
            Err(failure) => output.warn(format!("{failure}; fix: minifactory agents")),
        }
    }
    Ok(output)
}

pub fn reject(input: &str) -> Result<Output> {
    rejected(None, Actor::from_env()?, input).map(crate::sync::unsent)
}

/// [`reject`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn reject_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    rejected(Some(store), actor, input)
}

fn rejected(store: Option<&Store>, actor: Actor, input: &str) -> Result<Output> {
    let (decision, _) = gate(
        store,
        actor,
        input,
        "decision reject",
        "reject",
        |_, decision| {
            Ok(DecisionEvent::Rejected {
                decision: decision.id,
            })
        },
    )?;
    Ok(written(&decision, "rejected"))
}

pub fn supersede(input: &str, by: &str) -> Result<Output> {
    let (decision, event) = gate(
        None,
        Actor::from_env()?,
        input,
        "decision supersede",
        "supersede",
        |store, decision| {
            let by: DecisionId = shown::parse(by, EntityKind::Decision)?;
            let (_, replacing) = read(store, by)?;
            Ok(decision.superseded_by(&replacing)?)
        },
    )?;
    let by = match event {
        DecisionEvent::Superseded { by, .. } => by.to_string(),
        DecisionEvent::Accepted { .. } | DecisionEvent::Rejected { .. } => String::new(),
    };
    let mut output = written(&decision, &format!("superseded by {by}"));
    output.insert("by", json!(by));
    Ok(crate::sync::unsent(output))
}
