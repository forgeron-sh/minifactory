//! `machine.toml` (DEC-0103): the machine's name, the projects it serves with a priority
//! each, and its pools of runners. Only the file is handled here: the process that claims
//! jobs from it comes with `runner start`.
//!
//! The file sits beside `agent.toml` in the user's configuration directory (DEC-0013),
//! never in a repository, and holds no secret.

use std::io::{BufRead, Write};
use std::path::Path;

use anyhow::Result;
use serde::Serialize;
use serde_json::json;
use toml::{Table, Value};

use crate::failure::Failure;
use crate::output::Output;

/// The file name, beside `agent.toml`.
pub const FILE: &str = "machine.toml";

/// Where the spike that closed the `cloud` kind is written down, for the refusal.
pub const SPIKE_REPORT: &str = "work/spikes/2026-12/SPK-DEC-0103-cloud-runners.md";

/// The most slots a pool may declare: a typo such as 5000 is refused rather than started.
const MAX_SLOTS: i64 = 1000;

/// Why a machine file or an answer is refused: always one line, naming the key, the
/// value and the form expected.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Issue {
    #[error("not valid TOML: {0}")]
    Toml(String),
    #[error("{key} is {value}, expected {expected}")]
    Key {
        key: String,
        value: String,
        expected: String,
    },
    #[error("the input ended while asking for {0}")]
    Ended(String),
    #[error("cannot talk to the terminal: {0}")]
    Terminal(String),
}

impl Issue {
    fn key(key: impl Into<String>, value: &Value, expected: impl Into<String>) -> Self {
        Self::Key {
            key: key.into(),
            value: one_line(&value.to_string()),
            expected: expected.into(),
        }
    }

    fn missing(key: impl Into<String>, expected: impl Into<String>) -> Self {
        Self::Key {
            key: key.into(),
            value: "missing".to_owned(),
            expected: expected.into(),
        }
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What a pool's runners run on. Only `local` is built: `cloud` is refused for good after
/// the spike, and `container` waits for a later mission, so neither is a variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PoolKind {
    Local,
}

/// A project of the machine, with the weight of its queue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MachineProject {
    pub url: String,
    pub priority: u8,
    /// The pools this project may use; every pool when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pools: Option<Vec<String>>,
}

/// A set of runners of one kind with the same agent and models.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pool {
    pub name: String,
    pub kind: PoolKind,
    /// A name of `agent.toml`.
    pub agent: String,
    pub models: Vec<String>,
    pub slots: u32,
    pub builds: bool,
}

/// What `machine.toml` holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Machine {
    pub name: String,
    #[serde(rename = "project")]
    pub projects: Vec<MachineProject>,
    #[serde(rename = "pool")]
    pub pools: Vec<Pool>,
}

/// The keys of `table` that are not in `known`, refused with the path they were found at.
fn only_known(table: &Table, path: &str, known: &[&str]) -> Result<(), Issue> {
    match table.iter().find(|(key, _)| !known.contains(&key.as_str())) {
        None => Ok(()),
        Some((key, value)) => Err(Issue::key(
            format!("{path}{key}"),
            value,
            format!("one of {}", known.join(", ")),
        )),
    }
}

fn text(table: &Table, path: &str, key: &str) -> Result<String, Issue> {
    let name = format!("{path}{key}");
    match table.get(key) {
        None => Err(Issue::missing(name, "a non-empty string")),
        Some(Value::String(value)) if !value.trim().is_empty() => Ok(value.clone()),
        Some(other) => Err(Issue::key(name, other, "a non-empty string")),
    }
}

fn list_of_tables<'a>(table: &'a Table, key: &str, what: &str) -> Result<Vec<&'a Table>, Issue> {
    match table.get(key) {
        None => Err(Issue::missing(key, format!("at least one [[{what}]]"))),
        Some(Value::Array(items)) if !items.is_empty() => items
            .iter()
            .map(|item| match item {
                Value::Table(body) => Ok(body),
                other => Err(Issue::key(key, other, format!("[[{what}]] tables"))),
            })
            .collect(),
        Some(other) => Err(Issue::key(key, other, format!("at least one [[{what}]]"))),
    }
}

fn names_of(table: &Table, key: &str, path: &str) -> Result<Option<Vec<String>>, Issue> {
    let Some(value) = table.get(key) else {
        return Ok(None);
    };
    let name = format!("{path}{key}");
    let expected = "a non-empty list of non-empty strings";
    let Value::Array(items) = value else {
        return Err(Issue::key(name, value, expected));
    };
    let names = items
        .iter()
        .map(|item| match item {
            Value::String(text) if !text.trim().is_empty() => Some(text.clone()),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()
        .filter(|names| !names.is_empty());
    names
        .map(Some)
        .ok_or_else(|| Issue::key(name, value, expected))
}

fn kind(table: &Table, path: &str) -> Result<PoolKind, Issue> {
    let name = format!("{path}kind");
    match table.get("kind") {
        None => Err(Issue::missing(name, "local")),
        Some(Value::String(word)) if word == "local" => Ok(PoolKind::Local),
        Some(other @ Value::String(word)) if word == "cloud" => Err(Issue::key(
            name,
            other,
            format!(
                "local: a cloud pool is refused, the spike found no way to run Claude Code cloud sessions under a job's token, see {SPIKE_REPORT}"
            ),
        )),
        Some(other @ Value::String(word)) if word == "container" => Err(Issue::key(
            name,
            other,
            "local: container pools are not built yet",
        )),
        Some(other) => Err(Issue::key(name, other, "local")),
    }
}

fn pool(table: &Table, index: usize, agents: &[&str]) -> Result<Pool, Issue> {
    let path = format!("pool[{index}].");
    only_known(
        table,
        &path,
        &["name", "kind", "agent", "models", "slots", "builds"],
    )?;
    let name = text(table, &path, "name")?;
    let kind = kind(table, &path)?;
    let agent = text(table, &path, "agent")?;
    if !agents.contains(&agent.as_str()) {
        let expected = if agents.is_empty() {
            "an agent of agent.toml, which declares none".to_owned()
        } else {
            format!("one of the agents of agent.toml: {}", agents.join(", "))
        };
        return Err(Issue::key(
            format!("{path}agent"),
            &Value::String(agent),
            expected,
        ));
    }
    let models = names_of(table, "models", &path)?
        .ok_or_else(|| Issue::missing(format!("{path}models"), "a non-empty list of models"))?;
    let slots = match table.get("slots") {
        None => return Err(Issue::missing(format!("{path}slots"), slots_form())),
        Some(other) => match other {
            Value::Integer(count) if (1..=MAX_SLOTS).contains(count) => u32::try_from(*count)
                .map_err(|_| Issue::key(format!("{path}slots"), other, slots_form()))?,
            _ => return Err(Issue::key(format!("{path}slots"), other, slots_form())),
        },
    };
    let builds = match table.get("builds") {
        None => false,
        Some(Value::Boolean(flag)) => *flag,
        Some(other) => return Err(Issue::key(format!("{path}builds"), other, "true or false")),
    };
    Ok(Pool {
        name,
        kind,
        agent,
        models,
        slots,
        builds,
    })
}

fn slots_form() -> String {
    format!("a whole number from 1 to {MAX_SLOTS}")
}

fn project(table: &Table, index: usize, pools: &[Pool]) -> Result<MachineProject, Issue> {
    let path = format!("project[{index}].");
    only_known(table, &path, &["url", "priority", "pools"])?;
    let url = text(table, &path, "url")?;
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"));
    if rest.is_none_or(str::is_empty) {
        return Err(Issue::key(
            format!("{path}url"),
            &Value::String(url),
            "http(s)://host[:port] with the project path",
        ));
    }
    let priority = match table.get("priority") {
        None => return Err(Issue::missing(format!("{path}priority"), priority_form())),
        Some(Value::Integer(weight)) if (1..=100).contains(weight) => {
            u8::try_from(*weight).unwrap_or(1)
        }
        Some(other) => {
            return Err(Issue::key(
                format!("{path}priority"),
                other,
                priority_form(),
            ));
        }
    };
    let named = names_of(table, "pools", &path)?;
    if let Some(named) = &named {
        let known: Vec<&str> = pools.iter().map(|pool| pool.name.as_str()).collect();
        if let Some(unknown) = named.iter().find(|name| !known.contains(&name.as_str())) {
            return Err(Issue::key(
                format!("{path}pools"),
                &Value::String(unknown.clone()),
                format!("names of the pools declared: {}", known.join(", ")),
            ));
        }
    }
    Ok(MachineProject {
        url,
        priority,
        pools: named,
    })
}

fn priority_form() -> &'static str {
    "a whole number from 1 to 100"
}

impl Machine {
    /// Reads the file. `agents` are the names `agent.toml` declares: a pool names one.
    pub fn parse(text: &str, agents: &[&str]) -> Result<Self, Issue> {
        let table: Table = text
            .parse()
            .map_err(|err: toml::de::Error| Issue::Toml(one_line(err.message())))?;
        only_known(&table, "", &["name", "project", "pool"])?;
        let name = self::text(&table, "", "name")?;
        let pools = list_of_tables(&table, "pool", "pool")?
            .into_iter()
            .enumerate()
            .map(|(index, body)| pool(body, index, agents))
            .collect::<Result<Vec<_>, _>>()?;
        for (index, pool) in pools.iter().enumerate() {
            let earlier = pools.iter().take(index);
            if earlier.into_iter().any(|other| other.name == pool.name) {
                return Err(Issue::key(
                    format!("pool[{index}].name"),
                    &Value::String(pool.name.clone()),
                    "a name no other pool has",
                ));
            }
        }
        let projects = list_of_tables(&table, "project", "project")?
            .into_iter()
            .enumerate()
            .map(|(index, body)| project(body, index, &pools))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            name,
            projects,
            pools,
        })
    }

    /// The file's text, which [`Machine::parse`] reads back as this machine.
    pub fn to_toml(&self) -> String {
        let quoted = |text: &str| Value::String(text.to_owned()).to_string();
        let list = |names: &[String]| {
            let items: Vec<String> = names.iter().map(|name| quoted(name)).collect();
            format!("[{}]", items.join(", "))
        };
        let mut out = format!("name = {}\n", quoted(&self.name));
        for project in &self.projects {
            out.push_str(&format!(
                "\n[[project]]\nurl = {}\npriority = {}\n",
                quoted(&project.url),
                project.priority
            ));
            if let Some(pools) = &project.pools {
                out.push_str(&format!("pools = {}\n", list(pools)));
            }
        }
        for pool in &self.pools {
            let PoolKind::Local = pool.kind;
            out.push_str(&format!(
                "\n[[pool]]\nname = {}\nkind = \"local\"\nagent = {}\nmodels = {}\nslots = {}\nbuilds = {}\n",
                quoted(&pool.name),
                quoted(&pool.agent),
                list(&pool.models),
                pool.slots,
                pool.builds
            ));
        }
        out
    }

    /// What `machine show` prints, one line for each project and pool.
    pub fn show_lines(&self) -> Vec<String> {
        let mut lines = vec![format!("machine {}", self.name)];
        for project in &self.projects {
            let pools = project
                .pools
                .as_ref()
                .map_or_else(String::new, |pools| format!(" pools {}", pools.join(", ")));
            lines.push(format!(
                "project {} priority {}{pools}",
                project.url, project.priority
            ));
        }
        for pool in &self.pools {
            let PoolKind::Local = pool.kind;
            let builds = if pool.builds { ", builds" } else { "" };
            lines.push(format!(
                "pool {} local, agent {}, models {}, {} slots{builds}",
                pool.name,
                pool.agent,
                pool.models.join(", "),
                pool.slots
            ));
        }
        lines
    }
}

/// One answer: `question` is written to `out`, a line is read from `input`, trimmed.
fn answer(input: &mut impl BufRead, out: &mut impl Write, question: &str) -> Result<String, Issue> {
    write!(out, "{question}: ")
        .and_then(|()| out.flush())
        .map_err(|err| Issue::Terminal(err.to_string()))?;
    let mut line = String::new();
    let read = input
        .read_line(&mut line)
        .map_err(|err| Issue::Terminal(err.to_string()))?;
    if read == 0 {
        return Err(Issue::Ended(question.to_owned()));
    }
    Ok(line.trim().to_owned())
}

/// A whole number typed as an answer, kept as written so the file's own rules refuse it.
fn number(key: &str, answer: &str) -> Result<i64, Issue> {
    answer.parse().map_err(|_| Issue::Key {
        key: key.to_owned(),
        value: format!("{answer:?}"),
        expected: "a whole number".to_owned(),
    })
}

/// Asks for a machine, writing the questions to `out` and reading the answers from
/// `input`: its name, then projects until an empty address, then pools until an empty
/// name. The answers go through the file's own rules, so the setup refuses what the file
/// would.
pub fn ask(
    input: &mut impl BufRead,
    out: &mut impl Write,
    agents: &[&str],
) -> Result<Machine, Issue> {
    let quoted = |text: &str| Value::String(text.to_owned()).to_string();
    let names = |text: &str| {
        let items: Vec<String> = text
            .split(',')
            .map(str::trim)
            .filter(|word| !word.is_empty())
            .map(quoted)
            .collect();
        format!("[{}]", items.join(", "))
    };
    let mut file = format!("name = {}\n", quoted(&answer(input, out, "machine name")?));
    loop {
        let url = answer(input, out, "project address (empty to finish)")?;
        if url.is_empty() {
            break;
        }
        let priority = number("priority", &answer(input, out, "priority, 1 to 100")?)?;
        let pools = answer(
            input,
            out,
            "pools it may use, comma separated (empty for all)",
        )?;
        file.push_str(&format!(
            "\n[[project]]\nurl = {}\npriority = {priority}\n",
            quoted(&url)
        ));
        if !pools.is_empty() {
            file.push_str(&format!("pools = {}\n", names(&pools)));
        }
    }
    loop {
        let name = answer(input, out, "pool name (empty to finish)")?;
        if name.is_empty() {
            break;
        }
        let kind = answer(input, out, "kind (local)")?;
        let agent = answer(input, out, "agent of agent.toml")?;
        let models = answer(input, out, "models, comma separated")?;
        let slots = number("slots", &answer(input, out, "slots")?)?;
        let builds = answer(input, out, "builds the project (y/n)")?;
        file.push_str(&format!(
            "\n[[pool]]\nname = {}\nkind = {}\nagent = {}\nmodels = {}\nslots = {slots}\nbuilds = {}\n",
            quoted(&name),
            quoted(&kind),
            quoted(&agent),
            names(&models),
            builds.eq_ignore_ascii_case("y") || builds.eq_ignore_ascii_case("yes"),
        ));
    }
    Machine::parse(&file, agents)
}

/// `minifactory machine setup`: asks on the terminal, writes `machine.toml`.
pub fn setup(force: bool) -> Result<Output> {
    let path = crate::overview::projects::path_of(FILE)?;
    if path.exists() && !force {
        return Err(Failure::new(
            format!("cannot write {}", path.display()),
            "the file exists",
            Some("edit it, or run minifactory machine setup --force to replace it".to_owned()),
        )
        .into());
    }
    let declared = crate::run::declared_agents("cannot set up the machine")?;
    let agents: Vec<&str> = declared.iter().map(String::as_str).collect();
    let machine = ask(
        &mut std::io::stdin().lock(),
        &mut std::io::stderr().lock(),
        &agents,
    )
    .map_err(|issue| Failure::new("cannot set up the machine", issue, None))?;
    write_file(&path, &machine.to_toml())?;
    Ok(Output::new(
        vec![format!("wrote {}", path.display())],
        json!({ "path": path.display().to_string(), "machine": machine }),
    ))
}

fn write_file(path: &Path, text: &str) -> Result<(), Failure> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| {
            Failure::new(format!("cannot create {}", parent.display()), err, None)
        })?;
    }
    std::fs::write(path, text)
        .map_err(|err| Failure::new(format!("cannot write {}", path.display()), err, None))
}

/// `minifactory machine show`: the declared machine, read and checked without a server.
pub fn show() -> Result<Output> {
    let path = crate::overview::projects::path_of(FILE)?;
    let what = format!("cannot use {}", path.display());
    let text = std::fs::read_to_string(&path).map_err(|err| {
        let fix = (err.kind() == std::io::ErrorKind::NotFound)
            .then(|| "write it with minifactory machine setup".to_owned());
        Failure::new(&what, err, fix)
    })?;
    let declared = crate::run::declared_agents(&what)?;
    let agents: Vec<&str> = declared.iter().map(String::as_str).collect();
    let machine = Machine::parse(&text, &agents).map_err(|issue| {
        Failure::new(&what, issue, Some(format!("fix it in {}", path.display())))
    })?;
    Ok(Output::new(
        machine.show_lines(),
        json!({ "machine": machine }),
    ))
}

#[cfg(test)]
mod tests;
