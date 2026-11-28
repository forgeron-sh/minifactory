//! `minifactory review`: the reviewer's verdict on a mission in review (DEC-0002).

use anyhow::Result;
use minifactory_model::{Declaration, EntityKind, Finding, FixId, MissionId, Role};
use serde_json::json;

use crate::actor::owned_by;
use crate::drive::{at_boundary, role_of};
use crate::failure::Failure;
use crate::mission::{board, declare, moved};
use crate::output::Output;
use crate::shown;
use crate::write::{Fault, retried, writer};

pub fn valid(input: &str) -> Result<Output> {
    let actor = owned_by(Role::Reviewer, "review valid")?;
    let id: MissionId = shown::parse(input, EntityKind::Mission)?;
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let (read, group) = declare(
        &writer,
        &format!("cannot record {id} valid"),
        &format!("minifactory board {id}"),
        |_| Ok(id),
        &Declaration::Valid,
        actor,
    )?;
    let state = read.board().mission().state;
    Ok(moved(
        &read,
        &group,
        format!("{id} valid: {state}"),
        json!({ "id": id.to_string(), "verdict": "valid" }),
    ))
}

/// A finding: its first line is the title, the whole text the body.
fn finding(text: &str) -> Finding {
    let title = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default();
    Finding {
        title: title.to_owned(),
        body: text.to_owned(),
    }
}

pub fn not_valid(input: &str, findings: &[String]) -> Result<Output> {
    let actor = owned_by(Role::Reviewer, "review not-valid")?;
    let id: MissionId = shown::parse(input, EntityKind::Mission)?;
    let what = format!("cannot record {id} not valid");
    let fix = format!("minifactory board {id}");
    if findings.iter().any(|finding| finding.trim().is_empty()) {
        return Err(Failure::new(
            &what,
            "a finding is empty",
            Some("give each finding as text to --finding".to_owned()),
        )
        .into());
    }
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let found: Vec<Finding> = findings.iter().map(|text| finding(text)).collect();
    let (read, group, ids) = retried(&what, &fix, || {
        let read = board(writer.store(), id, &what)?;
        let round = read.board().next_round();
        // Checked first on identifiers no counter reaches, so a verdict the model
        // refuses allocates nothing.
        let provisional: Vec<FixId> = round.map_or_else(Vec::new, |_| {
            (0..u32::MAX)
                .rev()
                .take(found.len())
                .map(FixId::new)
                .collect()
        });
        read.board().decide(&Declaration::NotValid {
            findings: found.clone(),
            fixes: provisional,
        })?;
        // A verdict that advances the mission past an unread item is refused by the
        // store; finding it here keeps the counter where it is too (NB-0023).
        if let Some(reference) = writer.store().unreadable_items(id)?.into_iter().next() {
            return Err(Fault::Store(
                minifactory_store::StoreError::UnreadableItem {
                    reference,
                    mission: id,
                },
            ));
        }
        let mut ids = Vec::new();
        if round.is_some() {
            for _ in &found {
                ids.push(writer.allocate::<FixId>(role_of(actor))?);
            }
        }
        let group = read.board().decide(&Declaration::NotValid {
            findings: found.clone(),
            fixes: ids.clone(),
        })?;
        Ok((
            writer.write_group(&read, &group, role_of(actor))?,
            group,
            ids,
        ))
    })?;
    let mission = read.board().mission();
    let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
    let line = if ids.is_empty() {
        format!(
            "{id} not valid after round {}: {}, a human decides with minifactory mission resolve {id} done|abandoned",
            mission.round, mission.state
        )
    } else {
        format!(
            "{id} not valid: round {} opened with {}",
            mission.round,
            ids.join(", ")
        )
    };
    let mut output = moved(
        &read,
        &group,
        line,
        json!({ "id": id.to_string(), "verdict": "not valid", "fixes": ids }),
    );
    at_boundary(
        &writer,
        mission.mission.drive,
        actor,
        &format!("{id} not valid"),
        &mut output,
    );
    Ok(output)
}
