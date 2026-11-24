//! `minifactory run`: launch one agent session for a role on a mission, and wait for it.

use std::process::Command;

use clap::ValueEnum;
use minifactory_model::{MissionId, Role};

use crate::actor::ROLE_VAR;

/// The agent configuration file, under `.minifactory/` at the root of the working tree.
pub const CONFIG: &str = "agent.toml";

/// The lane of a mission, which the prompt template may name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Lane {
    Light,
    Full,
}

/// What `.minifactory/agent.toml` holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentConfig {
    /// The program, then its arguments.
    pub command: Vec<String>,
    pub prompt: String,
}

/// Why the configuration cannot be used: the key at fault, or the line of a syntax error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigIssue {
    pub key: Option<String>,
    pub why: String,
}

impl AgentConfig {
    pub fn parse(_text: &str) -> Result<Self, ConfigIssue> {
        Err(ConfigIssue {
            key: None,
            why: String::new(),
        })
    }
}

/// The program to launch, its arguments and the one environment change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchPlan {
    pub program: String,
    pub args: Vec<String>,
    pub role: Role,
}

impl LaunchPlan {
    pub fn environment(&self) -> (&'static str, &'static str) {
        (ROLE_VAR, "")
    }

    pub fn set_environment(&self, _command: &mut Command) {}

    pub fn command(&self) -> Command {
        Command::new(&self.program)
    }
}

pub fn plan(
    _config: &AgentConfig,
    _mission: MissionId,
    role: Role,
    _lane: Option<Lane>,
) -> Result<LaunchPlan, ConfigIssue> {
    Ok(LaunchPlan {
        program: String::new(),
        args: Vec::new(),
        role,
    })
}

#[cfg(test)]
mod tests;
