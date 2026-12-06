//! `minifactory ticket`: the moves out of triage (DEC-0065). `accept` and `wontdo` are the
//! human's gate, which the triage agent passes where the policy of `gate.triage-ticket` says so
//! (DEC-0074): the server reads the policy and refuses the triage agent when it is `human`. A
//! ticket's other moves are the missions', never a command's: `planned`, `in progress` and
//! `done` follow the missions that close it. Listing, showing and writing are the commands
//! of `notes`, `show` and `note write`, which this command forwards to.

use anyhow::Result;
use minifactory_model::note::Priority;
use minifactory_model::{Advice, EntityId, Role, Ticket, TicketEvent, TicketId};
use minifactory_store::Record;

use crate::actor::{Actor, require_human};
use crate::cli::RecommendAdvice;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;
use crate::state::Store;
use crate::write::{now, retried, writer};

const FIX: &str = "minifactory ticket --help";

/// The ticket an identifier names, or why it names none.
fn ticket_of(what: &str, input: &str) -> Result<TicketId, Failure> {
    match shown::parse_any(input)? {
        EntityId::Ticket(id) => Ok(id),
        other => Err(Failure::new(
            what,
            format!("{other} is not a ticket"),
            Some(FIX.to_owned()),
        )),
    }
}

/// Who may ask for the move: the human, or the triage agent, whose pass the server judges.
fn passer(actor: Actor, command: &str) -> Result<Role, Failure> {
    match actor {
        Actor::Agent(Role::Triage) => Ok(Role::Triage),
        Actor::Human | Actor::Agent(_) => {
            require_human(actor, command)?;
            Ok(role_of(actor))
        }
    }
}

pub fn show(input: &str) -> Result<Output> {
    ticket_of("cannot show a ticket", input)?;
    crate::read::show(input)
}

pub fn accept(input: &str) -> Result<Output> {
    let store = crate::init::open()?;
    accept_in(&store, Actor::from_env()?, input)
}

/// `ticket accept` on `store`, as the view's `v` carries it out.
pub fn accept_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    let by = passer(actor, "ticket accept")?;
    moved(
        store,
        input,
        "accept",
        &move |at| TicketEvent::Accepted { by, at },
        by,
    )
}

pub fn wontdo(input: &str, reason: &str) -> Result<Output> {
    let store = crate::init::open()?;
    wontdo_in(&store, Actor::from_env()?, input, reason)
}

/// `ticket wontdo` on `store`, as the view's `x` carries it out.
pub fn wontdo_in(store: &Store, actor: Actor, input: &str, reason: &str) -> Result<Output> {
    let by = passer(actor, "ticket wontdo")?;
    let reason = reason.to_owned();
    moved(
        store,
        input,
        "wontdo",
        &move |at| TicketEvent::WontDo {
            by,
            at,
            reason: reason.clone(),
        },
        by,
    )
}

/// `ticket recommend`: the triage agent's advice, written on the ticket. The model refuses any
/// other role and any ticket outside triage, so the gate's judgment stays the server's.
pub fn recommend(input: &str, advice: &RecommendAdvice) -> Result<Output> {
    let store = crate::init::open()?;
    recommend_in(&store, Actor::from_env()?, input, advice)
}

pub fn recommend_in(
    store: &Store,
    actor: Actor,
    input: &str,
    advice: &RecommendAdvice,
) -> Result<Output> {
    let what = format!("cannot recommend on {input}");
    let advice = match advice {
        RecommendAdvice::Accept { priority } => Advice::Accept {
            priority: priority.parse::<Priority>().map_err(
                |error: minifactory_model::note::NoteError| {
                    Failure::new(&what, error.to_string(), Some(FIX.to_owned()))
                },
            )?,
        },
        RecommendAdvice::Wontdo { reason } => Advice::WontDo {
            reason: reason.clone(),
        },
        RecommendAdvice::Duplicate { of } => Advice::Duplicate {
            of: ticket_of(&what, of)?,
        },
    };
    let by = role_of(actor);
    moved(
        store,
        input,
        "recommend",
        &move |at| TicketEvent::Recommended {
            by,
            at,
            advice: advice.clone(),
        },
        by,
    )
}

fn moved(
    store: &Store,
    input: &str,
    name: &str,
    event: &dyn Fn(minifactory_model::Timestamp) -> TicketEvent,
    role: Role,
) -> Result<Output> {
    let what = format!("cannot {name} {input}");
    let id = ticket_of(&what, input)?;
    let writer = writer(store)?;
    let fix = format!("minifactory show {id}");
    let after = retried(&what, &fix, || {
        let Some(entry) = writer.store().read::<Ticket>(id)? else {
            return Err(shown::missing(&id, minifactory_model::EntityKind::Ticket).into());
        };
        let event = event(now());
        // The model's own refusal first, so a ticket past its gate says where it is.
        minifactory_model::Snapshot::apply(&entry.snapshot, &event).map_err(|refusal| {
            let failure = Failure::new(&what, &refusal, Some(fix.clone()));
            if matches!(refusal, minifactory_model::Refusal::NoteRole { .. }) {
                failure.refused()
            } else {
                failure
            }
        })?;
        writer.append::<Ticket>(id, Some(entry.head), &Record::Event(event), role)?;
        // Read again: the missions that close it may have moved it in the same write.
        let after = writer.store().read::<Ticket>(id)?;
        Ok(after.map_or(entry.snapshot, |after| after.snapshot))
    })?;
    let status = after.status.as_str();
    Ok(Output::new(
        vec![format!("ticket {id} {status}")],
        serde_json::json!({ "id": id.to_string(), "status": status }),
    ))
}
