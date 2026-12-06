//! `machine.toml` (DEC-0103): the machine's name, the projects it serves with a priority
//! each, and its pools of runners. Only the file is handled here: the process that claims
//! jobs from it comes with `runner start`.
//!
//! The file sits beside `agent.toml` in the user's configuration directory (DEC-0013),
//! never in a repository, and holds no secret.

use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::Path;

use anyhow::Result;
use minifactory_model::usage::Billing;
use minifactory_model::{Catalog, ModelResolution};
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

/// What a pool's sessions run in (DEC-0111). A `cloud` pool would be isolated by nature and
/// takes none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Isolation {
    Worktree,
    Container,
}

impl Isolation {
    const fn word(self) -> &'static str {
        match self {
            Self::Worktree => "worktree",
            Self::Container => "container",
        }
    }
}

/// One way of being allowed to use a provider (DEC-0111). It holds no secret.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Account {
    pub name: String,
    pub provider: String,
    pub billing: Billing,
    /// Sessions at once the account tolerates across all its pools; none when unlimited.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slots: Option<u32>,
    /// Made up for a pool that names none, because the file declares no account.
    pub implicit: bool,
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
    /// A name of `accounts`.
    pub account: String,
    pub models: Vec<String>,
    pub slots: u32,
    pub isolation: Isolation,
    pub builds: bool,
    /// Free words a job may require; the factory does not interpret them.
    pub tags: Vec<String>,
}

/// What `machine.toml` holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Machine {
    pub name: String,
    #[serde(rename = "project")]
    pub projects: Vec<MachineProject>,
    #[serde(rename = "account")]
    pub accounts: Vec<Account>,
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

fn pool(
    table: &Table,
    index: usize,
    agents: &[&str],
    accounts: &[Account],
    declared: bool,
) -> Result<Pool, Issue> {
    let path = format!("pool[{index}].");
    only_known(
        table,
        &path,
        &[
            "name",
            "kind",
            "agent",
            "account",
            "models",
            "slots",
            "isolation",
            "builds",
            "tags",
        ],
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
    let account = match (table.get("account"), declared) {
        (None, false) => name.clone(),
        (None, true) => {
            return Err(Issue::missing(
                format!("{path}account"),
                format!("one of the accounts declared: {}", account_names(accounts)),
            ));
        }
        (Some(Value::String(named)), true) if accounts.iter().any(|a| &a.name == named) => {
            named.clone()
        }
        (Some(other), _) => {
            let expected = if declared {
                format!("one of the accounts declared: {}", account_names(accounts))
            } else {
                "an account declared by [[account]], and the file declares none".to_owned()
            };
            return Err(Issue::key(format!("{path}account"), other, expected));
        }
    };
    let isolation = match table.get("isolation") {
        None => Isolation::Worktree,
        Some(Value::String(word)) if word == "worktree" => Isolation::Worktree,
        Some(Value::String(word)) if word == "container" => Isolation::Container,
        Some(other) => {
            return Err(Issue::key(
                format!("{path}isolation"),
                other,
                "worktree or container",
            ));
        }
    };
    let tags = names_of(table, "tags", &path)?.unwrap_or_default();
    Ok(Pool {
        name,
        kind,
        agent,
        account,
        models,
        slots,
        isolation,
        builds,
        tags,
    })
}

fn account_names(accounts: &[Account]) -> String {
    accounts
        .iter()
        .map(|account| account.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn account(table: &Table, index: usize) -> Result<Account, Issue> {
    let path = format!("account[{index}].");
    only_known(table, &path, &["name", "provider", "billing", "slots"])?;
    let name = text(table, &path, "name")?;
    let provider = text(table, &path, "provider")?;
    let billing = match table.get("billing") {
        None => return Err(Issue::missing(format!("{path}billing"), billing_form())),
        Some(Value::String(word)) if word == "subscription" => Billing::Subscription,
        Some(Value::String(word)) if word == "metered" => Billing::Metered,
        Some(other) => return Err(Issue::key(format!("{path}billing"), other, billing_form())),
    };
    let slots = match table.get("slots") {
        None => None,
        Some(other) => match other {
            Value::Integer(count) if (1..=MAX_SLOTS).contains(count) => Some(
                u32::try_from(*count)
                    .map_err(|_| Issue::key(format!("{path}slots"), other, slots_form()))?,
            ),
            _ => return Err(Issue::key(format!("{path}slots"), other, slots_form())),
        },
    };
    Ok(Account {
        name,
        provider,
        billing,
        slots,
        implicit: false,
    })
}

fn billing_form() -> &'static str {
    "subscription or metered"
}

const fn billing_word(billing: Billing) -> &'static str {
    match billing {
        Billing::Subscription => "subscription",
        Billing::Metered => "metered",
    }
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
        only_known(&table, "", &["name", "project", "account", "pool"])?;
        let name = self::text(&table, "", "name")?;
        let mut accounts = match table.get("account") {
            None => Vec::new(),
            Some(_) => list_of_tables(&table, "account", "account")?
                .into_iter()
                .enumerate()
                .map(|(index, body)| account(body, index))
                .collect::<Result<Vec<_>, _>>()?,
        };
        for (index, account) in accounts.iter().enumerate() {
            if accounts.iter().take(index).any(|o| o.name == account.name) {
                return Err(Issue::key(
                    format!("account[{index}].name"),
                    &Value::String(account.name.clone()),
                    "a name no other account has",
                ));
            }
        }
        let declared = !accounts.is_empty();
        let mut pools = list_of_tables(&table, "pool", "pool")?
            .into_iter()
            .enumerate()
            .map(|(index, body)| pool(body, index, agents, &accounts, declared))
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
        if !declared {
            // A subscription is never guessed, so each pool pays as metered use.
            accounts = pools
                .iter_mut()
                .map(|pool| Account {
                    name: pool.name.clone(),
                    provider: "unknown".to_owned(),
                    billing: Billing::Metered,
                    slots: None,
                    implicit: true,
                })
                .collect();
        }
        let projects = list_of_tables(&table, "project", "project")?
            .into_iter()
            .enumerate()
            .map(|(index, body)| project(body, index, &pools))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            name,
            projects,
            accounts,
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
        for account in self.accounts.iter().filter(|account| !account.implicit) {
            out.push_str(&format!(
                "\n[[account]]\nname = {}\nprovider = {}\nbilling = \"{}\"\n",
                quoted(&account.name),
                quoted(&account.provider),
                billing_word(account.billing)
            ));
            if let Some(slots) = account.slots {
                out.push_str(&format!("slots = {slots}\n"));
            }
        }
        let declared = self.accounts.iter().any(|account| !account.implicit);
        for pool in &self.pools {
            let PoolKind::Local = pool.kind;
            out.push_str(&format!(
                "\n[[pool]]\nname = {}\nkind = \"local\"\nagent = {}\n",
                quoted(&pool.name),
                quoted(&pool.agent),
            ));
            if declared {
                out.push_str(&format!("account = {}\n", quoted(&pool.account)));
            }
            out.push_str(&format!(
                "models = {}\nslots = {}\nisolation = \"{}\"\nbuilds = {}\n",
                list(&pool.models),
                pool.slots,
                pool.isolation.word(),
                pool.builds
            ));
            if !pool.tags.is_empty() {
                out.push_str(&format!("tags = {}\n", list(&pool.tags)));
            }
        }
        out
    }

    /// What `machine show` prints, one line for each project, account and pool, then a
    /// warning for each model the catalog does not know. `used` is the sessions running on
    /// each account, by name: a machine file alone cannot tell, so callers without a runner
    /// pass none.
    pub fn show_lines(
        &self,
        catalog: &Catalog,
        used: &BTreeMap<String, u32>,
        busy: Option<&BTreeMap<String, u32>>,
    ) -> Vec<String> {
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
        if self.accounts.iter().all(|account| account.implicit) {
            lines.push(
                "no [[account]] declared: each pool has an account of its own, metered".to_owned(),
            );
        }
        for account in &self.accounts {
            let running = used.get(&account.name).copied().unwrap_or(0);
            let limit = account.slots.map_or_else(
                || "no slot limit".to_owned(),
                |slots| {
                    format!(
                        "{slots} slots, {running} used, {} free",
                        slots.saturating_sub(running)
                    )
                },
            );
            lines.push(format!(
                "account {} {}, {}, {limit}",
                account.name,
                account.provider,
                billing_word(account.billing)
            ));
        }
        for pool in &self.pools {
            let PoolKind::Local = pool.kind;
            let builds = if pool.builds { ", builds" } else { "" };
            let tags = if pool.tags.is_empty() {
                String::new()
            } else {
                format!(", tags {}", pool.tags.join(", "))
            };
            let slots = busy.map_or_else(
                || format!("{} slots", pool.slots),
                |busy| {
                    let held = busy.get(&pool.name).copied().unwrap_or(0);
                    format!(
                        "{} slots, {held} busy, {} free",
                        pool.slots,
                        pool.slots.saturating_sub(held)
                    )
                },
            );
            lines.push(format!(
                "pool {} local, agent {}, account {}, models {}, {slots}, isolation {}{builds}{tags}",
                pool.name,
                pool.agent,
                pool.account,
                pool.models.join(", "),
                pool.isolation.word()
            ));
        }
        for pool in &self.pools {
            for model in &pool.models {
                if let ModelResolution::Unknown { warning } = catalog.resolve(model) {
                    lines.push(format!("warning pool {}: {warning}", pool.name));
                }
            }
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
    let mut accounts = false;
    loop {
        let name = answer(input, out, "account name (empty to finish)")?;
        if name.is_empty() {
            break;
        }
        accounts = true;
        let provider = answer(input, out, "provider")?;
        let billing = answer(input, out, "billing (subscription or metered)")?;
        let slots = answer(input, out, "slots across its pools (empty for no limit)")?;
        file.push_str(&format!(
            "\n[[account]]\nname = {}\nprovider = {}\nbilling = {}\n",
            quoted(&name),
            quoted(&provider),
            quoted(&billing)
        ));
        if !slots.is_empty() {
            file.push_str(&format!("slots = {}\n", number("account slots", &slots)?));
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
        let account = if accounts {
            answer(input, out, "account")?
        } else {
            String::new()
        };
        let isolation = answer(
            input,
            out,
            "isolation (worktree or container, empty for worktree)",
        )?;
        let tags = answer(input, out, "tags, comma separated (empty for none)")?;
        file.push_str(&format!(
            "\n[[pool]]\nname = {}\nkind = {}\nagent = {}\nmodels = {}\nslots = {slots}\nbuilds = {}\n",
            quoted(&name),
            quoted(&kind),
            quoted(&agent),
            names(&models),
            builds.eq_ignore_ascii_case("y") || builds.eq_ignore_ascii_case("yes"),
        ));
        if accounts {
            file.push_str(&format!("account = {}\n", quoted(&account)));
        }
        if !isolation.is_empty() {
            file.push_str(&format!("isolation = {}\n", quoted(&isolation)));
        }
        if !tags.is_empty() {
            file.push_str(&format!("tags = {}\n", names(&tags)));
        }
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

/// The machine `machine.toml` declares, read and checked against the agents of
/// `agent.toml`.
pub fn load(what: &str) -> Result<Machine, Failure> {
    let path = crate::overview::projects::path_of(FILE)?;
    let text = std::fs::read_to_string(&path).map_err(|err| {
        let fix = (err.kind() == std::io::ErrorKind::NotFound)
            .then(|| "write it with minifactory machine setup".to_owned());
        Failure::new(what, format!("cannot read {}: {err}", path.display()), fix)
    })?;
    let declared = crate::run::declared_agents(what)?;
    let agents: Vec<&str> = declared.iter().map(String::as_str).collect();
    Machine::parse(&text, &agents).map_err(|issue| {
        Failure::new(
            what,
            format!("{}: {issue}", path.display()),
            Some(format!("fix it in {}", path.display())),
        )
    })
}

/// The sessions leased on each pool of `machine` now, summed over the servers it serves.
/// A server that cannot be reached is a warning: the others still count.
pub fn busy_pools(machine: &Machine, warnings: &mut Vec<String>) -> BTreeMap<String, u32> {
    let mut busy: BTreeMap<String, u32> = BTreeMap::new();
    for project in &machine.projects {
        let asked = minifactory_cli::connection::ProjectUrl::parse(&project.url)
            .map_err(|err| err.to_string())
            .and_then(|url| {
                let token = minifactory_cli::connection::token_for(&url.server)
                    .map_err(|e| e.to_string())?;
                minifactory_cli::client::Client::new(&url.server, &url.project, &token)
                    .map_err(|err| err.to_string())
            })
            .and_then(|client| client.machines().map_err(|err| err.to_string()));
        match asked {
            Ok(pools) => {
                for known in pools {
                    if machine
                        .pools
                        .iter()
                        .any(|pool| pool.name == known.pool.name)
                    {
                        *busy.entry(known.pool.name).or_default() += known.busy;
                    }
                }
            }
            Err(why) => warnings.push(format!(
                "cannot read the busy slots from {}: {why}",
                project.url
            )),
        }
    }
    busy
}

/// `minifactory machine show`: the declared machine, read and checked, with the busy and
/// free slots of each pool as its servers tell them.
pub fn show() -> Result<Output> {
    let machine = load("cannot show the machine")?;
    let catalog =
        Catalog::bundled().map_err(|err| Failure::new("cannot show the machine", err, None))?;
    let mut warnings = Vec::new();
    let busy = busy_pools(&machine, &mut warnings);
    let mut used: BTreeMap<String, u32> = BTreeMap::new();
    for pool in &machine.pools {
        *used.entry(pool.account.clone()).or_default() +=
            busy.get(&pool.name).copied().unwrap_or(0);
    }
    let mut output = Output::new(
        machine.show_lines(&catalog, &used, Some(&busy)),
        json!({ "machine": machine, "busy": busy }),
    );
    for warning in warnings {
        output.warn(warning);
    }
    Ok(output)
}

#[cfg(test)]
mod tests;
