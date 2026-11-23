//! `minifactory inbox`: what waits on a human, oldest first.

use anyhow::Result;
use minifactory_model::{Decision, DecisionStatus, MissionSnapshot, MissionState, Timestamp};
use minifactory_store::Store;
use serde_json::json;

use crate::failure::Failure;
use crate::output::Output;
use crate::shown::{Row, Shown, plural};
use crate::time::utc;

struct Waiting {
    row: Row,
    waits_for: &'static str,
    /// When the entity's latest commit was written. Nothing moves a proposed decision, a
    /// draft mission or a mission in problem but the human, so it is when it began to wait.
    since: Timestamp,
}

/// What a mission in this state waits on the human for, if anything.
const fn mission_waits(state: MissionState) -> Option<&'static str> {
    match state {
        MissionState::Draft => Some("ready"),
        MissionState::Problem => Some("a decision on what to do"),
        MissionState::Ready
        | MissionState::Running
        | MissionState::Review
        | MissionState::Done
        | MissionState::Abandoned => None,
    }
}

const fn decision_waits(status: DecisionStatus) -> Option<&'static str> {
    match status {
        DecisionStatus::Proposed => Some("accept or reject"),
        DecisionStatus::Accepted | DecisionStatus::Rejected | DecisionStatus::Superseded => None,
    }
}

fn waiting<S: Shown>(
    store: &Store,
    waits: impl Fn(&S) -> Option<&'static str>,
    found: &mut Vec<Waiting>,
    strays: &mut Vec<String>,
) -> Result<(), Failure> {
    let kind = <S::Id as minifactory_model::NumberedId>::KIND;
    let listing = store
        .list::<S::Id>()
        .map_err(|err| Failure::store(format!("cannot list {}", plural(kind)), &err))?;
    strays.extend(listing.strays.into_iter().map(|stray| stray.reference));
    for id in listing.ids {
        let entry = match store.read::<S>(id) {
            Ok(Some(entry)) => entry,
            Ok(None) => continue,
            // Shown here, so a broken entity does not hide the rest of the inbox.
            Err(err) if err.is_about_content() => {
                strays.push(format!("{id}: {err}"));
                continue;
            }
            Err(err) => return Err(crate::shown::unreadable(&id, &err)),
        };
        if let Some(waits_for) = waits(&entry.snapshot) {
            let since = store
                .written_at(entry.head)
                .map_err(|err| crate::shown::unreadable(&id, &err))?;
            found.push(Waiting {
                row: Row::of(&entry.snapshot),
                waits_for,
                since,
            });
        }
    }
    Ok(())
}

pub fn run() -> Result<Output> {
    let store = crate::init::open()?;
    let mut found = Vec::new();
    let mut strays = Vec::new();
    waiting::<MissionSnapshot>(
        &store,
        |mission| mission_waits(mission.state),
        &mut found,
        &mut strays,
    )?;
    waiting::<Decision>(
        &store,
        |decision| decision_waits(decision.status),
        &mut found,
        &mut strays,
    )?;
    found.sort_by_key(|waiting| waiting.since);
    let mut text: Vec<String> = found
        .iter()
        .map(|waiting| {
            format!(
                "{}  {}  {:<9} waits for {}  {}",
                utc(waiting.since),
                waiting.row.id,
                waiting.row.state_text(),
                waiting.waits_for,
                waiting.row.title
            )
        })
        .collect();
    if found.is_empty() {
        text.push("nothing waits on you".to_owned());
    }
    text.extend(strays.iter().map(|stray| format!("stray {stray}")));
    Ok(Output::new(
        text,
        json!({
            "items": found
                .iter()
                .map(|waiting| json!({
                    "id": waiting.row.id,
                    "title": waiting.row.title,
                    "state": waiting.row.state,
                    "waits_for": waiting.waits_for,
                    "since": waiting.since.as_unix_seconds(),
                }))
                .collect::<Vec<_>>(),
            "strays": strays,
        }),
    ))
}
