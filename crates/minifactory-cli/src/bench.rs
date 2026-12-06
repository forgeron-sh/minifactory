//! `minifactory bench`: a problem posed for a rational decision (DEC-0075). This file holds
//! the commands that ask, read and drop a bench; its stages are in `pipeline`.

mod external;
mod pipeline;
mod trial;
mod workshop;

use anyhow::Result;
use minifactory_model::bench::{Bench, BenchEvent, BenchKind, BenchState, Stage};
use minifactory_model::{BenchId, EntityId, EntityKind};
use minifactory_store::Record;
use serde_json::json;

use crate::actor::Actor;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;
use crate::write::{Fault, now, retried, writer};

pub use pipeline::{Ran, StageAgent, run_stage};
pub use workshop::{choose, feedback, workshop};

const NEW_FIX: &str =
    "minifactory bench new <TITLE> --kind <tech|product|process> --problem <TEXT> [--for <ID>]";

fn written(bench: &Bench) -> Output {
    Output::new(
        vec![format!(
            "bench {} {} {}",
            bench.id,
            bench.state.as_str(),
            bench.title
        )],
        json!({
            "id": bench.id.to_string(),
            "state": bench.state.as_str(),
            "title": bench.title,
            "kind": bench.kind.as_str(),
        }),
    )
}

/// `bench new`: the human, the product role or the triage agent asks. A bench waits for the
/// `bench` agent to frame it.
pub fn new(title: &str, kind: BenchKind, problem: &str, serves: Option<&str>) -> Result<Output> {
    let what = "cannot ask a bench";
    let serves: Option<EntityId> = serves.map(shown::parse_any).transpose()?;
    // Checked before an identifier is allocated: the model refuses it when it is written,
    // which would burn the number.
    Bench::check(title, problem)
        .map_err(|err| Failure::new(what, err, Some(NEW_FIX.to_owned())).usage_error())?;
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let bench = retried(what, "minifactory bench list", || {
        let id = writer.allocate::<BenchId>(actor)?;
        let bench = Bench::new(id, title, kind, actor, serves, problem, now())
            .map_err(|err| Failure::new(what, err, Some(NEW_FIX.to_owned())).usage_error())?;
        writer.append::<Bench>(id, None, &Record::Created(bench.clone()), actor)?;
        Ok(bench)
    })?;
    let mut output = written(&bench);
    output.push_line(format!("next minifactory agents bench run {}", bench.id));
    Ok(output)
}

/// `bench list`.
pub fn list(state: Option<&str>, json: bool) -> Result<Output> {
    crate::read::list(EntityKind::Bench, state, None, json)
}

/// `bench show`: the entity as every `show` prints it, then the stages, the options with
/// the script they were measured by, the rounds and the recommendation.
pub fn show(input: &str) -> Result<Output> {
    let id: BenchId = shown::parse(input, EntityKind::Bench)?;
    let store = crate::init::open()?;
    let bench = shown::read::<Bench>(&store, id)?;
    let mut output = crate::read::show_in(&store, input)?;
    for line in lines_of(&bench) {
        output.push_line(line);
    }
    Ok(output)
}

fn lines_of(bench: &Bench) -> Vec<String> {
    let mut lines = vec![format!("kind: {}", bench.kind)];
    lines.push(format!("asked by: {}", bench.asked_by));
    if let Some(serves) = bench.serves {
        lines.push(format!("for: {serves}"));
    }
    for stage in Stage::ALL {
        let mark = match bench.state.next_stage() {
            Some(next) if next == stage => "next",
            Some(_) | None => "",
        };
        if !mark.is_empty() {
            lines.push(format!("stage {stage}: {mark}"));
        }
    }
    for constraint in &bench.constraints {
        lines.push(format!("constraint: {}", constraint.text));
    }
    for criterion in &bench.criteria {
        lines.push(format!(
            "criterion {:?}: {}",
            criterion.weight, criterion.name
        ));
    }
    if let Some(script) = &bench.script {
        lines.push(format!("script: {script}"));
    }
    for option in &bench.options {
        match (&option.dropped, &option.tried) {
            (Some(reason), _) => lines.push(format!("option {}: dropped, {reason}", option.name)),
            (None, Some(tried)) => {
                let measures: Vec<String> = tried
                    .measures
                    .iter()
                    .map(|measure| format!("{} {}", measure.name, measure.value))
                    .collect();
                lines.push(format!(
                    "option {}: tried, {}",
                    option.name,
                    measures.join(", ")
                ));
            }
            (None, None) => lines.push(format!("option {}: not tried", option.name)),
        }
    }
    for research in &bench.research {
        lines.push(format!("research: {research}"));
    }
    for round in &bench.rounds {
        lines.push(format!("round by {}: {}", round.by, round.said));
    }
    if let Some(rec) = &bench.recommendation {
        lines.push(format!(
            "recommendation: {} ({:?} confidence)",
            rec.option, rec.confidence
        ));
    }
    if let Some(chosen) = &bench.chosen {
        lines.push(format!("chosen: {} in {}", chosen.option, chosen.decision));
    }
    if let Some(reason) = &bench.dropped {
        lines.push(format!("dropped: {reason}"));
    }
    lines
}

/// `bench drop`: whoever asked, or the human, gives the bench up.
pub fn drop(input: &str, reason: &str) -> Result<Output> {
    let what = "cannot drop the bench";
    let id: BenchId = shown::parse(input, EntityKind::Bench)?;
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let bench = retried(what, &format!("minifactory show {id}"), || {
        let Some(entry) = writer.store().read::<Bench>(id)? else {
            return Err(Fault::from(shown::missing(&id, EntityKind::Bench)));
        };
        let event = BenchEvent::Dropped {
            bench: id,
            reason: reason.to_owned(),
            at: now(),
        };
        writer.append::<Bench>(id, Some(entry.head), &Record::Event(event.clone()), actor)?;
        Ok(entry.snapshot)
    })?;
    let mut output = written(&Bench {
        state: BenchState::Dropped,
        ..bench
    });
    output.push_line(format!("reason: {reason}"));
    Ok(output)
}

/// `agents bench run <BEN-ID>`: the next stage of the bench, run by the agent the
/// environment names.
pub fn run_agent(input: &str) -> Result<Output> {
    let id: BenchId = shown::parse(input, EntityKind::Bench)?;
    let agent = external::External::from_env()?;
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let ran = run_stage(&writer, id, &agent, actor)?;
    Ok(report(id, &ran))
}

fn report(id: BenchId, ran: &Ran) -> Output {
    match ran {
        Ran::Done { stage, wrote } => Output::new(
            vec![format!("bench {id} {stage} stage done: wrote {wrote}")],
            json!({"id": id.to_string(), "stage": stage.as_str(), "wrote": wrote}),
        ),
        Ran::Waiting { state, why } => Output::new(
            vec![format!("bench {id} is {state}: {why}")],
            json!({"id": id.to_string(), "state": state.as_str(), "waiting": why}),
        ),
        Ran::Over { state } => Output::new(
            vec![format!("bench {id} is {state}: nothing to run")],
            json!({"id": id.to_string(), "state": state.as_str()}),
        ),
    }
}

#[cfg(test)]
mod tests;
