//! The agents of `agent.toml` by name (DEC-0103): a pool of `machine.toml` names the agent
//! it runs, so one command line is written once and serves several pools.

use std::collections::BTreeMap;

use super::{AgentConfig, ConfigIssue, toml_table};

/// The name of the agent the top-level form of `agent.toml` declares.
pub(super) const DEFAULT_AGENT: &str = "default";

/// Every agent `agent.toml` declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentFile {
    agents: BTreeMap<String, AgentConfig>,
}

impl AgentFile {
    /// Reads the file: the top-level keys, when there are any, are the agent `default`, and
    /// each `[agents.<name>]` table is the agent of that name. A fault names its full key.
    pub fn parse(text: &str) -> Result<Self, ConfigIssue> {
        let mut table = toml_table(text)?;
        let Some(named) = table.remove("agents") else {
            let only = AgentConfig::from_table(&table)?;
            return Ok(Self {
                agents: BTreeMap::from([(DEFAULT_AGENT.to_owned(), only)]),
            });
        };
        let toml::Value::Table(named) = named else {
            return Err(ConfigIssue::key(
                "agents",
                format!(
                    "must be a table of agents, as [agents.<name>], not a {}",
                    named.type_str()
                ),
            ));
        };
        let mut agents = BTreeMap::new();
        for (name, value) in &named {
            let toml::Value::Table(body) = value else {
                return Err(ConfigIssue::key(
                    &format!("agents.{name}"),
                    format!("must be a table, not a {}", value.type_str()),
                ));
            };
            let agent = AgentConfig::from_table(body).map_err(|issue| ConfigIssue {
                key: Some(match &issue.key {
                    Some(key) => format!("agents.{name}.{key}"),
                    None => format!("agents.{name}"),
                }),
                ..issue
            })?;
            agents.insert(name.clone(), agent);
        }
        if !table.is_empty() {
            let top = AgentConfig::from_table(&table)?;
            if agents.insert(DEFAULT_AGENT.to_owned(), top).is_some() {
                return Err(ConfigIssue::key(
                    "agents.default",
                    "is also the top-level form: keep one of the two",
                ));
            }
        }
        Ok(Self { agents })
    }

    /// The agent called `name`.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "`runner start` looks up the agent of each pool")
    )]
    pub fn get(&self, name: &str) -> Option<&AgentConfig> {
        self.agents.get(name)
    }

    /// The names of the agents, in order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.agents.keys().map(String::as_str)
    }

    /// The agent `run` uses, which is `default`.
    pub fn into_default(mut self) -> Result<AgentConfig, ConfigIssue> {
        self.agents.remove(DEFAULT_AGENT).ok_or_else(|| {
            ConfigIssue::key(
                "agents.default",
                "is missing: run uses the agent named default, so write the top-level form or [agents.default]",
            )
        })
    }
}
