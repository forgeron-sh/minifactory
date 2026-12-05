//! `minifactory initiative`: create an initiative (DEC-0048), and the human gates that
//! move it. `show` and `list` are the generic reads, called from `main`.

use anyhow::Result;
use minifactory_model::{
    Drive, DriveId, EntityId, EntityKind, Initiative, InitiativeEvent, InitiativeId,
    InitiativeStatus, MissionId, MissionSnapshot, MissionState, Role, Snapshot,
};
use minifactory_store::{Head, Record, Store};
use serde_json::json;

use crate::actor::{Actor, require_human};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::read::Listed;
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

pub fn new(title: &str, goal: &str, links: &[String]) -> Result<Output> {
    let what = "cannot create an initiative";
    let fix = "minifactory initiative new --title <one line> --goal <a few lines> --link <ID>...";
    // Checked before an identifier is allocated: the model refuses the same when the
    // initiative is written, which would burn the number.
    Initiative::check(title, goal).map_err(|err| Failure::new(what, err, Some(fix.to_owned())))?;
    // Open to every role (DEC-0010): a draft waits on the human, which is the gate.
    let actor = Actor::from_env()?;
    if actor == Actor::Agent(Role::Steward) && links.is_empty() {
        return Err(Failure::new(
            what,
            "the steward gathers notes: an initiative of its own links at least one (DEC-0051)",
            Some(fix.to_owned()),
        )
        .refused()
        .into());
    }
    let ids = links
        .iter()
        .map(|input| {
            input.parse::<EntityId>().map_err(|_| {
                Failure::new(
                    what,
                    format!("link {input:?} is not an identifier such as DBT-0001"),
                    Some(fix.to_owned()),
                )
                .usage_error()
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    // The kinds and the repeats, before the lock: the model's own rule.
    Initiative::new(InitiativeId::new(u32::MAX), title, goal)
        .and_then(|probe| probe.with_links(ids.clone()))
        .map_err(|err| Failure::new(what, err, Some("minifactory notes".to_owned())))?;
    let actor = role_of(actor);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let initiative = retried(what, "minifactory list initiatives", || {
        // Under the lock and before the counter moves: a refused link allocates nothing.
        gatherable(writer.store(), &ids)?;
        let id = writer.allocate::<InitiativeId>(actor)?;
        let initiative = Initiative::new(id, title, goal)
            .and_then(|initiative| initiative.with_links(ids.clone()))
            .map_err(|err| {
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
    output.insert(
        "links",
        json!(
            initiative
                .links
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        ),
    );
    output.push_line(format!(
        "next minifactory initiative activate {}",
        initiative.id
    ));
    Ok(output)
}

/// Refuses a link that names no note of this clone, a note that is no longer live, and a
/// note that a draft or an active initiative already gathers: DEC-0051 gathers a note
/// once. An initiative ref that cannot be read refuses too, naming the ref, as it may be
/// the one that holds the link.
fn gatherable(store: &Store, links: &[EntityId]) -> Result<(), Fault> {
    let what = "cannot create an initiative";
    for link in links {
        let Some(entry) = crate::notes::find(store, *link)? else {
            return Err(Failure::new(
                what,
                format!("{link} does not exist in this repository"),
                Some("minifactory notes".to_owned()),
            )
            .into());
        };
        if !crate::notes::is_live(entry.status) {
            return Err(Failure::new(
                what,
                format!(
                    "{link} is {}, and an initiative gathers live notes",
                    entry.status
                ),
                Some("minifactory notes".to_owned()),
            )
            .into());
        }
    }
    let Listed { snapshots, strays } = crate::read::listed::<Initiative>(store)?;
    if !strays.is_empty() {
        let refs: Vec<String> = strays
            .iter()
            .map(|(reference, _)| reference.clone())
            .collect();
        return Err(Failure::new(
            what,
            format!(
                "{} cannot be read, and may already gather one of the notes",
                refs.join(", ")
            ),
            Some(
                "minifactory list initiatives shows why; minifactory sync may fetch it again"
                    .to_owned(),
            ),
        )
        .into());
    }
    for link in links {
        let gathered = snapshots.iter().find(|initiative| {
            open_initiative(initiative.status) && initiative.links.contains(link)
        });
        if let Some(initiative) = gathered {
            return Err(Failure::new(
                what,
                format!(
                    "{link} is already gathered by {} ({})",
                    initiative.id, initiative.status
                ),
                Some(format!(
                    "minifactory show {}; abandon it first to regroup",
                    initiative.id
                )),
            )
            .into());
        }
    }
    Ok(())
}

/// Whether an initiative in `status` still holds its notes: a draft or an active one.
const fn open_initiative(status: InitiativeStatus) -> bool {
    match status {
        InitiativeStatus::Draft | InitiativeStatus::Active => true,
        InitiativeStatus::Done | InitiativeStatus::Abandoned => false,
    }
}

/// An initiative read for a command, or the failure that names why it cannot be.
fn read(store: &Store, id: InitiativeId) -> Result<(Head, Initiative), Fault> {
    match store.read::<Initiative>(id)? {
        Some(entry) => Ok((entry.head, entry.snapshot)),
        None => Err(shown::missing(&id, EntityKind::Initiative).into()),
    }
}

/// The initiative a human gate names: refused to an agent role, then parsed.
fn gated(actor: Actor, command: &str, input: &str) -> Result<InitiativeId> {
    require_human(actor, command)?;
    Ok(shown::parse(input, EntityKind::Initiative)?)
}

/// A human gate on one initiative: the event `make` builds from it is appended to its
/// ref, after the head is read under the store lock.
fn gate_of(
    store: &Store,
    actor: Actor,
    id: InitiativeId,
    verb: &str,
    make: impl Fn(&Store, &Initiative) -> Result<InitiativeEvent, Fault>,
) -> Result<Output> {
    let writer = writer(store)?;
    let what = format!("cannot {verb} {id}");
    let after = retried(&what, &format!("minifactory show {id}"), || {
        let (head, initiative) = read(writer.store(), id)?;
        let event = make(writer.store(), &initiative)?;
        let after = initiative.apply(&event)?;
        writer.append::<Initiative>(id, Some(head), &Record::Event(event), role_of(actor))?;
        Ok(after)
    })?;
    Ok(written(&after))
}

/// `initiative activate`: appends `Activated` and creates the initiative's drive in one ref
/// transaction (DEC-0048). The event is checked against the initiative before a drive
/// number is allocated, so a refused activation moves no counter. An initiative that
/// already has a drive keeps it: none is created, and the output names it.
pub fn activate(input: &str) -> Result<Output> {
    let actor = Actor::from_env()?;
    let id = gated(actor, "initiative activate", input)?;
    activate_of(&crate::init::open()?, actor, id).map(crate::sync::unsent)
}

/// [`activate`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn activate_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    activate_of(store, actor, gated(actor, "initiative activate", input)?)
}

fn activate_of(store: &Store, actor: Actor, id: InitiativeId) -> Result<Output> {
    let writer = writer(store)?;
    let what = format!("cannot activate {id}");
    let (after, drive) = retried(&what, &format!("minifactory show {id}"), || {
        let (head, initiative) = read(writer.store(), id)?;
        let event = InitiativeEvent::Activated { initiative: id };
        let after = initiative.apply(&event)?;
        let (drive, created) = match writer.store().initiative_drive(id)? {
            Some(existing) => (existing, None),
            None => {
                let number = writer.allocate::<DriveId>(role_of(actor))?;
                (number, Some(Drive::for_initiative(number, id)))
            }
        };
        writer.activate_initiative(id, head, created.as_ref(), role_of(actor))?;
        Ok((after, drive))
    })?;
    let mut output = written(&after);
    let line = format!("drive {drive} {id}");
    let mut human: Vec<String> = output
        .render(crate::form::Form::Human)
        .lines()
        .map(str::to_owned)
        .collect();
    human.push(crate::ui::note(&format!("{drive} is the drive of {id}")));
    output.push_line(line);
    output.insert("drive", json!(drive.to_string()));
    Ok(output.with_human(human))
}

pub fn done(input: &str) -> Result<Output> {
    let actor = Actor::from_env()?;
    let id = gated(actor, "initiative done", input)?;
    done_of(&crate::init::open()?, actor, id).map(crate::sync::unsent)
}

/// [`done`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn done_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    done_of(store, actor, gated(actor, "initiative done", input)?)
}

fn done_of(store: &Store, actor: Actor, id: InitiativeId) -> Result<Output> {
    gate_of(store, actor, id, "finish", |store, initiative| {
        let event = InitiativeEvent::Done {
            initiative: initiative.id,
        };
        // The life cycle first: a draft, done or abandoned initiative is refused for its
        // status, whatever its missions are.
        initiative.apply(&event)?;
        under_way(store, initiative.id)?;
        Ok(event)
    })
}

/// The folder of the mission refs.
const MISSIONS_FOLDER: &str = "refs/minifactory/missions/";

/// Whether a mission in `state` is under way: every state but the two that end it. A
/// draft one counts, since it would later run in an initiative that is finished.
const fn is_under_way(state: MissionState) -> bool {
    match state {
        MissionState::Draft
        | MissionState::Ready
        | MissionState::Running
        | MissionState::Checks
        | MissionState::Review
        | MissionState::Human
        | MissionState::Problem
        | MissionState::Held => true,
        MissionState::Done | MissionState::Abandoned => false,
    }
}

/// Whether `reference` is exactly the ref the layout gives a mission identifier.
fn is_mission_ref(reference: &str) -> bool {
    reference
        .strip_prefix(MISSIONS_FOLDER)
        .and_then(|name| name.parse::<MissionId>().ok())
        .is_some_and(|mission| minifactory_store::layout::ref_of(mission) == reference)
}

/// Refuses to finish an initiative while a mission naming it is under way. A mission ref
/// that cannot be read refuses it too, naming the ref: it may be one of them.
fn under_way(store: &Store, id: InitiativeId) -> Result<(), Fault> {
    let what = format!("cannot finish {id}");
    let Listed { snapshots, strays } = crate::read::listed::<MissionSnapshot>(store)?;
    // A ref that is not named as a mission's ref is no mission: it cannot be one of {id}.
    let refs: Vec<String> = strays
        .iter()
        .map(|(reference, _)| reference.clone())
        .filter(|reference| is_mission_ref(reference))
        .collect();
    if !refs.is_empty() {
        return Err(Failure::new(
            what,
            format!(
                "{} cannot be read, and may be a mission of {id} that is under way",
                refs.join(", ")
            ),
            Some(
                "minifactory list missions shows why; minifactory sync may fetch it again"
                    .to_owned(),
            ),
        )
        .into());
    }
    let running: Vec<String> = snapshots
        .iter()
        .filter(|mission| mission.mission.initiative == Some(id) && is_under_way(mission.state))
        .map(|mission| format!("{} {}", mission.mission.id, mission.state.as_str()))
        .collect();
    if running.is_empty() {
        return Ok(());
    }
    Err(Failure::new(
        what,
        format!("a mission of it is under way: {}", running.join(", ")),
        Some(format!(
            "finish or abandon it first: minifactory show {id} lists its missions"
        )),
    )
    .into())
}

pub fn abandon(input: &str) -> Result<Output> {
    let actor = Actor::from_env()?;
    let id = gated(actor, "initiative abandon", input)?;
    abandon_of(&crate::init::open()?, actor, id).map(crate::sync::unsent)
}

/// [`abandon`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn abandon_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    abandon_of(store, actor, gated(actor, "initiative abandon", input)?)
}

fn abandon_of(store: &Store, actor: Actor, id: InitiativeId) -> Result<Output> {
    gate_of(store, actor, id, "abandon", |_, initiative| {
        Ok(InitiativeEvent::Abandoned {
            initiative: initiative.id,
        })
    })
}
