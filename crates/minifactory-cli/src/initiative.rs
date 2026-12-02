//! `minifactory initiative`: an initiative groups missions under one aim (DEC-0047). The
//! writing commands are open to every actor, as `mission new` is: grouping missions grants
//! no right and passes no gate.

use anyhow::Result;
use minifactory_model::{
    EntityKind, Initiative, InitiativeEvent, InitiativeId, MissionId, MissionSnapshot, Snapshot,
};
use minifactory_store::{Record, Store};
use serde_json::json;

use crate::actor::Actor;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;
use crate::write::{Fault, now, retried, writer};

/// An initiative read for a command, with the head its events follow.
fn read(store: &Store, id: InitiativeId) -> Result<(minifactory_store::Head, Initiative), Fault> {
    match store.read::<Initiative>(id)? {
        Some(entry) => Ok((entry.head, entry.snapshot)),
        None => Err(shown::missing(&id, EntityKind::Initiative).into()),
    }
}

/// The initiative other than `except` that holds `mission`, the first by identifier.
fn holder(
    store: &Store,
    mission: MissionId,
    except: InitiativeId,
) -> Result<Option<InitiativeId>, Fault> {
    for id in store.list::<InitiativeId>()?.ids {
        if id == except {
            continue;
        }
        if let Some(entry) = store.read::<Initiative>(id)?
            && entry.snapshot.missions.contains(&mission)
        {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

pub fn new(title: &str, body: &str) -> Result<Output> {
    let what = "cannot create an initiative";
    let usage = "minifactory initiative new --title <one line> --body <the aim>";
    // Before the lock and the counter, so a refused title allocates nothing.
    Initiative::check(title).map_err(|err| Failure::new(what, err, Some(usage.to_owned())))?;
    // Open to every role, as `mission new` is (DEC-0035): the agent's role under a marker,
    // the human without.
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let initiative = retried(what, "minifactory list initiatives", || {
        let id = writer.allocate::<InitiativeId>(actor)?;
        let initiative = Initiative::new(id, title, body, now())
            .map_err(|err| Failure::new(what, err, Some(usage.to_owned())))?;
        writer.append::<Initiative>(id, None, &Record::Created(initiative.clone()), actor)?;
        Ok(initiative)
    })?;
    let id = initiative.id;
    let next = format!("minifactory initiative add {id} <MIS-ID>...");
    Ok(Output::new(
        vec![format!("initiative {id} created"), format!("next {next}")],
        json!({ "id": id.to_string(), "title": initiative.title }),
    )
    .with_human(vec![
        crate::ui::ok(&format!("{id} created  {}", initiative.title)),
        crate::ui::next(&next),
    ]))
}

pub fn add(input: &str, missions: &[String]) -> Result<Output> {
    let id: InitiativeId = shown::parse(input, EntityKind::Initiative)?;
    let wanted = missions
        .iter()
        .map(|mission| shown::parse::<MissionId>(mission, EntityKind::Mission))
        .collect::<Result<Vec<_>, _>>()?;
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let fix = format!("minifactory show {id}");
    retried(&format!("cannot add to {id}"), &fix, || {
        let (mut head, initiative) = read(writer.store(), id)?;
        // Every mission is checked before the first event is written, so one refusal
        // leaves the initiative as it was.
        for (position, mission) in wanted.iter().enumerate() {
            let refuse = |why: String, fix: String| {
                Fault::from(Failure::new(
                    format!("cannot add {mission} to {id}"),
                    why,
                    Some(fix),
                ))
            };
            if writer.store().read::<MissionSnapshot>(*mission)?.is_none() {
                return Err(shown::missing(mission, EntityKind::Mission).into());
            }
            if initiative.missions.contains(mission)
                || wanted
                    .iter()
                    .take(position)
                    .any(|earlier| earlier == mission)
            {
                return Err(refuse(format!("{mission} is already in {id}"), fix.clone()));
            }
            if let Some(other) = holder(writer.store(), *mission, id)? {
                return Err(refuse(
                    format!("{mission} is already in {other}"),
                    format!("minifactory initiative remove {other} {mission}"),
                ));
            }
        }
        let mut snapshot = initiative;
        for mission in &wanted {
            let event = InitiativeEvent::MissionAdded { mission: *mission };
            snapshot = snapshot.apply(&event)?;
            head = writer.append::<Initiative>(id, Some(head), &Record::Event(event), actor)?;
        }
        Ok(())
    })?;
    let mut text: Vec<String> = wanted
        .iter()
        .map(|mission| format!("initiative {id} added {mission}"))
        .collect();
    text.push(format!("next {fix}"));
    let mut human: Vec<String> = wanted
        .iter()
        .map(|mission| crate::ui::ok(&format!("{id} added {mission}")))
        .collect();
    human.push(crate::ui::next(&fix));
    Ok(Output::new(
        text,
        json!({
            "id": id.to_string(),
            "added": wanted.iter().map(ToString::to_string).collect::<Vec<_>>(),
        }),
    )
    .with_human(human))
}

pub fn remove(input: &str, mission: &str) -> Result<Output> {
    let id: InitiativeId = shown::parse(input, EntityKind::Initiative)?;
    let mission: MissionId = shown::parse(mission, EntityKind::Mission)?;
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let fix = format!("minifactory show {id}");
    retried(&format!("cannot remove {mission} from {id}"), &fix, || {
        let (head, initiative) = read(writer.store(), id)?;
        if !initiative.missions.contains(&mission) {
            return Err(Failure::new(
                format!("cannot remove {mission} from {id}"),
                format!("{mission} is not in {id}"),
                Some(fix.clone()),
            )
            .into());
        }
        let event = InitiativeEvent::MissionRemoved { mission };
        initiative.apply(&event)?;
        writer.append::<Initiative>(id, Some(head), &Record::Event(event), actor)?;
        Ok(())
    })?;
    Ok(Output::new(
        vec![
            format!("initiative {id} removed {mission}"),
            format!("next {fix}"),
        ],
        json!({ "id": id.to_string(), "removed": mission.to_string() }),
    )
    .with_human(vec![
        crate::ui::ok(&format!("{id} removed {mission}")),
        crate::ui::next(&fix),
    ]))
}
