//! The workshop and the decision of a bench (DEC-0075): the human answers a round, and
//! chooses. Both are human gates, so a session with a role marker never passes them.

use anyhow::Result;
use minifactory_model::architecture::{
    Architecture, ArchitectureDraft, Content, EntryId, Library, Ring,
};
use minifactory_model::bench::{
    Bench, BenchEvent, BenchKind, BenchState, Confidence, Place, Round,
};
use minifactory_model::decision::{DecisionKind, Size, Template};
use minifactory_model::{ArchitectureId, BenchId, Decision, DecisionId, EntityKind, Snapshot};
use minifactory_store::Record;

use crate::actor::{Actor, require_human};
use crate::cli::DeltaArgs;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;
use crate::state::{Head, Store, Writer};
use crate::write::{Fault, now, retried, writer};

fn read(writer: &Writer<'_>, id: BenchId) -> Result<(Head, Bench), Fault> {
    match writer.store().read::<Bench>(id)? {
        Some(entry) => Ok((entry.head, entry.snapshot)),
        None => Err(shown::missing(&id, EntityKind::Bench).into()),
    }
}

/// What a bench says about itself to the human who answers it: its state, what each option
/// measured, the rounds so far and what to do next.
fn state_lines(bench: &Bench) -> Vec<String> {
    let mut lines = vec![format!(
        "bench {} {} {}",
        bench.id, bench.state, bench.title
    )];
    lines.push(format!("problem: {}", bench.problem));
    for criterion in &bench.criteria {
        lines.push(format!(
            "criterion {:?}: {}",
            criterion.weight, criterion.name
        ));
    }
    for option in &bench.options {
        match (&option.dropped, &option.tried) {
            (Some(reason), _) => lines.push(format!("option {}: dropped, {reason}", option.name)),
            (None, Some(tried)) => lines.push(format!(
                "option {}: {}; {}",
                option.name,
                measures_of(tried),
                tried.summary
            )),
            (None, None) => lines.push(format!("option {}: not tried", option.name)),
        }
    }
    for round in &bench.rounds {
        lines.push(format!("round by {}: {}", round.by, round.said));
    }
    if let Some(rec) = &bench.recommendation {
        lines.push(format!(
            "recommendation: {} ({:?} confidence): {}",
            rec.option, rec.confidence, rec.evidence
        ));
    }
    lines.push(match bench.state {
        BenchState::Workshop => format!(
            "next minifactory bench workshop {} --said <TEXT> [--changed <TEXT>]",
            bench.id
        ),
        BenchState::Recommended => format!("next minifactory bench choose {}", bench.id),
        BenchState::Asked | BenchState::Researching | BenchState::Trying => {
            "next the bench agent runs its stages".to_owned()
        }
        BenchState::Decided | BenchState::Dropped => "next nothing: the bench is over".to_owned(),
    });
    lines
}

fn measures_of(tried: &minifactory_model::bench::Try) -> String {
    tried
        .measures
        .iter()
        .map(|measure| format!("{} {}", measure.name, measure.value))
        .collect::<Vec<_>>()
        .join(", ")
}

/// One round of the workshop, appended as the human's. When it changed something the
/// bench goes back to try, so the tries are measured again on what changed; when nothing
/// changed it stays in the workshop for the agent to recommend.
fn answer(
    id: BenchId,
    said: &str,
    changed: &str,
    place: Place,
    command: &str,
    actor: Actor,
) -> Result<Bench> {
    require_human(actor, command)?;
    let what = "cannot answer the workshop";
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let fix = format!("minifactory bench show {id}");
    let round = Round {
        by: role_of(actor),
        place,
        said: said.to_owned(),
        changed: changed.to_owned(),
        at: now(),
    };
    let mut bench = retried(what, &fix, || {
        let (head, bench) = read(&writer, id)?;
        let event = BenchEvent::Feedback {
            bench: id,
            round: round.clone(),
        };
        let next = bench.apply(&event)?;
        writer.append::<Bench>(id, Some(head), &Record::Event(event), role_of(actor))?;
        Ok(next)
    })?;
    // A separate write, so a conflict on it does not record the round twice.
    if !changed.trim().is_empty() {
        bench = retried(what, &fix, || {
            let (head, bench) = read(&writer, id)?;
            let event = BenchEvent::Retried {
                bench: id,
                at: now(),
            };
            let next = bench.apply(&event)?;
            writer.append::<Bench>(id, Some(head), &Record::Event(event), role_of(actor))?;
            Ok(next)
        })?;
    }
    Ok(bench)
}

/// `bench feedback`: the human's answer, from anywhere a shell runs.
pub fn feedback(input: &str, said: &str, changed: Option<&str>) -> Result<Output> {
    let id: BenchId = shown::parse(input, EntityKind::Bench)?;
    let bench = answer(
        id,
        said,
        changed.unwrap_or_default(),
        Place::Feedback,
        "bench feedback",
        Actor::from_env()?,
    )?;
    Ok(round_output(&bench))
}

fn round_output(bench: &Bench) -> Output {
    let mut output = Output::new(
        vec![format!(
            "bench {} {}: round {} recorded",
            bench.id,
            bench.state,
            bench.rounds.len()
        )],
        serde_json::json!({
            "id": bench.id.to_string(),
            "state": bench.state.as_str(),
            "rounds": bench.rounds.len(),
        }),
    );
    output.push_line(format!("next minifactory agents bench run {}", bench.id));
    output
}

/// `bench workshop`: for the human's own Claude. It pulls the bench, and with `--said`
/// pushes the human's answer.
pub fn workshop(input: &str, said: Option<&str>, changed: Option<&str>) -> Result<Output> {
    let actor = Actor::from_env()?;
    require_human(actor, "bench workshop")?;
    let id: BenchId = shown::parse(input, EntityKind::Bench)?;
    if let Some(said) = said {
        let bench = answer(
            id,
            said,
            changed.unwrap_or_default(),
            Place::Workshop,
            "bench workshop",
            actor,
        )?;
        let mut output = round_output(&bench);
        for line in state_lines(&bench) {
            output.push_line(line);
        }
        return Ok(output);
    }
    let store = crate::init::open()?;
    let bench = shown::read::<Bench>(&store, id)?;
    let lines = state_lines(&bench);
    Ok(Output::new(
        lines,
        serde_json::json!({
            "id": id.to_string(),
            "state": bench.state.as_str(),
            "rounds": bench.rounds.len(),
        }),
    ))
}

/// The next number a library of the Architecture can take.
fn next_library(store: &Store) -> Result<EntryId, Failure> {
    let held = store
        .read::<Architecture>(ArchitectureId::new(1))
        .map_err(|err| Failure::new("cannot read the Architecture", err, None))?;
    let last = held.map_or(0, |entry| {
        entry
            .snapshot
            .entries
            .iter()
            .filter_map(|entry| match entry.content.id() {
                EntryId::Library(number) => Some(number),
                EntryId::Component(_)
                | EntryId::Convention(_)
                | EntryId::Pitfall(_)
                | EntryId::Tool(_)
                | EntryId::ThirdParty(_) => None,
            })
            .max()
            .unwrap_or(0)
    });
    Ok(EntryId::Library(last.saturating_add(1)))
}

/// The template of the decision a choice writes. The gain is what the chosen option
/// measured, the risk is the confidence and what the others measured, and the size is the
/// number of entries the delta drafts.
fn template_of(bench: &Bench, option: &str, entries: usize) -> Result<Template, Failure> {
    let what = "cannot write the decision";
    let missing = |text: String| {
        Failure::new(
            what,
            text,
            Some(format!("minifactory bench show {}", bench.id)),
        )
    };
    let Some(chosen) = bench
        .options
        .iter()
        .find(|candidate| candidate.name == option)
    else {
        return Err(missing(format!("{option:?} is not an option of the bench")));
    };
    let Some(tried) = &chosen.tried else {
        return Err(missing(format!(
            "{option:?} has no try to read its measures from"
        )));
    };
    let Some(rec) = &bench.recommendation else {
        return Err(missing("the bench has no recommendation".to_owned()));
    };
    let gain = format!("{option} measured {}", measures_of(tried));
    let others: Vec<String> = bench
        .survivors()
        .filter(|other| other.name != option)
        .filter_map(|other| {
            other
                .tried
                .as_ref()
                .map(|tried| format!("{} measured {}", other.name, measures_of(tried)))
        })
        .collect();
    let mut risk = format!(
        "the recommendation has {} confidence",
        confidence_word(rec.confidence)
    );
    if option != rec.option {
        risk.push_str(&format!(
            "; the bench recommended {}, not {option}",
            rec.option
        ));
    }
    if !others.is_empty() {
        risk.push_str(&format!("; {}", others.join("; ")));
    }
    let kind = match bench.kind {
        BenchKind::Tech => DecisionKind::Architecture,
        BenchKind::Product => DecisionKind::Product,
        BenchKind::Process => DecisionKind::Process,
    };
    let (size, size_means) = match entries {
        0 | 1 => (Size::Xs, "one entry"),
        2..=3 => (Size::S, "a few entries"),
        _ => (Size::M, "several entries"),
    };
    let review_if = match &bench.script {
        Some(script) => {
            format!("a measure of {script} regresses, or another option measures better")
        }
        None => "the measures no longer hold".to_owned(),
    };
    Ok(Template {
        kind,
        decided: format!("Choose {option} for {}", bench.title),
        gain,
        risk,
        size,
        size_means: size_means.to_owned(),
        review_if,
        from: format!("bench {}", bench.id),
    })
}

/// `bench choose`: the human picks an option of a recommended bench, by default the
/// recommended one. A proposed decision is written with a template drawn from the measures
/// and a delta; a tech bench with no delta given drafts the chosen library as `adopt`.
pub fn choose(input: &str, option: Option<&str>, delta_args: &DeltaArgs) -> Result<Output> {
    let what = "cannot choose";
    let actor = Actor::from_env()?;
    require_human(actor, "bench choose")?;
    let id: BenchId = shown::parse(input, EntityKind::Bench)?;
    let given = crate::decision::delta(delta_args)?;
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let library = next_library(&store)?;
    let fix = format!("minifactory bench show {id}");
    let (bench, decision) = {
        let (_, bench) = read(&writer, id).map_err(fault_failure(what, &fix))?;
        let name = match (option, &bench.recommendation) {
            (Some(name), _) => name.to_owned(),
            (None, Some(rec)) => rec.option.clone(),
            (None, None) => String::new(),
        };
        let event = |decision: DecisionId| BenchEvent::Chose {
            bench: id,
            option: name.clone(),
            decision,
            by: role_of(actor),
            at: now(),
        };
        // Judged before an identifier is allocated: a bench that cannot be chosen burns no
        // decision number.
        bench
            .apply(&event(DecisionId::new(1)))
            .map_err(|err| Failure::new(what, err, Some(fix.clone())))?;
        let mut delta = given.clone();
        if delta.is_empty() && bench.kind == BenchKind::Tech {
            let reason = bench.recommendation.as_ref().map_or_else(
                || format!("chosen by {id}"),
                |rec| first_line(&rec.evidence),
            );
            delta.architecture.push(ArchitectureDraft::Add {
                content: Content::Library(Library {
                    id: library,
                    name: name.clone(),
                    ring: Ring::Adopt,
                    reason,
                }),
                citations: Vec::new(),
            });
        }
        let entries = delta.product.len() + delta.architecture.len();
        let template = template_of(&bench, &name, entries)?;
        // The decision is written once, outside the retries: a conflict on the bench must not
        // write a second one.
        let decision_id = writer
            .allocate::<DecisionId>(role_of(actor))
            .map_err(|err| Failure::new(what, err, Some(fix.clone())))?;
        let decision = Decision::new(decision_id, template.decided.clone())
            .with_body(body_of(&bench, &name))
            .with_template(template)
            .with_delta(delta.product)
            .with_architecture_delta(delta.architecture);
        writer
            .append::<Decision>(
                decision_id,
                None,
                &Record::Created(decision.clone()),
                role_of(actor),
            )
            .map_err(|err| Failure::new(what, err, Some(fix.clone())))?;
        retried(
            &format!("cannot link {decision_id} to {id}; the decision is written and proposed"),
            &fix,
            || {
                let (head, bench) = read(&writer, id)?;
                let event = event(decision_id);
                bench.apply(&event)?;
                writer.append::<Bench>(id, Some(head), &Record::Event(event), role_of(actor))?;
                Ok(())
            },
        )?;
        (bench, decision)
    };
    let mut output = Output::new(
        vec![
            format!("bench {} decided: {}", bench.id, decision.title),
            format!("decision {} {}", decision.id, decision.status.as_str()),
            format!("next minifactory decision accept {}", decision.id),
        ],
        serde_json::json!({
            "id": bench.id.to_string(),
            "state": BenchState::Decided.as_str(),
            "decision": decision.id.to_string(),
        }),
    );
    output.push_line(format!(
        "gain: {}",
        decision.template.as_ref().map_or("", |t| &t.gain)
    ));
    Ok(output)
}

fn confidence_word(confidence: Confidence) -> &'static str {
    match confidence {
        Confidence::Low => "low",
        Confidence::Medium => "medium",
        Confidence::High => "high",
    }
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().trim().to_owned()
}

/// The reasoning of the decision: the problem, the recommendation and the rounds.
fn body_of(bench: &Bench, option: &str) -> String {
    let mut body = format!("Bench {}: {}\n\n{}\n", bench.id, bench.title, bench.problem);
    if let Some(rec) = &bench.recommendation {
        body.push_str(&format!("\nRecommended {}: {}\n", rec.option, rec.evidence));
    }
    for round in &bench.rounds {
        body.push_str(&format!("\nRound by {}: {}\n", round.by, round.said));
    }
    body.push_str(&format!("\nThe human chose {option}.\n"));
    body
}

/// A fault of a read outside the retries, as the failure the command reports.
fn fault_failure<'a>(what: &'a str, fix: &'a str) -> impl Fn(Fault) -> Failure + 'a {
    move |fault| match fault {
        Fault::Stop(failure) => failure,
        Fault::Store(err) => Failure::new(what, err, Some(fix.to_owned())),
    }
}
