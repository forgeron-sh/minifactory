//! `minifactory mission`: create a mission from a plan, and the human gates on it.

use std::path::Path;

use crate::state::{BoardRead, Store, Writer};
use anyhow::Result;
use minifactory_model::{
    BoardError, Decision, Declaration, Delivery, DeliveryId, DeliveryStatus, Drive, DriveId,
    EntityId, EntityKind, Group, MilestoneId, MilestoneSnapshot, MissionId, MissionSnapshot,
    MissionState, Resolution, SessionState, Ticket, TicketId, TicketStatus, Unsettled,
};
use minifactory_store::{Record, StoreError};
use serde_json::json;

use crate::actor::{Actor, require_human};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::plan::{self, Plan};
use crate::shown;
use crate::write::{Fault, retried, writer};

/// A milestone whose mission does not exist: what a `mission new` that stopped half way
/// leaves, since the milestones are created before the mission that lists them.
#[derive(Debug, Clone)]
pub struct Orphan {
    pub milestone: MilestoneSnapshot,
}

impl Orphan {
    pub fn mission(&self) -> MissionId {
        self.milestone.milestone.mission
    }
}

/// Every milestone whose mission does not exist, in identifier order. A milestone that
/// cannot be read is left to the listing, which reports it.
pub fn orphans(store: &Store) -> Result<Vec<Orphan>, StoreError> {
    let mut orphans = Vec::new();
    for id in store.list::<MilestoneId>()?.ids {
        let entry = match store.read::<MilestoneSnapshot>(id) {
            Ok(Some(entry)) => entry,
            Ok(None) => continue,
            Err(err) if err.is_about_content() => continue,
            Err(err) => return Err(err),
        };
        if store.head(entry.snapshot.milestone.mission)?.is_none() {
            orphans.push(Orphan {
                milestone: entry.snapshot,
            });
        }
    }
    Ok(orphans)
}

/// The mission identifier of an earlier creation of this same plan that stopped half
/// way, with the milestone already created for each entry: every orphan of that mission
/// is one entry of the plan, each entry at most once.
fn resumable(plan: &Plan, orphans: &[Orphan]) -> Option<(MissionId, Vec<Option<MilestoneId>>)> {
    let mut missions: Vec<MissionId> = orphans.iter().map(Orphan::mission).collect();
    missions.sort();
    missions.dedup();
    missions.into_iter().find_map(|mission| {
        let mut reused: Vec<Option<MilestoneId>> = vec![None; plan.milestones.len()];
        for orphan in orphans.iter().filter(|orphan| orphan.mission() == mission) {
            let definition = &orphan.milestone.milestone;
            let index = plan
                .milestones
                .iter()
                .position(|planned| planned.is(definition))?;
            let slot = reused.get_mut(index)?;
            if slot.is_some() {
                return None;
            }
            *slot = Some(definition.id);
        }
        Some((mission, reused))
    })
}

/// What a creation wrote.
pub(crate) struct Created {
    mission: MissionSnapshot,
    reused: Vec<MilestoneId>,
}

impl Created {
    pub(crate) const fn id(&self) -> MissionId {
        self.mission.mission.id
    }
}

/// Refuses an delivery a mission cannot join: one that does not exist, or that is
/// closed. A draft or an active one is accepted.
fn check_delivery(store: &Store, id: DeliveryId) -> Result<(), Fault> {
    let Some(entry) = store.read::<Delivery>(id)? else {
        return Err(Fault::Stop(Failure::new(
            "cannot create the mission",
            format!("it names {id}, which does not exist"),
            Some("minifactory list deliveries".to_owned()),
        )));
    };
    match entry.snapshot.status {
        DeliveryStatus::Draft
        | DeliveryStatus::Planned
        | DeliveryStatus::Active
        | DeliveryStatus::Review => Ok(()),
        status @ (DeliveryStatus::Done | DeliveryStatus::Abandoned) => {
            Err(Fault::Stop(Failure::new(
                "cannot create the mission",
                format!("it names {id}, which is {status}"),
                Some(
                    "name a draft or an active delivery, or none: minifactory list deliveries"
                        .to_owned(),
                ),
            )))
        }
    }
}

/// Creates the plan's milestones, then the mission that lists them, so a mission never
/// lists a milestone that does not exist. A creation that stopped half way is finished
/// rather than started again.
pub(crate) fn create(
    writer: &Writer<'_>,
    plan: &Plan,
    actor: minifactory_model::Role,
) -> Result<Created, Fault> {
    // Under the lock and before any identifier is allocated, so a refusal burns no number
    // and `delivery done` on this clone cannot slip between the check and the write.
    if let Some(delivery) = plan.delivery {
        check_delivery(writer.store(), delivery)?;
    }
    let orphans = orphans(writer.store())?;
    let (mission, slots) = match resumable(plan, &orphans) {
        Some(found) => found,
        None => (
            writer.allocate::<MissionId>(actor)?,
            vec![None; plan.milestones.len()],
        ),
    };
    let mut ids = Vec::new();
    let mut reused = Vec::new();
    for (planned, slot) in plan.milestones.iter().zip(slots) {
        match slot {
            Some(id) => {
                reused.push(id);
                ids.push(id);
            }
            None => {
                let id = writer.allocate::<MilestoneId>(actor)?;
                writer.append::<MilestoneSnapshot>(
                    id,
                    None,
                    &Record::Created(planned.milestone(id, mission)),
                    actor,
                )?;
                ids.push(id);
            }
        }
    }
    // The mission's own drive (DEC-0004) is created with it, in one transaction.
    let drive = writer.allocate::<DriveId>(actor)?;
    let mut definition = plan.mission(mission, ids);
    definition.drive = Some(drive);
    writer.create_mission_with_drive(&definition, &Drive::for_mission(drive, mission), actor)?;
    Ok(Created {
        mission: MissionSnapshot::new(definition),
        reused,
    })
}

fn joined(ids: &[MilestoneId]) -> String {
    ids.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The tickets a mission may close: each must exist, and none may be closed already by a
/// mission that is done or be set aside; the server judges the status, this says it first.
fn check_closes(store: &Store, what: &str, closes: &[TicketId]) -> Result<(), Failure> {
    for id in closes {
        let Some(entry) = store
            .read::<Ticket>(*id)
            .map_err(|err| shown::unreadable(id, &err))?
        else {
            return Err(Failure::new(
                what,
                format!("it closes {id}, which does not exist"),
                Some("minifactory ticket list".to_owned()),
            ));
        };
        match entry.snapshot.status {
            TicketStatus::Done | TicketStatus::WontDo => {
                return Err(Failure::new(
                    what,
                    format!(
                        "it closes {id}, which is {}",
                        entry.snapshot.status.as_str().replace('_', " ")
                    ),
                    Some("minifactory ticket list".to_owned()),
                ));
            }
            TicketStatus::Triage
            | TicketStatus::Backlog
            | TicketStatus::Shaping
            | TicketStatus::Planned
            | TicketStatus::InProgress => {}
        }
    }
    Ok(())
}

pub fn new(path: &Path, closes: &[String]) -> Result<Output> {
    // Open to every role (DEC-0010): the agent's role under a marker, the human without.
    let actor = role_of(Actor::from_env()?);
    let mut plan = plan::read(path)?;
    let store = crate::init::open()?;
    let what = format!("cannot create a mission from {}", path.display());
    for input in closes {
        let id = match shown::parse_any(input) {
            Ok(EntityId::Ticket(id)) => id,
            Ok(other) => {
                return Err(Failure::new(
                    &what,
                    format!("it closes {other}, which is not a ticket"),
                    Some("minifactory ticket list".to_owned()),
                )
                .usage_error()
                .into());
            }
            Err(failure) => return Err(failure.into()),
        };
        if !plan.closes.contains(&id) {
            plan.closes.push(id);
        }
    }
    write_plan(&store, actor, &plan, &what)
}

/// What the view's `l` on a backlog ticket does (DEC-0082): the mission that closes
/// `input`, as a draft the human validates. The plan is the ticket's own: its title and body,
/// one milestone that resolves it, a medium difficulty and the default model, none of which
/// a ticket knows better than the human who edits the draft's plan before `ready`.
pub fn new_closing_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    let role = role_of(actor);
    let what = format!("cannot create a mission that closes {input}");
    let id = match shown::parse_any(input)? {
        EntityId::Ticket(id) => id,
        other => {
            return Err(Failure::new(
                &what,
                format!("{other} is not a ticket"),
                Some("minifactory ticket list".to_owned()),
            )
            .usage_error()
            .into());
        }
    };
    let Some(entry) = store
        .read::<minifactory_model::Ticket>(id)
        .map_err(|err| shown::unreadable(&id, &err))?
    else {
        return Err(shown::missing(&id, minifactory_model::EntityKind::Ticket).into());
    };
    let ticket = entry.snapshot;
    let (Ok(difficulty), Ok(model)) = (
        "medium".parse::<minifactory_model::Difficulty>(),
        "sonnet".parse::<minifactory_model::ModelName>(),
    ) else {
        return Err(Failure::new(&what, "the default difficulty or model is refused", None).into());
    };
    let plan = Plan {
        title: ticket.base.title.clone(),
        body: ticket.base.body.clone(),
        decided: Vec::new(),
        touches: Vec::new(),
        context: Vec::new(),
        delivery: None,
        closes: vec![id],
        human_gate: false,
        difficulty,
        model,
        milestones: vec![crate::plan::Planned {
            position: std::num::NonZeroU32::MIN,
            title: format!("Resolve {id}"),
            body: ticket.base.body,
        }],
        rule: None,
        links: Vec::new(),
    };
    write_plan(store, role, &plan, &what)
}

/// Writes a plan the model found sound, after the checks that need the store.
fn write_plan(
    store: &Store,
    actor: minifactory_model::Role,
    plan: &Plan,
    what: &str,
) -> Result<Output> {
    let what = what.to_owned();
    check_closes(store, &what, &plan.closes)?;
    for id in &plan.decided {
        if store
            .head(*id)
            .map_err(|err| shown::unreadable(id, &err))?
            .is_none()
        {
            return Err(Failure::new(
                &what,
                format!("it decides {id}, which does not exist"),
                Some("minifactory decision propose".to_owned()),
            )
            .into());
        }
    }
    let writer = writer(store)?;
    let created = retried(&what, "minifactory list milestones", || {
        create(&writer, plan, actor)
    })?;
    let mission = &created.mission.mission;
    let drive = mission
        .drive
        .map_or_else(|| "none".to_owned(), |drive| drive.to_string());
    let line = format!("mission {} draft {drive} {}", mission.id, mission.title);
    let reused = (!created.reused.is_empty()).then(|| {
        format!(
            "{} reused from a creation that stopped half way",
            joined(&created.reused)
        )
    });
    let mut output = Output::new(
        vec![
            line,
            format!("next minifactory mission ready {}", mission.id),
        ],
        json!({
            "id": mission.id.to_string(),
            "state": created.mission.state.as_str(),
            "title": mission.title,
            "milestones": mission.milestones.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "reused": created.reused.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "drive": mission.drive.map(|drive| drive.to_string()),
            "delivery": mission.delivery.map(|delivery| delivery.to_string()),
            "closes": mission.closes.iter().map(ToString::to_string).collect::<Vec<_>>(),
        }),
    );
    output.warn_text(reused);
    Ok(output)
}

/// A mission's board read for a write, or the failure that names why it cannot be: a
/// plan with issues names every one of them.
pub fn board(store: &Store, id: MissionId, what: &str) -> Result<BoardRead, Fault> {
    store.read_board(id).map_err(|err| match err {
        StoreError::Missing { reference } if reference == id.to_string() => {
            Fault::Stop(shown::missing(&id, EntityKind::Mission))
        }
        StoreError::Board(BoardError::Plan(issues)) => Fault::Stop(Failure::new(
            what,
            format!(
                "its plan has {} issue{}: {}",
                issues.len(),
                if issues.len() == 1 { "" } else { "s" },
                issues
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
            Some(format!(
                "minifactory show {id}; a plan is fixed once created, so write a new mission"
            )),
        )),
        other => Fault::Store(other),
    })
}

/// The output of a group written on a mission's board: the mission after it, and the
/// entities it changed, in the order of its changes.
pub fn moved(read: &BoardRead, group: &Group, line: String, extra: serde_json::Value) -> Output {
    let mission = read.board().mission();
    let mut output = Output::new(
        vec![line],
        json!({
            "mission": mission.mission.id.to_string(),
            "mission_state": mission.state.as_str(),
            "round": mission.round,
            "changed": group.entities().iter().map(ToString::to_string).collect::<Vec<_>>(),
        }),
    );
    if let serde_json::Value::Object(map) = extra {
        for (key, value) in map {
            output.insert(&key, value);
        }
    }
    output
}

/// Declares `declaration` on the board of the mission `mission_of` finds, and writes
/// the group the model decides, reading and deciding again after a conflict.
pub fn declare(
    writer: &Writer<'_>,
    what: &str,
    fix: &str,
    mission_of: impl Fn(&Store) -> Result<MissionId, Fault>,
    declaration: &Declaration,
    actor: Actor,
) -> Result<(BoardRead, Group), Failure> {
    retried(what, fix, || {
        let read = board(writer.store(), mission_of(writer.store())?, what)?;
        let group = read.board().decide(declaration)?;
        Ok((writer.write_group(&read, &group, role_of(actor))?, group))
    })
}

/// The mission a human gate names: refused to an agent role, then parsed.
fn gated(actor: Actor, command: &str, input: &str) -> Result<MissionId, Failure> {
    require_human(actor, command)?;
    shown::parse(input, EntityKind::Mission)
}

pub fn resolve(input: &str, resolution: Resolution) -> Result<Output> {
    let id = gated(Actor::from_env()?, "mission resolve", input)?;
    resolve_of(&crate::init::open()?, id, resolution)
}

/// [`resolve`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn resolve_in(
    store: &Store,
    actor: Actor,
    input: &str,
    resolution: Resolution,
) -> Result<Output> {
    resolve_of(store, gated(actor, "mission resolve", input)?, resolution)
}

fn resolve_of(store: &Store, id: MissionId, resolution: Resolution) -> Result<Output> {
    let writer = writer(store)?;
    let (read, group) = declare(
        &writer,
        &format!("cannot resolve {id} as {resolution}"),
        &format!("minifactory show {id}"),
        |_| Ok(id),
        &Declaration::Resolve { resolution },
        Actor::Human,
    )?;
    let mission = read.board().mission();
    Ok(moved(
        &read,
        &group,
        format!("mission {id} {} {}", mission.state, mission.mission.title),
        json!({ "id": id.to_string(), "state": mission.state.as_str() }),
    ))
}

pub fn abandon(input: &str) -> Result<Output> {
    let id = gated(Actor::from_env()?, "mission abandon", input)?;
    abandon_of(&crate::init::open()?, id)
}

/// [`abandon`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn abandon_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    abandon_of(store, gated(actor, "mission abandon", input)?)
}

/// The mission's session that is live: no end recorded and a heartbeat younger than three
/// of its intervals. Abandoning under it would leave an agent working on a closed mission.
fn live_session(store: &Store, id: MissionId, what: &str) -> Result<(), Failure> {
    let now = crate::write::now();
    let sessions =
        crate::run::sessions(store).map_err(|err| Failure::store(what.to_owned(), &err))?;
    let live = sessions.iter().find(|session| {
        session.mission == Some(id)
            && match session.state(now) {
                SessionState::Running => true,
                SessionState::Stale | SessionState::Ended | SessionState::Lost => false,
            }
    });
    match live {
        Some(session) => Err(Failure::new(
            what,
            format!(
                "the {} session {} of it is live: its heartbeat is recent and it has not ended",
                session.role, session.id
            ),
            Some(format!("minifactory logs {id}")),
        )),
        None => Ok(()),
    }
}

fn abandon_of(store: &Store, id: MissionId) -> Result<Output> {
    let what = format!("cannot abandon {id}");
    live_session(store, id, &what)?;
    let writer = writer(store)?;
    let (read, group) = declare(
        &writer,
        &what,
        &format!("minifactory show {id}"),
        |_| Ok(id),
        &Declaration::Abandon,
        Actor::Human,
    )?;
    let mission = read.board().mission();
    Ok(moved(
        &read,
        &group,
        format!("mission {id} abandoned {}", mission.mission.title),
        json!({ "id": id.to_string(), "state": mission.state.as_str() }),
    ))
}

/// A line of text a hold records: not blank, and one line.
fn one_line(what: &str, name: &str, text: &str, fix: &str) -> Result<(), Failure> {
    if text.trim().is_empty() {
        return Err(Failure::new(
            what,
            format!("the {name} is blank"),
            Some(fix.to_owned()),
        ));
    }
    if text.contains(['\n', '\r']) {
        return Err(Failure::new(
            what,
            format!("the {name} must be one line"),
            Some(fix.to_owned()),
        ));
    }
    Ok(())
}

/// The mission a hold names, once the gate and the two lines are checked.
fn held(actor: Actor, input: &str, reason: &str, next: &str) -> Result<MissionId, Failure> {
    let id = gated(actor, "mission hold", input)?;
    let what = format!("cannot hold {id}");
    let fix = format!("minifactory mission hold {id} <REASON> --next <COMMAND>");
    one_line(&what, "reason", reason, &fix)?;
    one_line(&what, "next command", next, &fix)?;
    Ok(id)
}

pub fn hold(input: &str, reason: &str, next: &str) -> Result<Output> {
    let id = held(Actor::from_env()?, input, reason, next)?;
    hold_of(&crate::init::open()?, id, reason, next)
}

/// [`hold`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn hold_in(
    store: &Store,
    actor: Actor,
    input: &str,
    reason: &str,
    next: &str,
) -> Result<Output> {
    hold_of(store, held(actor, input, reason, next)?, reason, next)
}

fn hold_of(store: &Store, id: MissionId, reason: &str, next: &str) -> Result<Output> {
    let what = format!("cannot hold {id}");
    let writer = writer(store)?;
    let (read, group) = declare(
        &writer,
        &what,
        &format!("minifactory show {id}"),
        |_| Ok(id),
        &Declaration::Hold {
            reason: reason.to_owned(),
            next: next.to_owned(),
        },
        Actor::Human,
    )?;
    let mission = read.board().mission();
    let mut output = moved(
        &read,
        &group,
        format!("mission {id} held {reason}"),
        json!({
            "id": id.to_string(),
            "state": mission.state.as_str(),
            "reason": reason,
            "next": next,
        }),
    );
    output.push_line(format!("next {next}"));
    Ok(output)
}

pub fn release(input: &str) -> Result<Output> {
    let id = gated(Actor::from_env()?, "mission release", input)?;
    release_of(&crate::init::open()?, id)
}

/// [`release`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn release_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    release_of(store, gated(actor, "mission release", input)?)
}

/// The refusal of a release on a mission that is not held: it says what the mission is,
/// and the next step is `run` for a mission `run` takes, `show` for any other (NB-0209).
/// `run` takes a done mission whose merge is still to do, as the queue does; `merged` says
/// whether it is done.
fn not_held(id: MissionId, state: MissionState, merged: bool) -> Failure {
    let next = match state {
        MissionState::Ready | MissionState::Running | MissionState::Review => {
            format!("minifactory run {id}")
        }
        MissionState::Done if !merged => format!("minifactory run {id}"),
        MissionState::Draft
        | MissionState::Checks
        | MissionState::Human
        | MissionState::Problem
        | MissionState::Held
        | MissionState::Done
        | MissionState::Abandoned => format!("minifactory show {id}"),
    };
    Failure::new(
        format!("cannot release {id}"),
        format!("{id} is {state}, not held: there is nothing to release"),
        Some(next),
    )
}

fn release_of(store: &Store, id: MissionId) -> Result<Output> {
    let state = shown::read::<MissionSnapshot>(store, id)?.state;
    if state != MissionState::Held {
        let merged = state == MissionState::Done
            && store
                .branch_merged(id)
                .map_err(|err| Failure::store(format!("cannot release {id}"), &err))?;
        return Err(not_held(id, state, merged).into());
    }
    let writer = writer(store)?;
    let (read, group) = declare(
        &writer,
        &format!("cannot release {id}"),
        &format!("minifactory show {id}"),
        |_| Ok(id),
        &Declaration::Release,
        Actor::Human,
    )?;
    let mission = read.board().mission();
    Ok(moved(
        &read,
        &group,
        format!("mission {id} {} {}", mission.state, mission.mission.title),
        json!({ "id": id.to_string(), "state": mission.state.as_str() }),
    ))
}

pub fn ready(input: &str) -> Result<Output> {
    let id = gated(Actor::from_env()?, "mission ready", input)?;
    ready_of(&crate::init::open()?, id)
}

/// [`ready`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn ready_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    ready_of(store, gated(actor, "mission ready", input)?)
}

fn ready_of(store: &Store, id: MissionId) -> Result<Output> {
    let writer = writer(store)?;
    let what = format!("cannot validate {id}");
    let fix = format!("minifactory show {id}");
    let (read, group) = retried(&what, &fix, || {
        let read = board(writer.store(), id, &what)?;
        let group = read.board().decide(&Declaration::Validate)?;
        let mission = &read.board().mission().mission;
        let mut decisions = Vec::new();
        for decision in &mission.decided {
            if let Some(entry) = writer.store().read::<Decision>(*decision)? {
                decisions.push(entry.snapshot);
            }
        }
        let unsettled = mission.unsettled(&decisions);
        if let Some(first) = unsettled.first() {
            let decision = match first {
                Unsettled::NotAccepted { decision, .. } | Unsettled::Missing { decision } => {
                    *decision
                }
            };
            return Err(Failure::new(
                &what,
                format!(
                    "the decisions it treats as closed are not all accepted: {}",
                    unsettled
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
                Some(format!(
                    "minifactory decision accept {decision}, then minifactory mission ready {id}"
                )),
            )
            .into());
        }
        Ok((
            writer.write_group(&read, &group, role_of(Actor::Human))?,
            group,
        ))
    })?;
    let mission = read.board().mission();
    let mut output = moved(
        &read,
        &group,
        format!("mission {id} ready {}", mission.mission.title),
        json!({ "id": id.to_string(), "state": mission.state.as_str() }),
    );
    output.push_line(format!("next minifactory run {id}"));
    Ok(output)
}
