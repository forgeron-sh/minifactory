//! `minifactory initiative`: an initiative groups missions under one aim (DEC-0047). The
//! writing commands are open to every actor, as `mission new` is: grouping missions grants
//! no right and passes no gate.

use anyhow::Result;
use minifactory_model::{
    EntityKind, Initiative, InitiativeEvent, InitiativeId, MissionId, MissionSnapshot,
    MissionState, Snapshot,
};
use minifactory_store::{Record, Store};
use serde_json::json;

use crate::actor::Actor;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown::{self, Row, Shown};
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

// Reading: the state and the progress are derived from the missions, never stored.

/// The state of each mission an initiative holds, `None` for one that cannot be read.
fn mission_states(store: &Store, initiative: &Initiative) -> Vec<Option<MissionState>> {
    initiative
        .missions
        .iter()
        .map(|id| match store.read::<MissionSnapshot>(*id) {
            Ok(Some(entry)) => Some(entry.snapshot.state),
            Ok(None) | Err(_) => None,
        })
        .collect()
}

/// An initiative as a row: its derived state, its progress as the one plain field and its
/// members in the JSON object.
fn row(store: &Store, initiative: &Initiative) -> Row {
    let (state, progress) = Initiative::derive(mission_states(store, initiative));
    let mut fields = serde_json::Map::new();
    fields.insert("done".to_owned(), json!(progress.done));
    fields.insert("total".to_owned(), json!(progress.total));
    fields.insert(
        "missions".to_owned(),
        json!(
            initiative
                .missions
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        ),
    );
    let mut row = Row::of(initiative);
    row.state = Some(state.as_str());
    row.detail = Some((progress.to_string(), fields));
    row.fields = vec![progress.to_string()];
    row
}

/// The rows of `initiatives` in the order given, keeping those in `state` when one is.
pub fn rows(store: &Store, initiatives: &[Initiative], state: Option<&str>) -> Vec<Row> {
    initiatives
        .iter()
        .map(|initiative| row(store, initiative))
        .filter(|row| state.is_none_or(|state| row.state == Some(state)))
        .collect()
}

/// Gives a row read as any entity its derived state and progress, if it is an initiative
/// that can be read again: otherwise the row stays as it is.
pub fn complete(store: &Store, found: &mut Row) {
    let Ok(id) = found.id.parse::<InitiativeId>() else {
        return;
    };
    if let Ok(Some(entry)) = store.read::<Initiative>(id) {
        *found = row(store, &entry.snapshot);
    }
}

/// A mission an initiative holds, as `show` prints it.
struct Member {
    id: MissionId,
    title: String,
    state: &'static str,
    /// The other initiatives that hold it: two clones may each have added it (DEC-0047).
    also_in: Vec<InitiativeId>,
}

fn members(store: &Store, initiative: &Initiative) -> Vec<Member> {
    // An initiative that cannot be read holds nothing the reader can tell of.
    let others: Vec<Initiative> = store
        .list::<InitiativeId>()
        .map(|listing| listing.ids)
        .unwrap_or_default()
        .into_iter()
        .filter(|id| *id != initiative.id)
        .filter_map(|id| store.read::<Initiative>(id).ok().flatten())
        .map(|entry| entry.snapshot)
        .collect();
    initiative
        .missions
        .iter()
        .map(|id| {
            let (title, state) = match store.read::<MissionSnapshot>(*id) {
                Ok(Some(entry)) => (
                    entry.snapshot.title().into_owned(),
                    entry.snapshot.state.as_str(),
                ),
                Ok(None) => (String::new(), "missing"),
                Err(_) => (String::new(), "unreadable"),
            };
            Member {
                id: *id,
                title,
                state,
                also_in: others
                    .iter()
                    .filter(|other| other.missions.contains(id))
                    .map(|other| other.id)
                    .collect(),
            }
        })
        .collect()
}

impl Member {
    fn plain_line(&self) -> String {
        let mut line = format!("member {} {} {}", self.id, self.state, self.title);
        for other in &self.also_in {
            line.push_str(&format!(" also in {other}"));
        }
        line.trim_end().to_owned()
    }

    fn json(&self) -> serde_json::Value {
        json!({
            "id": self.id.to_string(),
            "title": self.title,
            "state": self.state,
            "also_in": self.also_in.iter().map(ToString::to_string).collect::<Vec<_>>(),
        })
    }
}

/// `show` of an initiative: its row, one `member` line for each mission, then its body.
pub fn show(store: &Store, id: InitiativeId) -> Result<Output> {
    use crate::ui::{Tone, heading, paint, state_cell};
    let initiative = shown::read::<Initiative>(store, id)?;
    let head = row(store, &initiative);
    let members = members(store, &initiative);
    let mut text = vec![head.plain_line()];
    text.extend(members.iter().map(Member::plain_line));
    text.extend(
        initiative
            .body
            .lines()
            .map(|line| format!("body {line}").trim_end().to_owned()),
    );
    let mut human = shown::human_lines(std::slice::from_ref(&head));
    if !members.is_empty() {
        human.push(String::new());
        human.push(heading("missions", Some(&members.len().to_string())));
        human.extend(members.iter().map(|member| {
            let mut line = format!(
                "  {}  {}  {}",
                member.id,
                state_cell(member.state, 0),
                member.title
            );
            for other in &member.also_in {
                line.push_str(&format!(
                    "  {}",
                    paint(Tone::Dim, &format!("also in {other}"))
                ));
            }
            line
        }));
    }
    if !initiative.body.is_empty() {
        human.push(String::new());
        human.extend(initiative.body.lines().map(str::to_owned));
    }
    let snapshot = serde_json::to_value(&initiative)
        .map_err(|err| Failure::new(format!("cannot print {id}"), err, None))?;
    let mut value = head.json();
    if let serde_json::Value::Object(map) = &mut value {
        map.insert("kind".to_owned(), json!(EntityKind::Initiative.as_str()));
        map.insert("body".to_owned(), json!(initiative.body));
        map.insert(
            "members".to_owned(),
            json!(members.iter().map(Member::json).collect::<Vec<_>>()),
        );
        map.insert("snapshot".to_owned(), snapshot);
    }
    Ok(Output::new(text, value).with_human(human))
}
