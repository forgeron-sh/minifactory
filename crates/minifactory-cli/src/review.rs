//! `minifactory review`: the reviewer's verdict on a mission in review (DEC-0002).

use anyhow::Result;
use minifactory_model::{Declaration, EntityKind, FixId, FixItem, MissionId, Role};
use serde_json::json;

use crate::actor::{Actor, owned_by};
use crate::drive::at_boundary;
use crate::failure::Failure;
use crate::mission::{board, declare, moved};
use crate::output::Output;
use crate::shown;
use crate::write::{Fault, retried, writer};

pub fn valid(input: &str) -> Result<Output> {
    owned_by(Role::Reviewer, "review valid")?;
    let id: MissionId = shown::parse(input, EntityKind::Mission)?;
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let (read, group) = declare(
        &writer,
        &format!("cannot record {id} valid"),
        &format!("minifactory board {id}"),
        |_| Ok(id),
        &Declaration::Valid,
    )?;
    let state = read.board().mission().state;
    Ok(moved(
        &read,
        &group,
        format!("{id} valid: {state}"),
        json!({ "id": id.to_string(), "verdict": "valid" }),
    ))
}

/// A finding as a fix item: its first line is the title, the whole text the body.
fn item(id: FixId, mission: MissionId, round: u8, finding: &str) -> FixItem {
    let title = finding
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default();
    FixItem::new(id, mission, round, title).with_body(finding)
}

pub fn not_valid(input: &str, findings: &[String]) -> Result<Output> {
    owned_by(Role::Reviewer, "review not-valid")?;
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
    let (read, group, items) = retried(&what, &fix, || {
        let read = board(writer.store(), id, &what)?;
        let round = read.board().next_round();
        // Checked first on identifiers no counter reaches, so a verdict the model
        // refuses allocates nothing.
        let provisional: Vec<FixItem> = round.map_or_else(Vec::new, |round| {
            findings
                .iter()
                .zip((0..u32::MAX).rev())
                .map(|(finding, number)| item(FixId::new(number), id, round, finding))
                .collect()
        });
        read.board().decide(&Declaration::NotValid {
            findings: provisional,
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
        let mut items = Vec::new();
        if let Some(round) = round {
            for finding in findings {
                items.push(item(writer.allocate::<FixId>()?, id, round, finding));
            }
        }
        let group = read.board().decide(&Declaration::NotValid {
            findings: items.clone(),
        })?;
        Ok((writer.write_group(&read, &group)?, group, items))
    })?;
    let mission = read.board().mission();
    let ids: Vec<String> = items.iter().map(|item| item.id.to_string()).collect();
    let line = if items.is_empty() {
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
        Actor::from_env(),
        &format!("{id} not valid"),
        &mut output,
    );
    Ok(output)
}
