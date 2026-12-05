//! `minifactory review`: the reviewer's verdict on a mission in review (DEC-0002).

use anyhow::Result;
use minifactory_model::{Declaration, EntityKind, Finding, FixId, MissionId, Role};
use serde_json::json;

use crate::actor::{Actor, owned_by};
use crate::drive::{at_boundary, role_of};
use crate::failure::Failure;
use crate::mission::{board, declare, moved};
use crate::output::Output;
use crate::question::FromSession;
use crate::rules;
use crate::shown;
use crate::write::{retried, writer};

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the stages that call it are MIS-0200")
)]
pub mod pack;

pub fn valid(input: &str) -> Result<Output> {
    let actor = owned_by(Role::Reviewer, "review valid")?;
    let id: MissionId = shown::parse(input, EntityKind::Mission)?;
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let (read, group) = declare(
        &writer,
        &format!("cannot record {id} valid"),
        &format!("minifactory show {id}"),
        |_| Ok(id),
        &Declaration::Valid,
        actor,
    )?;
    let state = read.board().mission().state;
    let mut output = moved(
        &read,
        &group,
        format!("review {id} valid {state}"),
        json!({ "id": id.to_string(), "verdict": "valid" }),
    );
    // The tickets the mission closes follow it to done (DEC-0065), so nothing is set
    // here; the rules run once on what is left.
    rules::run_after(&writer, actor, None, &FromSession::rules()).add_to(&mut output, false);
    Ok(output)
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
    let fix = format!("minifactory show {id}");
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
            "review {id} not-valid round {} {}",
            mission.round, mission.state
        )
    } else {
        format!(
            "review {id} not-valid round {} fixes {}",
            mission.round,
            ids.join(" ")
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
    rules::run_after(&writer, actor, None, &FromSession::rules()).add_to(&mut output, false);
    Ok(output)
}
