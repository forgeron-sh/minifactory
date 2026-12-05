//! `minifactory research`: write a research entry (DEC-0071) and list them with how stale
//! each is. `show` is the generic read, called from `main`.

use anyhow::Result;
use minifactory_model::research::{
    Changed, Periods, Research, ResearchKind, Source, StaleReason, Staleness,
};
use minifactory_model::{EntityId, ResearchId, Timestamp};
use minifactory_store::Record;
use serde_json::json;

use crate::actor::Actor;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::read::Listed;
use crate::time::utc;
use crate::write::{now, retried, writer};

const FIX: &str = "minifactory research new --kind <benchmark|survey|study|watch> --title <one line> --finding <a few lines> --web <URL> | --path <PATH> | --entry <ID>";

/// The kind a command line names, refused with the allowed ones.
fn kind_of(input: &str, what: &str) -> Result<ResearchKind, Failure> {
    ResearchKind::ALL
        .into_iter()
        .find(|kind| kind.as_str() == input)
        .ok_or_else(|| {
            let allowed: Vec<&str> = ResearchKind::ALL.iter().map(|kind| kind.as_str()).collect();
            Failure::new(
                what,
                format!(
                    "{input:?} is not a research kind: the kinds are {}",
                    allowed.join(", ")
                ),
                Some(FIX.to_owned()),
            )
            .usage_error()
        })
}

pub fn new(
    kind: &str,
    title: &str,
    finding: &str,
    web: &[String],
    paths: &[String],
    entries: &[String],
) -> Result<Output> {
    let what = "cannot write research";
    let kind = kind_of(kind, what)?;
    let mut sources: Vec<Source> = web
        .iter()
        .map(|url| Source::Web { url: url.clone() })
        .chain(paths.iter().map(|path| Source::Path { path: path.clone() }))
        .collect();
    for input in entries {
        let id = input.parse::<EntityId>().map_err(|_| {
            Failure::new(
                what,
                format!("source {input:?} is not an identifier such as RES-0001"),
                Some(FIX.to_owned()),
            )
            .usage_error()
        })?;
        sources.push(Source::Entry { id });
    }
    // Before an identifier is allocated: the model refuses the same when the entry is
    // written, which would burn the number.
    Research::check(title, finding, &sources)
        .map_err(|err| Failure::new(what, err, Some(FIX.to_owned())))?;
    // Open to every role: research is written by whoever reads outside the code.
    let actor = role_of(Actor::from_env()?);
    let checked = now();
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let research = retried(what, "minifactory research list", || {
        let id = writer.allocate::<ResearchId>(actor)?;
        let research = Research::new(
            id,
            title,
            finding,
            kind,
            sources.clone(),
            actor,
            checked,
            Vec::new(),
        )
        .map_err(|err| Failure::new(what, err, Some(FIX.to_owned())))?;
        writer.append::<Research>(id, None, &Record::Created(research.clone()), actor)?;
        Ok(research)
    })?;
    Ok(Output::new(
        vec![format!(
            "research {} {} {}",
            research.id, research.kind, research.title
        )],
        json!({
            "id": research.id.to_string(),
            "kind": research.kind.as_str(),
            "title": research.title,
        }),
    ))
}

/// Why an entry is stale, in the words of a listing.
fn reason(reason: &StaleReason) -> String {
    match reason {
        StaleReason::Period { period_days, .. } => format!("older than {period_days} days"),
        StaleReason::SourceChanged { source } => format!("source changed: {source}"),
    }
}

/// The entries with their kind, age and staleness. `stale` keeps the stale ones. What
/// changed in the code is not read yet (MIS-0255), so only age makes an entry stale.
pub fn list(stale: bool) -> Result<Output> {
    list_at(stale, now())
}

fn list_at(stale: bool, at: Timestamp) -> Result<Output> {
    let store = crate::init::open()?;
    let Listed { snapshots, strays } = crate::read::listed::<Research>(&store)?;
    let periods = Periods::default();
    let changed = Changed::default();
    let mut lines = Vec::new();
    let mut rows = Vec::new();
    for research in &snapshots {
        let staleness = research.staleness(at, &periods, &changed);
        if stale && !staleness.is_stale() {
            continue;
        }
        let age_days = at
            .as_unix_seconds()
            .saturating_sub(research.checked.as_unix_seconds())
            / 86_400;
        let why = match &staleness {
            Staleness::Current => None,
            Staleness::Stale(why) => Some(reason(why)),
        };
        lines.push(match &why {
            Some(why) => format!(
                "{} {} {age_days}d stale {why} {}",
                research.id, research.kind, research.title
            ),
            None => format!(
                "{} {} {age_days}d current {}",
                research.id, research.kind, research.title
            ),
        });
        rows.push(json!({
            "id": research.id.to_string(),
            "kind": research.kind.as_str(),
            "title": research.title,
            "age_days": age_days,
            "staleness": staleness.as_str(),
            "reason": why,
            "checked": utc(research.checked),
        }));
    }
    let mut output = Output::new(lines, json!({ "research": rows }));
    for (reference, why) in strays {
        output.warn(format!("{reference} cannot be read: {why}"));
    }
    Ok(output)
}

/// The generic `show`, then what it does not hold: the kind, the last check, the sources
/// and the findings a recheck replaced. Here and not in `read`, which this mission does
/// not touch.
pub fn show(input: &str) -> Result<Output> {
    let store = crate::init::open()?;
    let mut output = crate::read::show_in(&store, input)?;
    let EntityId::Research(id) = crate::shown::parse_any(input)? else {
        return Ok(output);
    };
    let research = crate::shown::read::<Research>(&store, id)?;
    let names: Vec<String> = research.sources.iter().map(Source::name).collect();
    let line = format!(
        "{} checked {} sources {}",
        research.kind,
        utc(research.checked),
        names.join(", ")
    );
    output.push_both(line.clone(), line);
    for revision in &research.history {
        let line = format!(
            "replaced {} {}",
            utc(revision.checked),
            revision.finding.replace('\n', " ")
        );
        output.push_both(line.clone(), line);
    }
    let history: Vec<serde_json::Value> = research
        .history
        .iter()
        .map(|revision| {
            json!({
                "finding": revision.finding,
                "sources": revision.sources.iter().map(Source::name).collect::<Vec<_>>(),
                "checked": utc(revision.checked),
            })
        })
        .collect();
    output.insert("kind", json!(research.kind.as_str()));
    output.insert("checked", json!(utc(research.checked)));
    output.insert("sources", json!(names));
    output.insert("history", json!(history));
    Ok(output)
}
