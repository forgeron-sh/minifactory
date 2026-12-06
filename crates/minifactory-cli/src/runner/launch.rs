//! The command a runner launches for one claimed job: the named agent's command and
//! prompt, filled with what the job carries, and the environment that makes the process
//! the job's session and nothing more.

use std::path::Path;
use std::process::{Command, Stdio};

use minifactory_model::settings::Effort;
use minifactory_model::{Role, SessionId};

use crate::actor::ROLE_VAR;
use crate::run::{AgentConfig, SESSION_VAR};
use minifactory_cli::connection::TOKEN_VARIABLE;

/// What every session is told: where its work is. The mission, the milestones and the
/// method are files of the workspace, so nothing else needs to be said (DEC-0115).
pub const PROMPT: &str = "Read .minifactory/README.md and follow it.";

/// What the template of an agent may name.
pub struct Fill<'a> {
    /// A mission's identifier, or `project` for the triage session.
    pub mission: &'a str,
    pub role: Role,
    pub difficulty: &'a str,
    pub model: &'a str,
    pub effort: &'a str,
    pub agent_session: &'a str,
}

/// How `{effort}` reads in a command, in the words of Settings.
pub const fn effort_word(effort: Effort) -> &'static str {
    match effort {
        Effort::Low => "low",
        Effort::Medium => "medium",
        Effort::High => "high",
        Effort::Max => "max",
    }
}

fn expand(template: &str, fill: &Fill<'_>) -> String {
    template
        .replace("{mission}", fill.mission)
        .replace("{role}", &fill.role.to_string())
        .replace("{difficulty}", fill.difficulty)
        .replace("{model}", fill.model)
        .replace("{effort}", fill.effort)
        .replace("{agent_session}", fill.agent_session)
}

/// The command of `agent` for a job, the prompt as its last argument. The prompt is the
/// same for every agent: `agent.toml`'s own template is no longer read here. The environment of
/// the runner is passed on, except that the token is the job's: the human's stored token
/// is never in a session's reach, and the role marker is the job's role.
pub fn command(
    agent: &AgentConfig,
    fill: &Fill<'_>,
    token: &str,
    session: SessionId,
    workdir: &Path,
) -> Option<Command> {
    let (program, arguments) = agent.command.split_first()?;
    let mut command = Command::new(expand(program, fill));
    command
        .args(arguments.iter().map(|argument| expand(argument, fill)))
        .arg(PROMPT)
        .current_dir(workdir)
        .env(TOKEN_VARIABLE, token)
        .env(ROLE_VAR, fill.role.to_string())
        .env(SESSION_VAR, session.to_string())
        .stdin(Stdio::null());
    Some(command)
}
