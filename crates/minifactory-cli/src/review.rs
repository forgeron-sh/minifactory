//! `minifactory review`: the reviewer's verdict on a mission in review (DEC-0002).

use anyhow::Result;
use minifactory_model::debt::{Debt, DebtStatus};
use minifactory_model::defect::{Defect, DefectStatus};
use minifactory_model::{Declaration, EntityId, EntityKind, Finding, FixId, MissionId, Role};
use minifactory_store::{Store, Writer};
use serde_json::json;

use crate::actor::{Actor, owned_by};
use crate::drive::{at_boundary, role_of};
use crate::failure::Failure;
use crate::mission::{board, declare, moved};
use crate::output::Output;
use crate::question::FromSession;
use crate::rules;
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
        &format!("minifactory show {id}"),
        |_| Ok(id),
        &Declaration::Valid,
        actor,
    )?;
    let state = read.board().mission().state;
    let links = read.board().mission().mission.links.clone();
    let mut output = moved(
        &read,
        &group,
        format!("review {id} valid {state}"),
        json!({ "id": id.to_string(), "verdict": "valid" }),
    );
    // A rule's mission is valid: the notes it was proposed for are fixed (DEC-0050), then
    // the rules run once on what is left.
    fix_linked(&writer, actor, &links).add_to(&mut output);
    rules::run_after(&writer, actor, None, &FromSession::rules()).add_to(&mut output, false);
    Ok(output)
}

/// What setting a valid mission's linked notes fixed did.
struct Fixed {
    /// Whether the mission links anything: a mission with no link prints nothing.
    linked: bool,
    moved: Vec<String>,
    failed: Vec<(String, String)>,
}

/// Sets each linked debt and defect that is `open` fixed, by the reviewer role, one after
/// the other: a note already fixed or obsolete, and an entity of another type, are left
/// as they are. A move that fails is told and the next one is tried.
fn fix_linked(writer: &Writer<'_>, actor: Actor, links: &[EntityId]) -> Fixed {
    let mut fixed = Fixed {
        linked: !links.is_empty(),
        moved: Vec::new(),
        failed: Vec::new(),
    };
    for link in links {
        match is_open(writer.store(), *link) {
            Ok(false) => {}
            Ok(true) => match crate::note::fix_in(writer, actor, *link) {
                Ok(()) => fixed.moved.push(link.to_string()),
                Err(failure) => fixed.failed.push((link.to_string(), failure.to_string())),
            },
            Err(failure) => fixed.failed.push((link.to_string(), failure.to_string())),
        }
    }
    fixed
}

/// Whether `link` is a debt or a defect whose status is `open`.
fn is_open(store: &Store, link: EntityId) -> Result<bool, Failure> {
    let unreadable = |err| shown::unreadable(&link, &err);
    match link {
        EntityId::Debt(id) => Ok(store
            .read::<Debt>(id)
            .map_err(unreadable)?
            .is_none_or(|entry| entry.snapshot.status == DebtStatus::Open)),
        EntityId::Defect(id) => Ok(store
            .read::<Defect>(id)
            .map_err(unreadable)?
            .is_none_or(|entry| entry.snapshot.status == DefectStatus::Open)),
        // Only these two types have `fixed`.
        EntityId::Mission(_)
        | EntityId::Milestone(_)
        | EntityId::Fix(_)
        | EntityId::Decision(_)
        | EntityId::Drive(_)
        | EntityId::Session(_)
        | EntityId::Question(_)
        | EntityId::Risk(_)
        | EntityId::Note(_)
        | EntityId::Trap(_)
        | EntityId::Alert(_)
        | EntityId::Initiative(_)
        | EntityId::Delivery(_)
        | EntityId::StrategicInitiative(_)
        | EntityId::Ticket(_) => Ok(false),
    }
}

impl Fixed {
    fn add_to(self, output: &mut Output) {
        if !self.linked {
            return;
        }
        for id in &self.moved {
            output.push_line(format!("fixed {id}"));
        }
        for (id, cause) in &self.failed {
            output.push_line(format!("note {id} not fixed: {cause}"));
        }
        output.insert("fixed", json!(self.moved));
        if !self.failed.is_empty() {
            output.insert(
                "not_fixed",
                json!(
                    self.failed
                        .iter()
                        .map(|(id, cause)| json!({ "id": id, "cause": cause }))
                        .collect::<Vec<_>>()
                ),
            );
        }
    }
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
