//! `minifactory delivery`: create a delivery (DEC-0063) and move it. Every move after the
//! draft is the human's (DEC-0010), and the server judges it, so a refused move is the
//! server's own failure. `show` and `list` are the generic reads.

use std::fmt::Display;

use anyhow::Result;
use minifactory_model::{
    Authorizes, Decision, DecisionId, Delivery, DeliveryEvent, DeliveryId, DeliveryStatus, Drive,
    DriveId, EntityKind, Initiative, InitiativeId, Origin, Role,
};
use minifactory_store::{Record, RecordOf, Stored};
use serde_json::json;

use crate::actor::Actor;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;
use crate::write::{retried, writer};

/// The output of a delivery written by a command.
fn written(delivery: &Delivery) -> Output {
    Output::new(
        vec![format!(
            "delivery {} {} {}",
            delivery.id,
            delivery.status.as_str(),
            delivery.title
        )],
        json!({
            "id": delivery.id.to_string(),
            "state": delivery.status.as_str(),
            "title": delivery.title,
            "goal": delivery.goal,
            "origin": match delivery.origin {
                Origin::Human => "human",
                Origin::Triage => "triage",
                Origin::Pitch(_) => "pitch",
            },
        }),
    )
}

pub fn new(title: &str, goal: &str, initiative: Option<&str>) -> Result<Output> {
    let what = "cannot create a delivery";
    let fix = "minifactory delivery new --title <one line> --goal <a few lines>";
    // Checked before an identifier is allocated: the model refuses the same when the
    // delivery is written, which would burn the number.
    Delivery::check(title, goal).map_err(|err| Failure::new(what, err, Some(fix.to_owned())))?;
    let initiative = initiative
        .map(|input| shown::parse::<InitiativeId>(input, EntityKind::Initiative))
        .transpose()?;
    // Open to every role (DEC-0010): a draft waits on the human, which is the gate. What
    // the triage agent writes is a proposal, so it says so (DEC-0063).
    let actor = Actor::from_env()?;
    let origin = match actor {
        Actor::Agent(Role::Triage) => Origin::Triage,
        Actor::Human | Actor::Agent(_) => Origin::Human,
    };
    let actor = role_of(actor);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let delivery = retried(what, "minifactory list deliveries", || {
        if let Some(id) = initiative {
            shown::read::<Initiative>(writer.store(), id)?;
        }
        let id = writer.allocate::<DeliveryId>(actor)?;
        let delivery = Delivery::new(id, title, goal, origin, initiative)
            .map_err(|err| Failure::new(what, err, Some(fix.to_owned())))?;
        writer.append::<Delivery>(id, None, &Record::Created(delivery.clone()), actor)?;
        Ok(delivery)
    })?;
    let mut output = written(&delivery);
    output.push_line(format!("next minifactory delivery plan {}", delivery.id));
    Ok(output)
}

/// Writes the proposed decision that authorizes `draft → planned` of `record`: accepting
/// it is what moves the record (DEC-0068). Open to every role, since a proposal moves
/// nothing.
pub(crate) fn propose_plan(
    record: Authorizes,
    kind: EntityKind,
    title: &str,
    goal: &str,
) -> Result<Decision> {
    let id = record.entity();
    let what = format!("cannot plan {id}");
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let decision = retried(&what, &format!("minifactory show {id}"), || {
        match record {
            Authorizes::Delivery(delivery) => {
                check_draft(writer.store().read::<Delivery>(delivery)?, delivery, kind)?;
            }
            Authorizes::Initiative(initiative) => {
                check_draft(
                    writer.store().read::<Initiative>(initiative)?,
                    initiative,
                    kind,
                )?;
            }
            Authorizes::Bet { pitch, .. } => {
                return Err(Failure::new(
                    &what,
                    format!("{pitch} is bet on, not planned"),
                    Some(format!("minifactory pitch bet {pitch}")),
                )
                .into());
            }
        }
        let number = writer.allocate::<DecisionId>(actor)?;
        let heading: String = format!("Plan {id}: {title}")
            .chars()
            .take(minifactory_model::note::MAX_TITLE_CHARS)
            .collect();
        let decision = Decision::new(number, heading)
            .with_body(goal)
            .authorizing(record);
        writer.append::<Decision>(number, None, &Record::Created(decision.clone()), actor)?;
        Ok(decision)
    })?;
    Ok(decision)
}

/// The statuses that name whether a record is still a draft.
trait Drafted {
    fn is_draft(&self) -> bool;
    fn state(&self) -> &'static str;
}

impl Drafted for Delivery {
    fn is_draft(&self) -> bool {
        self.status == DeliveryStatus::Draft
    }
    fn state(&self) -> &'static str {
        self.status.as_str()
    }
}

impl Drafted for Initiative {
    fn is_draft(&self) -> bool {
        self.status == minifactory_model::InitiativeStatus::Draft
    }
    fn state(&self) -> &'static str {
        self.status.as_str()
    }
}

/// Refuses a plan for a record that is missing or no longer a draft: only a draft is
/// planned, and the acceptance would be refused later.
fn check_draft<S: Stored + Drafted>(
    entry: Option<crate::state::Entry<S>>,
    id: impl Display,
    kind: EntityKind,
) -> Result<(), crate::write::Fault> {
    let Some(entry) = entry else {
        return Err(shown::missing(&id, kind).into());
    };
    if entry.snapshot.is_draft() {
        return Ok(());
    }
    Err(Failure::new(
        format!("cannot plan {id}"),
        format!(
            "it is {}, and only a draft is planned",
            entry.snapshot.state()
        ),
        Some(format!("minifactory show {id}")),
    )
    .into())
}

pub fn plan(input: &str) -> Result<Output> {
    let id: DeliveryId = shown::parse(input, EntityKind::Delivery)?;
    let store = crate::init::open()?;
    let delivery = shown::read::<Delivery>(&store, id)?;
    let decision = propose_plan(
        Authorizes::Delivery(id),
        EntityKind::Delivery,
        &delivery.title,
        &delivery.goal,
    )?;
    Ok(planned(&id, &decision))
}

/// What a plan prints: the decision written, and the command that accepts it.
pub(crate) fn planned(record: &dyn Display, decision: &Decision) -> Output {
    let mut output = Output::new(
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
            "authorizes": record.to_string(),
        }),
    );
    output.push_line(format!("next minifactory decision accept {}", decision.id));
    output
}

/// One move of a record: `event` appended after the head read under the lock, then the
/// record as the server holds it. The server's judge refuses what the role may not do, so
/// no role check is repeated here.
pub(crate) fn move_of<S: Stored>(
    actor: Actor,
    id: S::Id,
    kind: EntityKind,
    verb: &str,
    event: &RecordOf<S>,
) -> Result<S>
where
    S::Id: Display + Copy,
{
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let what = format!("cannot {verb} {id}");
    let after = retried(&what, &format!("minifactory show {id}"), || {
        let Some(entry) = writer.store().read::<S>(id)? else {
            return Err(shown::missing(&id, kind).into());
        };
        writer.append::<S>(id, Some(entry.head), event, role_of(actor))?;
        match writer.store().read::<S>(id)? {
            Some(after) => Ok(after.snapshot),
            None => Err(shown::missing(&id, kind).into()),
        }
    })?;
    Ok(after)
}

fn moved(input: &str, verb: &str, make: impl Fn(DeliveryId) -> DeliveryEvent) -> Result<Output> {
    let actor = Actor::from_env()?;
    let id: DeliveryId = shown::parse(input, EntityKind::Delivery)?;
    let event = Record::Event(make(id));
    let after = move_of::<Delivery>(actor, id, EntityKind::Delivery, verb, &event)?;
    Ok(written(&after))
}

/// `delivery start`: activates a planned delivery and creates its drive in one write
/// (DEC-0048). A delivery that already has a drive keeps it.
pub fn start(input: &str) -> Result<Output> {
    let actor = Actor::from_env()?;
    let id: DeliveryId = shown::parse(input, EntityKind::Delivery)?;
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let what = format!("cannot start {id}");
    let (after, drive) = retried(&what, &format!("minifactory show {id}"), || {
        let Some(entry) = writer.store().read::<Delivery>(id)? else {
            return Err(shown::missing(&id, EntityKind::Delivery).into());
        };
        let existing = writer.store().delivery_drive(id)?;
        // No number is allocated for a move the server will refuse: an agent never starts a
        // delivery, and only a planned one can be started.
        let created = match existing {
            None if actor == Actor::Human && entry.snapshot.status == DeliveryStatus::Planned => {
                let number = writer.allocate::<DriveId>(role_of(actor))?;
                Some(Drive::for_delivery(number, id))
            }
            Some(_) | None => None,
        };
        writer.activate_delivery(id, entry.head, created.as_ref(), role_of(actor))?;
        let drive = existing.or(created.as_ref().map(|drive| drive.id));
        let after = shown::read::<Delivery>(writer.store(), id)?;
        Ok((after, drive))
    })?;
    let mut output = written(&after);
    if let Some(drive) = drive {
        output.push_line(format!("note {drive} is the drive of {id}"));
        output.insert("drive", json!(drive.to_string()));
    }
    Ok(output)
}

pub fn review(input: &str) -> Result<Output> {
    moved(input, "review", |delivery| DeliveryEvent::ReviewRequested {
        delivery,
    })
}

pub fn done(input: &str) -> Result<Output> {
    moved(input, "finish", |delivery| DeliveryEvent::Done { delivery })
}

pub fn abandon(input: &str) -> Result<Output> {
    moved(input, "abandon", |delivery| DeliveryEvent::Abandoned {
        delivery,
    })
}

pub fn list(state: Option<&str>, json: bool) -> Result<Output> {
    crate::read::list(EntityKind::Delivery, state, None, json)
}

pub fn show(input: &str) -> Result<Output> {
    let id: DeliveryId = shown::parse(input, EntityKind::Delivery)?;
    crate::read::show(&id.to_string())
}
