//! `minifactory settings`: show the factory's Settings, and set one key of it (DEC-0074).
//! Only the human sets; the server judges the value, so a fixed gate or a number out of
//! range is refused with the server's own words.

use anyhow::Result;
use minifactory_model::schedule::{Billing, Isolation};
use minifactory_model::{
    AgentRole, Dispatch, Effort, Gate, MergeMethod, ModelName, Policy, Setting, Settings,
};
use serde_json::{Map, Value, json};

use crate::actor::{Actor, require_human};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;

const KEYS: &str = "model.<role>, effort.<role>, billing.<role>, isolation.<role>, fallback.<role>, tags.<role>, fix-rounds, merge-method, gating-workflow, \
                    pull-request-label, sessions-at-once, dispatch, triage, triage-settle, triage-batch, inspection-every, \
                    monthly-budget, budget-warning, transcript-days, pool-margin or gate.<gate>";

const EFFORTS: [(&str, Effort); 4] = [
    ("low", Effort::Low),
    ("medium", Effort::Medium),
    ("high", Effort::High),
    ("max", Effort::Max),
];

const BILLINGS: [(&str, Option<Billing>); 3] = [
    ("any", None),
    ("subscription", Some(Billing::Subscription)),
    ("metered", Some(Billing::Metered)),
];

const ISOLATIONS: [(&str, Option<Isolation>); 3] = [
    ("any", None),
    ("worktree", Some(Isolation::Worktree)),
    ("container", Some(Isolation::Container)),
];

const METHODS: [(&str, MergeMethod); 3] = [
    ("merge", MergeMethod::Merge),
    ("squash", MergeMethod::Squash),
    ("rebase", MergeMethod::Rebase),
];

const DISPATCHES: [(&str, Dispatch); 2] = [("auto", Dispatch::Auto), ("manual", Dispatch::Manual)];

/// Every key with its value as `show` prints it, in the order of the Settings page.
fn rows(settings: &Settings) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    for role in AgentRole::ALL {
        let agent = settings.agent(role);
        rows.push((
            format!("model.{role}"),
            agent
                .model
                .map_or_else(|| "machine".to_owned(), |model| model.to_string()),
        ));
        rows.push((
            format!("effort.{role}"),
            agent.effort.map_or_else(
                || "machine".to_owned(),
                |effort| name_of(&EFFORTS, effort).to_owned(),
            ),
        ));
        rows.push((
            format!("billing.{role}"),
            name_of(&BILLINGS, agent.billing).to_owned(),
        ));
        rows.push((
            format!("isolation.{role}"),
            name_of(&ISOLATIONS, agent.isolation).to_owned(),
        ));
        rows.push((format!("fallback.{role}"), list_or_none(&agent.fallback)));
        rows.push((format!("tags.{role}"), list_or_none(&agent.tags)));
    }
    let flow = &settings.flow;
    let or_none = |text: Option<String>| text.unwrap_or_else(|| "none".to_owned());
    rows.extend([
        ("fix-rounds".to_owned(), flow.fix_rounds.to_string()),
        (
            "merge-method".to_owned(),
            name_of(&METHODS, flow.merge_method).to_owned(),
        ),
        (
            "gating-workflow".to_owned(),
            or_none(flow.gating_workflow.clone()),
        ),
        (
            "pull-request-label".to_owned(),
            flow.pull_request_label.clone(),
        ),
        (
            "sessions-at-once".to_owned(),
            flow.sessions_at_once.to_string(),
        ),
        (
            "dispatch".to_owned(),
            name_of(&DISPATCHES, flow.dispatch).to_owned(),
        ),
        (
            "triage".to_owned(),
            name_of(&DISPATCHES, flow.triage).to_owned(),
        ),
        ("triage-settle".to_owned(), flow.triage_settle.to_string()),
        ("triage-batch".to_owned(), flow.triage_batch.to_string()),
        (
            "inspection-every".to_owned(),
            flow.inspection_every.to_string(),
        ),
        (
            "monthly-budget".to_owned(),
            or_none(flow.monthly_budget.map(|cents| cents.to_string())),
        ),
        ("budget-warning".to_owned(), flow.budget_warning.to_string()),
        (
            "transcript-days".to_owned(),
            flow.transcript_days.to_string(),
        ),
        (
            "pool-margin".to_owned(),
            flow.pool_margin_seconds.to_string(),
        ),
    ]);
    for gate in Gate::ALL {
        let policy = settings.policy(gate);
        let fixed = if gate.is_fixed() { " (fixed)" } else { "" };
        rows.push((format!("gate.{gate}"), format!("{policy}{fixed}")));
    }
    rows
}

/// A comma separated list as `show` prints it, `none` when empty.
fn list_or_none<T: std::fmt::Display>(items: &[T]) -> String {
    if items.is_empty() {
        "none".to_owned()
    } else {
        items
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    }
}

/// The items of a comma separated list, none for `none`.
fn list(text: &str) -> Vec<String> {
    if text == "none" {
        return Vec::new();
    }
    text.split(',').map(|item| item.trim().to_owned()).collect()
}

fn name_of<T: PartialEq + Copy>(table: &[(&'static str, T)], value: T) -> &'static str {
    table
        .iter()
        .find(|(_, candidate)| *candidate == value)
        .map_or("", |(name, _)| name)
}

pub fn show() -> Result<Output> {
    let store = crate::init::open()?;
    let settings = store
        .settings()
        .map_err(|err| Failure::store("cannot read the settings", &err))?;
    let rows = rows(&settings);
    let lines = rows
        .iter()
        .map(|(key, value)| format!("{key} {value}"))
        .collect();
    let map: Map<String, Value> = rows
        .into_iter()
        .map(|(key, value)| (key, Value::String(value)))
        .collect();
    Ok(Output::new(lines, json!({ "settings": map })))
}

/// `settings set KEY VALUE...`: the value is the words after the key, joined by a space,
/// so `gate.triage-ticket veto 1d` needs no quotes.
pub fn set(key: &str, words: &[String]) -> Result<Output> {
    require_human(Actor::from_env()?, "settings set")?;
    let value = words.join(" ");
    let setting = parse(key, &value)?;
    crate::init::open()?
        .client()?
        .change_settings(setting, role_of(Actor::Human))
        .map_err(|err| {
            Failure::new(
                format!("cannot set {key} to {:?}", value.trim()),
                err,
                Some("minifactory settings show".to_owned()),
            )
        })?;
    let shown = value.trim().to_owned();
    Ok(Output::new(
        vec![format!("setting {key} {shown}")],
        json!({ "key": key, "value": shown }),
    ))
}

/// The refusal of a key or a value: what was given, and the form that is expected.
fn bad(key: &str, value: &str, expected: &str) -> Failure {
    Failure::new(
        format!("cannot set {key} to {value:?}"),
        format!("expected {expected}"),
        Some("minifactory settings show".to_owned()),
    )
    .usage_error()
}

fn number<T: std::str::FromStr>(key: &str, value: &str) -> Result<T, Failure> {
    value.parse().map_err(|_| bad(key, value, "a whole number"))
}

/// A choice among `table`, named by `key`.
fn choice<T: Copy>(key: &str, value: &str, table: &[(&str, T)]) -> Result<T, Failure> {
    table
        .iter()
        .find(|(name, _)| *name == value)
        .map(|(_, found)| *found)
        .ok_or_else(|| {
            let names: Vec<&str> = table.iter().map(|(name, _)| *name).collect();
            bad(key, value, &names.join(", "))
        })
}

fn role(key: &str, value: &str, role: &str) -> Result<AgentRole, Failure> {
    role.parse().map_err(|_| {
        let names: Vec<&str> = AgentRole::ALL.iter().map(|role| role.as_str()).collect();
        bad(key, value, &format!("a role: {}", names.join(", ")))
    })
}

fn parse(key: &str, value: &str) -> Result<Setting, Failure> {
    if let Some(name) = key.strip_prefix("model.") {
        let model = ModelName::try_from(value.to_owned())
            .map_err(|_| bad(key, value, "a model name such as opus, sonnet or haiku"))?;
        return Ok(Setting::Model(role(key, value, name)?, model));
    }
    if let Some(name) = key.strip_prefix("effort.") {
        return Ok(Setting::Effort(
            role(key, value, name)?,
            choice(key, value, &EFFORTS)?,
        ));
    }
    if let Some(name) = key.strip_prefix("billing.") {
        return Ok(Setting::Billing(
            role(key, value, name)?,
            choice(key, value, &BILLINGS)?,
        ));
    }
    if let Some(name) = key.strip_prefix("isolation.") {
        return Ok(Setting::Isolation(
            role(key, value, name)?,
            choice(key, value, &ISOLATIONS)?,
        ));
    }
    if let Some(name) = key.strip_prefix("tags.") {
        return Ok(Setting::Tags(role(key, value, name)?, list(value)));
    }
    if let Some(name) = key.strip_prefix("fallback.") {
        let models = list(value)
            .into_iter()
            .map(ModelName::try_from)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| bad(key, value, "model names separated by commas, or none"))?;
        return Ok(Setting::Fallback(role(key, value, name)?, models));
    }
    if let Some(name) = key.strip_prefix("gate.") {
        let gate: Gate = name.parse().map_err(|_| {
            let names: Vec<&str> = Gate::ALL.iter().map(|gate| gate.as_str()).collect();
            bad(key, value, &format!("a gate: {}", names.join(", ")))
        })?;
        let policy: Policy = value
            .parse()
            .map_err(|_| bad(key, value, "human, auto or veto <number><s|m|h|d>"))?;
        return Ok(Setting::Gate(gate, policy));
    }
    let optional = |text: &str| (text != "none").then(|| text.to_owned());
    match key {
        "fix-rounds" => Ok(Setting::FixRounds(number(key, value)?)),
        "merge-method" => Ok(Setting::MergeMethod(choice(key, value, &METHODS)?)),
        "gating-workflow" => Ok(Setting::GatingWorkflow(optional(value))),
        "pull-request-label" => Ok(Setting::PullRequestLabel(value.to_owned())),
        "sessions-at-once" => Ok(Setting::SessionsAtOnce(number(key, value)?)),
        "dispatch" => Ok(Setting::Dispatch(choice(key, value, &DISPATCHES)?)),
        "triage" => Ok(Setting::Triage(choice(key, value, &DISPATCHES)?)),
        "triage-settle" => Ok(Setting::TriageSettle(number(key, value)?)),
        "triage-batch" => Ok(Setting::TriageBatch(number(key, value)?)),
        "inspection-every" => Ok(Setting::InspectionEvery(number(key, value)?)),
        "monthly-budget" => Ok(Setting::MonthlyBudget(
            optional(value).map(|_| number(key, value)).transpose()?,
        )),
        "budget-warning" => Ok(Setting::BudgetWarning(number(key, value)?)),
        "transcript-days" => Ok(Setting::TranscriptDays(number(key, value)?)),
        "pool-margin" => Ok(Setting::PoolMargin(number(key, value)?)),
        _ => Err(bad(key, value, &format!("a key: {KEYS}"))),
    }
}
