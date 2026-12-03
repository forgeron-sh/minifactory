//! The single-session launcher behind `minifactory run` and `orchestrate`: one agent session for a
//! role on a mission, waited for. Its command form is internal (`run <MIS-ID> --launch <ROLE>`).
//! No vendor is decided: the program comes from `agent.toml` in the user's configuration
//! directory (DEC-0013), which no repository holds and no session's working tree reaches.

use std::ffi::OsStr;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::Result;
use minifactory_model::session::AgentSessionId;
use minifactory_model::{
    Difficulty, Drive, DriveId, Ending, EntityKind, HumanForm, Lane, MAX_FIX_ROUNDS, Mission,
    MissionId, MissionSnapshot, MissionState, ModelName, Question, QuestionId, QuestionState, Role,
    Session, SessionEnd, SessionEvent, SessionId, SessionState, Timestamp,
};
use minifactory_store::layout::LOCAL_DIR;
use minifactory_store::{Head, LogKept, Record, Store, StoreError};
use serde_json::json;

use crate::actor::{Actor, ROLE_VAR, require_human};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::{Output, warn_now};
use crate::session::{
    Ended, Relay, SessionError, Watch, exit_code, ignored_signals, spawn_and_wait_with,
};
use crate::shown;
use crate::write::Fault;

/// The variable that gives the agent its session's identifier, beside the role marker.
pub const SESSION_VAR: &str = "MINIFACTORY_SESSION";

/// The variable that gives the agent the questions its role's previous session waited
/// on, now answered (DEC-0017): identifiers only, so no answer text is read from it.
pub const ANSWERS_VAR: &str = "MINIFACTORY_ANSWERS";

/// `run`'s exit code when the session timed out, as `timeout(1)`'s.
const TIMED_OUT: u8 = 124;

/// How long `run` waits for its last pushes once the agent stopped: long enough for a
/// push that works, short enough that a human is not left waiting on a dead network.
/// `minifactory sync` sends what is left.
const LAST_PUSH: Duration = Duration::from_secs(10);

/// The agent configuration file, under `minifactory` in the user's configuration directory.
pub const CONFIG: &str = "agent.toml";

/// What a configuration looks like, for the fix of a failure.
const CONFIG_FORMAT: &str = "write command = [\"<program>\", \"<argument>\", …] and prompt = \"<text using {mission}, {role}, {lane}, {difficulty}, {model} and {agent_session}>\", optionally a [models] table with author, reviewer and fixer, each a model name or a table of low, medium and high, and steward, a model name";

/// What `[models]` of `agent.toml` holds (DEC-0029).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Models {
    author: Option<ModelEntry>,
    reviewer: Option<ModelEntry>,
    fixer: Option<ModelEntry>,
    /// A model name only: the steward has no mission, so no difficulty to choose by.
    steward: Option<ModelName>,
}

/// One model for every difficulty, or one for each.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ModelEntry {
    Any(ModelName),
    ByDifficulty {
        low: ModelName,
        medium: ModelName,
        high: ModelName,
    },
}

impl ModelEntry {
    fn parse(key: &str, value: &toml::Value) -> Result<Self, ConfigIssue> {
        let name = |key: &str, value: &toml::Value| match value {
            toml::Value::String(text) => text
                .parse::<ModelName>()
                .map_err(|err| ConfigIssue::key(key, format!("is not a model name: {err}"))),
            other => Err(ConfigIssue::key(
                key,
                format!("must be a model name, not a {}", other.type_str()),
            )),
        };
        let table = match value {
            toml::Value::Table(table) => table,
            toml::Value::String(_) => return name(key, value).map(ModelEntry::Any),
            other => {
                return Err(ConfigIssue::key(
                    key,
                    format!(
                        "must be a model name, or a table with low, medium and high, not a {}",
                        other.type_str()
                    ),
                ));
            }
        };
        if let Some(other) = table
            .keys()
            .find(|word| !matches!(word.as_str(), "low" | "medium" | "high"))
        {
            return Err(ConfigIssue::key(
                &format!("{key}.{other}"),
                "is unknown: only low, medium and high are read",
            ));
        }
        let level = |word: &str| match table.get(word) {
            Some(value) => name(&format!("{key}.{word}"), value),
            None => Err(ConfigIssue::key(
                key,
                format!("is missing {word}: a table gives low, medium and high"),
            )),
        };
        Ok(ModelEntry::ByDifficulty {
            low: level("low")?,
            medium: level("medium")?,
            high: level("high")?,
        })
    }
}

/// The `[models]` entry of the steward: one model name. A table by difficulty is refused,
/// since the steward works on no mission and has none.
fn steward_model(key: &str, value: &toml::Value) -> Result<ModelName, ConfigIssue> {
    match value {
        toml::Value::String(text) => text
            .parse::<ModelName>()
            .map_err(|err| ConfigIssue::key(key, format!("is not a model name: {err}"))),
        toml::Value::Table(_) => Err(ConfigIssue::key(
            key,
            "is a table, and the steward has no mission, hence no difficulty to choose a model by: give one model name",
        )),
        other => Err(ConfigIssue::key(
            key,
            format!("must be a model name, not a {}", other.type_str()),
        )),
    }
}

impl Models {
    fn parse(table: &toml::Table) -> Result<Self, ConfigIssue> {
        let mut models = Models::default();
        for (role, value) in table {
            let key = format!("models.{role}");
            if role == "steward" {
                models.steward = Some(steward_model(&key, value)?);
                continue;
            }
            let slot = match role.as_str() {
                "author" => &mut models.author,
                "reviewer" => &mut models.reviewer,
                "fixer" => &mut models.fixer,
                "coder" => {
                    return Err(ConfigIssue::key(
                        &key,
                        "is refused: the coder runs on the mission's model",
                    ));
                }
                _ => {
                    return Err(ConfigIssue::key(
                        &key,
                        "is unknown: only author, reviewer, fixer and steward are read",
                    ));
                }
            };
            *slot = Some(ModelEntry::parse(&key, value)?);
        }
        Ok(models)
    }

    /// The entry of a role; the coder's model is the mission's, so it has none.
    const fn entry(&self, role: Role) -> Option<&ModelEntry> {
        match role {
            Role::Author => self.author.as_ref(),
            Role::Reviewer => self.reviewer.as_ref(),
            Role::Fixer => self.fixer.as_ref(),
            Role::Coder | Role::Steward | Role::Human(HumanForm::Terminal) => None,
        }
    }
}

/// What `agent.toml` holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentConfig {
    /// The model of the roles whose model is not the mission's.
    pub models: Models,
    /// The program, then its arguments; never empty.
    pub command: Vec<String>,
    /// The program and arguments that resume an agent session, when the agent can
    /// (DEC-0045): like `command`, with `{agent_session}` naming the session to resume.
    pub resume: Option<Vec<String>>,
    /// The template of the prompt, given to the program as its last argument.
    pub prompt: String,
    /// How often a running session writes its heartbeat.
    pub heartbeat_seconds: NonZeroU64,
}

/// The heartbeat interval when `agent.toml` names none (DEC-0016).
pub const DEFAULT_HEARTBEAT: NonZeroU64 = match NonZeroU64::new(300) {
    Some(seconds) => seconds,
    None => NonZeroU64::MIN,
};

/// Why the configuration cannot be used: the key at fault, or the line of a syntax error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigIssue {
    pub key: Option<String>,
    pub why: String,
    /// The fix when it is not in the file, such as a lane to give.
    pub fix: Option<String>,
}

impl ConfigIssue {
    fn key(key: &str, why: impl Into<String>) -> Self {
        Self {
            key: Some(key.to_owned()),
            why: why.into(),
            fix: None,
        }
    }
}

/// The line a byte offset of `text` is on, counted from 1.
fn line_of(text: &str, offset: usize) -> usize {
    text.char_indices()
        .take_while(|(index, _)| *index < offset)
        .filter(|(_, c)| *c == '\n')
        .count()
        .saturating_add(1)
}

/// The value of `key` as a program followed by its arguments: `command` and `resume`
/// are held to the same rules, and a failure names the key.
fn program_list(key: &str, value: &toml::Value) -> Result<Vec<String>, ConfigIssue> {
    let list = match value {
        toml::Value::Array(items) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned))
            .collect::<Option<Vec<String>>>()
            .ok_or_else(|| ConfigIssue::key(key, "must hold only strings, the program first"))?,
        other => {
            return Err(ConfigIssue::key(
                key,
                format!(
                    "must be a list of strings, the program first, not a {}",
                    other.type_str()
                ),
            ));
        }
    };
    if list.first().is_none_or(|program| program.trim().is_empty()) {
        return Err(ConfigIssue::key(
            key,
            "must start with the program to launch",
        ));
    }
    Ok(list)
}

impl AgentConfig {
    /// Reads the configuration. Each key is checked by hand rather than through serde,
    /// so a failure names the key at fault, not only the line.
    pub fn parse(text: &str) -> Result<Self, ConfigIssue> {
        let table: toml::Table = text.parse().map_err(|err: toml::de::Error| {
            let line = err.span().map_or_else(String::new, |span| {
                format!("line {}: ", line_of(text, span.start))
            });
            ConfigIssue {
                key: None,
                why: format!("{line}{}", err.message()),
                fix: None,
            }
        })?;
        if let Some(unknown) = table.keys().find(|key| {
            !matches!(
                key.as_str(),
                "command" | "resume" | "prompt" | "heartbeat_seconds" | "models"
            )
        }) {
            return Err(ConfigIssue::key(
                unknown,
                "is unknown: only command, resume, prompt, heartbeat_seconds and models are read",
            ));
        }
        let command = match table.get("command") {
            None => return Err(ConfigIssue::key("command", "is missing")),
            Some(value) => program_list("command", value)?,
        };
        let resume = table
            .get("resume")
            .map(|value| program_list("resume", value))
            .transpose()?;
        let prompt = match table.get("prompt") {
            None => return Err(ConfigIssue::key("prompt", "is missing")),
            Some(toml::Value::String(prompt)) => prompt.clone(),
            Some(other) => {
                return Err(ConfigIssue::key(
                    "prompt",
                    format!("must be a string, not a {}", other.type_str()),
                ));
            }
        };
        if prompt.trim().is_empty() {
            return Err(ConfigIssue::key("prompt", "is empty"));
        }
        let heartbeat_seconds = match table.get("heartbeat_seconds") {
            None => DEFAULT_HEARTBEAT,
            Some(toml::Value::Integer(seconds)) => u64::try_from(*seconds)
                .ok()
                .and_then(NonZeroU64::new)
                .ok_or_else(|| {
                    ConfigIssue::key(
                        "heartbeat_seconds",
                        format!("must be a positive number of seconds, not {seconds}"),
                    )
                })?,
            Some(other) => {
                return Err(ConfigIssue::key(
                    "heartbeat_seconds",
                    format!(
                        "must be a positive whole number of seconds, not a {}",
                        other.type_str()
                    ),
                ));
            }
        };
        let models = match table.get("models") {
            None => Models::default(),
            Some(toml::Value::Table(models)) => Models::parse(models)?,
            Some(other) => {
                return Err(ConfigIssue::key(
                    "models",
                    format!("must be a table, not a {}", other.type_str()),
                ));
            }
        };
        Ok(Self {
            models,
            command,
            resume,
            prompt,
            heartbeat_seconds,
        })
    }
}

/// The placeholders a prompt or an argument of `command` may use.
const PLACEHOLDERS: &str = "{mission}, {role}, {lane}, {difficulty}, {model} or {agent_session}";

/// The value of `{model}` for `role` on `mission`: the mission's own for the coder and
/// for the fixer of the rounds before the last, the `[models]` entry of the role for the
/// others (DEC-0029). The failure says why.
fn model_of(models: &Models, mission: &MissionSnapshot, role: Role) -> Result<String, String> {
    let own = || {
        mission
            .mission
            .model
            .as_ref()
            .map(ToString::to_string)
            .ok_or_else(|| "the mission has no model".to_owned())
    };
    match role {
        Role::Coder => own(),
        Role::Fixer if mission.round < MAX_FIX_ROUNDS => own(),
        Role::Fixer | Role::Author | Role::Reviewer => match models.entry(role) {
            None => Err(format!("agent.toml has no [models] entry for the {role}")),
            Some(ModelEntry::Any(name)) => Ok(name.to_string()),
            Some(ModelEntry::ByDifficulty { low, medium, high }) => {
                match mission.mission.difficulty {
                    Some(Difficulty::Low) => Ok(low.to_string()),
                    Some(Difficulty::Medium) => Ok(medium.to_string()),
                    Some(Difficulty::High) => Ok(high.to_string()),
                    None => Err(format!(
                        "the [models] entry of the {role} depends on the difficulty, and the mission has none"
                    )),
                }
            }
        },
        Role::Steward => Err("the steward has no mission, hence no model of one".to_owned()),
        Role::Human(HumanForm::Terminal) => Err(format!("the {role} is not an agent role")),
    }
}

/// What a prompt is about: a mission, with the lane `--lane` gave, or the project, which
/// is the steward's (DEC-0051) and has neither lane nor difficulty.
#[derive(Clone, Copy)]
enum Subject<'a> {
    Mission(&'a MissionSnapshot, Option<Lane>),
    Project,
}

/// The value of `{model}` for the steward: its `[models]` entry.
fn steward_model_of(models: &Models, role: Role) -> Result<String, String> {
    match role {
        Role::Steward => models
            .steward
            .as_ref()
            .map(ToString::to_string)
            .ok_or_else(|| "agent.toml has no [models] entry for the steward".to_owned()),
        Role::Author | Role::Coder | Role::Reviewer | Role::Fixer | Role::Human(_) => {
            Err(format!("the project has no {role} to give a model to"))
        }
    }
}

/// A template with each placeholder replaced, read from `key` of the configuration. A
/// `{word}` that is no known placeholder is refused, since it is most likely a typo;
/// other braces stay as they are.
fn render(
    template: &str,
    key: &str,
    models: &Models,
    subject: Subject<'_>,
    role: Role,
    agent_session: &AgentSessionId,
) -> Result<String, ConfigIssue> {
    let mut rendered = String::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let (before, from_open) = rest.split_at(open);
        rendered.push_str(before);
        let name = from_open.get(1..).and_then(|after| {
            let close = after.find('}')?;
            let name = after.get(..close)?;
            (!name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
                .then_some(name)
        });
        let Some(name) = name else {
            rendered.push('{');
            rest = from_open.get(1..).unwrap_or_default();
            continue;
        };
        let value = match name {
            "mission" => match subject {
                Subject::Mission(mission, _) => mission.mission.id.to_string(),
                // The word the CLI prints for what has no mission.
                Subject::Project => "project".to_owned(),
            },
            "role" => role.as_str().to_owned(),
            "agent_session" => agent_session.to_string(),
            "lane" => match subject {
                Subject::Mission(mission, lane) => match mission.mission.lane.or(lane) {
                    Some(lane) => lane.as_str().to_owned(),
                    None => {
                        return Err(ConfigIssue {
                            // No command: `--step` would meet the same issue again.
                            fix: Some(
                                "remove {lane} from the prompt of agent.toml, or create the mission again with a lane in its plan"
                                    .to_owned(),
                            ),
                            ..ConfigIssue::key(
                                key,
                                "uses {lane}, and the mission has none and no --lane was given",
                            )
                        });
                    }
                },
                Subject::Project => {
                    return Err(ConfigIssue::key(
                        key,
                        "uses {lane}, and the steward has no mission",
                    ));
                }
            },
            "difficulty" => match subject {
                Subject::Mission(mission, _) => match mission.mission.difficulty {
                    Some(difficulty) => difficulty.as_str().to_owned(),
                    None => {
                        return Err(ConfigIssue::key(
                            key,
                            "uses {difficulty}, and the mission has no difficulty",
                        ));
                    }
                },
                Subject::Project => {
                    return Err(ConfigIssue::key(
                        key,
                        "uses {difficulty}, and the steward has no mission, hence no difficulty",
                    ));
                }
            },
            "model" => match subject {
                Subject::Mission(mission, _) => model_of(models, mission, role),
                Subject::Project => steward_model_of(models, role),
            }
            .map_err(|why| ConfigIssue::key(key, format!("uses {{model}}, and {why}")))?,
            unknown => {
                return Err(ConfigIssue::key(
                    key,
                    format!("uses {{{unknown}}}, which is not {PLACEHOLDERS}"),
                ));
            }
        };
        rendered.push_str(&value);
        rest = from_open
            .get(name.len().saturating_add(2)..)
            .unwrap_or_default();
    }
    rendered.push_str(rest);
    Ok(rendered)
}

/// How a session starts: fresh, under the agent session id `run` made, or resuming the
/// earlier agent session whose id it keeps (DEC-0045).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launching {
    Fresh(AgentSessionId),
    Resume(AgentSessionId),
}

impl Launching {
    /// The agent session id the session records as its own: a resumed session keeps
    /// the id it resumes.
    pub const fn agent_session(&self) -> &AgentSessionId {
        match self {
            Launching::Fresh(id) | Launching::Resume(id) => id,
        }
    }

    /// The id the session resumed, when it did.
    pub const fn resumed(&self) -> Option<&AgentSessionId> {
        match self {
            Launching::Fresh(_) => None,
            Launching::Resume(id) => Some(id),
        }
    }
}

/// The agent session `role` resumes on `mission`, when DEC-0045's conditions all hold.
pub fn resumable(
    config: &AgentConfig,
    mission: &MissionSnapshot,
    role: Role,
    sessions: &[Session],
    host: &str,
) -> Option<AgentSessionId> {
    config.resume.as_ref()?;
    // Fix rounds 1 and 2 are launched as the fixer (see `turn`) and are the coder's by
    // FLOW.md; the fixer of the last round, the author and the reviewer start fresh.
    // Every other pairing of turn and role gets false, the safe answer: a fresh launch.
    let pair = (turn(mission), role);
    let called = matches!(pair, (Turn::Milestones, Role::Coder))
        || (matches!(pair, (Turn::Agent(Role::Coder), Role::Coder)) && mission.merge_fix.is_some())
        || (matches!(pair, (Turn::Agent(Role::Fixer), Role::Fixer))
            && mission.round < MAX_FIX_ROUNDS);
    if !called {
        return None;
    }
    // The latest session of the coder's lineage that recorded an agent session id: after
    // a fallback it is the fallback's, which holds the work of the round it ran.
    let last = sessions
        .iter()
        .filter(|session| {
            session.mission == Some(mission.mission.id)
                && session.agent_session.is_some()
                && in_lineage(session, mission.round)
        })
        .max_by_key(|session| (session.started_at, session.id))?;
    if last.host != host {
        return None;
    }
    last.agent_session.clone()
}

/// Whether `session` is of the coder's lineage: the coder, or a fixer of round 1 or 2.
/// A fixer session that recorded its round is counted by it: the fixer of the last round
/// starts fresh and holds none of the earlier work. One that did not (recorded before the
/// round was) is guessed: at the last round, a fixer session that resumed nothing is taken
/// for that round's fixer, so a fresh fallback of an earlier round is lost with it and the
/// session before is resumed instead (NB-0222).
fn in_lineage(session: &Session, round: u8) -> bool {
    match session.role {
        Role::Coder => true,
        Role::Fixer => match session.round {
            Some(recorded) => recorded < MAX_FIX_ROUNDS,
            None => round < MAX_FIX_ROUNDS || session.resumed.is_some(),
        },
        Role::Author | Role::Reviewer | Role::Steward | Role::Human(_) => false,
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
    /// The one change to the inherited environment: the role marker, set to the exact
    /// role word (NB-0035), whatever the caller's value was.
    pub fn environment(&self) -> (&'static str, &'static str) {
        (ROLE_VAR, self.role.as_str())
    }

    /// Replaces whatever role marker `command` would pass on by this plan's.
    pub fn set_environment(&self, command: &mut Command) {
        let (name, value) = self.environment();
        command.env(name, value);
    }

    /// The command, ready to spawn and not spawned.
    pub fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command.args(&self.args);
        self.set_environment(&mut command);
        command
    }
}

/// Turns the configuration, the mission and the role into what to launch. Spawns nothing.
pub fn plan(
    config: &AgentConfig,
    mission: &MissionSnapshot,
    role: Role,
    lane: Option<Lane>,
    launching: &Launching,
) -> Result<LaunchPlan, ConfigIssue> {
    plan_for(config, Subject::Mission(mission, lane), role, launching)
}

/// [`plan`] for the steward: the subject is the project.
fn plan_steward(config: &AgentConfig, launching: &Launching) -> Result<LaunchPlan, ConfigIssue> {
    plan_for(config, Subject::Project, Role::Steward, launching)
}

fn plan_for(
    config: &AgentConfig,
    subject: Subject<'_>,
    role: Role,
    launching: &Launching,
) -> Result<LaunchPlan, ConfigIssue> {
    let agent_session = launching.agent_session();
    let prompt = render(
        &config.prompt,
        "prompt",
        &config.models,
        subject,
        role,
        agent_session,
    )?;
    let (key, list) = match (launching, &config.resume) {
        (Launching::Resume(_), Some(resume)) => ("resume", resume),
        // A resume asked of a configuration without one cannot happen through `run`,
        // which asks only when `resume` is set; the command is the safe answer.
        (Launching::Resume(_) | Launching::Fresh(_), _) => ("command", &config.command),
    };
    let (program, args) = list
        .split_first()
        .ok_or_else(|| ConfigIssue::key(key, "must start with the program to launch"))?;
    // The program is copied as it is, so a mission's data never chooses what runs.
    let mut filled = args
        .iter()
        .map(|arg| render(arg, key, &config.models, subject, role, agent_session))
        .collect::<Result<Vec<String>, ConfigIssue>>()?;
    filled.push(prompt);
    Ok(LaunchPlan {
        program: program.clone(),
        args: filled,
        role,
    })
}

/// A new agent session id: 16 random bytes from the system, made a UUID v4 by the model.
fn new_agent_session(what: &str) -> Result<AgentSessionId, Failure> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|err| {
        Failure::new(
            what,
            format!("cannot draw an agent session id from the system: {err}"),
            None,
        )
    })?;
    Ok(AgentSessionId::from_random(bytes))
}

/// [`plan`], its failure told as a fault of the configuration file at `path`.
fn plan_of(
    config: &AgentConfig,
    mission: &MissionSnapshot,
    role: Role,
    lane: Option<Lane>,
    launching: &Launching,
    path: &Path,
    what: &str,
) -> Result<LaunchPlan, Failure> {
    plan(config, mission, role, lane, launching).map_err(|issue| config_failure(what, path, &issue))
}

/// Who has the next step on a mission, read from its board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// A session of this agent role has the next step.
    Agent(Role),
    /// The coder's milestones are under way.
    Milestones,
    /// A human decides.
    Human,
    /// A human holds it and releases it (DEC-0025).
    Held,
    /// Nothing is left to do.
    Closed,
}

/// Whose turn it is on `mission`. The round tells a fix round from the milestones: a
/// mission back to running after a verdict has a round, so its last verdict was not valid.
pub fn turn(mission: &MissionSnapshot) -> Turn {
    match mission.state {
        MissionState::Draft => Turn::Agent(Role::Author),
        MissionState::Ready => Turn::Agent(Role::Coder),
        // A merge round is the coder's, worked like a fix round (DEC-0042).
        MissionState::Running if mission.merge_fix.is_some() => Turn::Agent(Role::Coder),
        MissionState::Running if mission.round == 0 => Turn::Milestones,
        MissionState::Running => Turn::Agent(Role::Fixer),
        MissionState::Review => Turn::Agent(Role::Reviewer),
        MissionState::Problem => Turn::Human,
        MissionState::Held => Turn::Held,
        MissionState::Done | MissionState::Abandoned => Turn::Closed,
    }
}

/// Why a mission is held, as its hold says; a held mission always has one.
pub fn hold_reason(mission: &MissionSnapshot) -> &str {
    mission
        .held
        .as_ref()
        .map_or("no reason recorded", |hold| hold.reason.as_str())
}

/// Why a held mission is refused: that it is held, before the reason, which is the hold's
/// own and may read like the failure that caused it. In the plain form `held` is the first
/// word after the identifier, as in its other lines.
pub fn held_why(mission: &MissionSnapshot) -> String {
    let id = mission.mission.id;
    let reason = hold_reason(mission);
    match crate::form::reader().form {
        crate::form::Form::Human => format!("{id} is held: {reason}"),
        crate::form::Form::Plain | crate::form::Form::Json => format!("{id} held: {reason}"),
    }
}

/// What to run for a held mission: only a release leaves `held` (DEC-0025), then the run.
pub fn held_fix(id: MissionId) -> String {
    format!("minifactory mission release {id}, then minifactory run {id}")
}

/// Refuses a role the mission is not ready for: why, naming the state, and the command
/// that fits instead.
pub fn fits(mission: &MissionSnapshot, role: Role) -> Result<(), (String, String)> {
    let id = mission.mission.id;
    let state = mission.state;
    let turn = turn(mission);
    // The coder resumes milestones it left under way: after a crash, a question or a
    // restart, nothing else can continue them.
    if turn == Turn::Agent(role) || (turn == Turn::Milestones && role == Role::Coder) {
        return Ok(());
    }
    let refused = format!("{id} is {state}, which is not the {role}'s turn");
    Err(match turn {
        Turn::Agent(fitting) => (
            format!("{refused} but the {fitting}'s"),
            match fitting {
                // A draft is validated by the human before any agent has a turn.
                Role::Author | Role::Human(_) => format!("minifactory mission ready {id}"),
                Role::Coder | Role::Reviewer | Role::Fixer => {
                    format!("minifactory run {id} --step")
                }
                Role::Steward => "minifactory run --steward".to_owned(),
            },
        ),
        Turn::Milestones => (
            format!("{refused} but the coder's: its milestones are under way"),
            format!("minifactory run {id} --step"),
        ),
        Turn::Human => (
            format!("{refused}: a human decides"),
            format!("minifactory mission resolve {id} done|abandoned"),
        ),
        Turn::Held => (held_why(mission), held_fix(id)),
        Turn::Closed => (
            format!("{refused}: no role has work left on it"),
            format!("minifactory show {id}"),
        ),
    })
}

/// The lane `{lane}` takes: the mission's own, else the one `--lane` gave. A `--lane`
/// that differs from the mission's is refused, since the human validated the mission's.
/// On refusal: why, and the fix.
pub fn resolve_lane(
    mission: &MissionSnapshot,
    flag: Option<Lane>,
) -> Result<Option<Lane>, (String, String)> {
    let id = mission.mission.id;
    match (mission.mission.lane, flag) {
        (Some(own), Some(asked)) if own != asked => Err((
            format!(
                "{id} has the lane {own}, and --lane {asked} was given: its lane is not changed"
            ),
            format!("minifactory run {id} --step"),
        )),
        (own, asked) => Ok(own.or(asked)),
    }
}

/// Whether a role may launch on a mission, from the sessions recorded there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    /// A session of that role runs: its identifier, host and start.
    Refused {
        running: SessionId,
        host: String,
        started_at: Timestamp,
    },
    /// No session of that role runs; the stale ones are to be recorded as lost first.
    Allowed { lost: Vec<SessionId> },
}

/// Whether `role` may launch on `mission` at `now` (DEC-0016): refused while a session
/// of that role runs there, allowed otherwise, with the stale ones to record as lost.
/// A refusal records nothing, so a stale session beside a running one stays as it is.
pub fn launch(
    sessions: &[Session],
    mission: impl Into<Option<MissionId>>,
    role: Role,
    now: Timestamp,
) -> Launch {
    // None is the steward's session, bound to the project.
    let mission = mission.into();
    let mut lost = Vec::new();
    for session in sessions
        .iter()
        .filter(|session| session.mission == mission && session.role == role)
    {
        match session.state(now) {
            SessionState::Running => {
                return Launch::Refused {
                    running: session.id,
                    host: session.host.clone(),
                    started_at: session.started_at,
                };
            }
            SessionState::Stale => lost.push(session.id),
            SessionState::Ended | SessionState::Lost => {}
        }
    }
    Launch::Allowed { lost }
}

/// When the heartbeat after one written at `last` is due; `None` when the clock cannot
/// hold it, so an absurd interval means no heartbeat rather than one at every poll.
pub fn next_heartbeat(last: Instant, interval: Duration) -> Option<Instant> {
    last.checked_add(interval)
}

pub fn heartbeat_due(last: Instant, interval: Duration, now: Instant) -> bool {
    next_heartbeat(last, interval).is_some_and(|next| now >= next)
}

/// How the session ended, as its record says it. An exit code is `run`'s own, so the
/// record and `run`'s status agree on a session ended by a signal.
pub fn ending(ended: Ended) -> Ending {
    match ended {
        Ended::Exited(status) => Ending::Exited {
            code: i32::from(exit_code(status)),
        },
        Ended::TimedOut => Ending::TimedOut,
        Ended::Interrupted(_) => Ending::Interrupted,
    }
}

/// How the session ended, from how its agent stopped and the questions of the store
/// (DEC-0017): an agent that stopped on its own with a blocking question of its session
/// still open waits for the answer. A question that does not block (DEC-0049) stops
/// nothing. A timeout or an interrupt says what happened instead.
pub fn session_ending(ended: Ended, session: SessionId, questions: &[Question]) -> Ending {
    let asked = questions.iter().any(|question| {
        question.session == Some(session)
            && question.blocking
            && question.state() == QuestionState::Open
    });
    match ended {
        Ended::Exited(_) if asked => Ending::Waiting,
        Ended::Exited(_) | Ended::TimedOut | Ended::Interrupted(_) => ending(ended),
    }
}

/// The oldest open blocking question asked by `role` on `mission`, which the role waits
/// on (DEC-0017): blocked by role and mission, whichever session asked. A question that
/// does not block (DEC-0049) is waited on by no one.
pub fn waiting_on(questions: &[Question], mission: MissionId, role: Role) -> Option<&Question> {
    questions
        .iter()
        .filter(|question| {
            question.mission == Some(mission)
                && question.role == role
                && question.blocking
                && question.state() == QuestionState::Open
        })
        .min_by_key(|question| (question.asked_at, question.id))
}

/// The value of [`ANSWERS_VAR`] for a session of `role` on `mission`: the blocking
/// questions its role's most recent session there asked, in identifier order, when that
/// session ended waiting; `None` otherwise, and when it asked none. Sessions started in the same second are told apart by
/// their identifiers, allocated in order.
pub fn answers(
    sessions: &[Session],
    questions: &[Question],
    mission: MissionId,
    role: Role,
) -> Option<String> {
    let mut own: Vec<&Session> = sessions
        .iter()
        .filter(|session| session.mission == Some(mission) && session.role == role)
        .collect();
    own.sort_by_key(|session| std::cmp::Reverse((session.started_at, session.id)));
    // Walked from the latest back: a session whose agent did not run to an end of its
    // own has not read the answers, so they stay for the next one.
    let mut previous = None;
    for session in own {
        match session.end {
            None => return None,
            Some(SessionEnd::Lost { .. }) => {}
            Some(SessionEnd::Ended { how, .. }) => match how {
                Ending::Failed | Ending::TimedOut | Ending::Interrupted => {}
                Ending::Waiting => {
                    previous = Some(session);
                    break;
                }
                Ending::Exited { .. } => return None,
            },
        }
    }
    let previous = previous?;
    let mut asked: Vec<QuestionId> = questions
        .iter()
        .filter(|question| question.session == Some(previous.id) && question.blocking)
        .map(|question| question.id)
        .collect();
    if asked.is_empty() {
        return None;
    }
    asked.sort_unstable();
    let asked: Vec<String> = asked.iter().map(ToString::to_string).collect();
    Some(asked.join(" "))
}

/// Every session of the store, as [`questions`] reads them.
pub(crate) fn sessions(store: &Store) -> Result<Vec<Session>, StoreError> {
    let mut sessions = Vec::new();
    for id in store.list::<SessionId>()?.ids {
        if let Ok(Some(entry)) = store.read::<Session>(id) {
            sessions.push(entry.snapshot);
        }
    }
    Ok(sessions)
}

/// The questions that could be read, and a warning for each that could not.
type Questions = (Vec<Question>, Vec<String>);

/// Every question of the store, and the warning for each one that cannot be read, as a
/// ref that holds no question or an id whose read fails: it is left to `list questions`,
/// which reports it, and may be the one a role waits for.
fn questions(store: &Store) -> Result<Questions, StoreError> {
    let mut questions = Vec::new();
    let mut unreadable = Vec::new();
    let listing = store.list::<QuestionId>()?;
    for stray in &listing.strays {
        unreadable.push(one_line(&format!(
            "{} is not counted: {}; minifactory list questions reports it",
            stray.reference,
            crate::shown::stray_reason(stray.reason)
        )));
    }
    for id in listing.ids {
        match store.read::<Question>(id) {
            Ok(Some(entry)) => questions.push(entry.snapshot),
            Ok(None) => {}
            Err(err) => unreadable.push(one_line(&format!(
                "{id} cannot be read, so it is not counted: {err}; minifactory list questions reports it"
            ))),
        }
    }
    Ok((questions, unreadable))
}

/// The machine's name as the system gave it, or `unknown`: the host is free text that
/// tells a human where a session runs, never an identity.
pub fn host_name(raw: Option<&str>) -> String {
    raw.map(str::trim)
        .filter(|name| !name.is_empty())
        .map_or_else(|| "unknown".to_owned(), str::to_owned)
}

/// This machine's name.
fn host() -> String {
    #[cfg(unix)]
    {
        let uname = rustix::system::uname();
        let name = uname.nodename().to_string_lossy();
        host_name(Some(&name))
    }
    #[cfg(not(unix))]
    {
        let name = std::env::var("COMPUTERNAME").ok();
        host_name(name.as_deref())
    }
}

/// The system whose rules place the configuration directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Unix,
    Windows,
}

/// The variables that place the configuration directory, as the process sees them.
#[derive(Debug, Clone, Copy, Default)]
pub struct ConfigVars<'a> {
    pub xdg_config_home: Option<&'a OsStr>,
    pub home: Option<&'a OsStr>,
    pub appdata: Option<&'a OsStr>,
}

impl Platform {
    /// The platform this binary was built for.
    pub const CURRENT: Self = if cfg!(windows) {
        Self::Windows
    } else {
        Self::Unix
    };
}

/// A variable's value, with an empty one counted as unset.
fn set(value: Option<&OsStr>) -> Option<&OsStr> {
    value.filter(|value| !value.is_empty())
}

/// Judged on the bytes rather than with `Path::is_absolute`, so the Windows rule holds,
/// and is tested, on any host.
fn absolute_on(platform: Platform, value: &OsStr) -> bool {
    let bytes = value.as_encoded_bytes();
    match platform {
        Platform::Unix => bytes.first() == Some(&b'/'),
        Platform::Windows => match bytes {
            [b'\\', b'\\', ..] | [b'/', b'/', ..] => true,
            [drive, b':', separator, ..] => {
                drive.is_ascii_alphabetic() && matches!(separator, b'\\' | b'/')
            }
            _ => false,
        },
    }
}

/// Where the agent configuration is on `platform` (DEC-0013), or why it cannot be placed.
/// Never in the working tree, and no variable of Minifactory moves it: a session could
/// set one for the commands it runs.
pub fn config_location<'a>(platform: Platform, vars: &ConfigVars<'a>) -> Result<PathBuf, String> {
    let absolute =
        |value: Option<&'a OsStr>| set(value).filter(|value| absolute_on(platform, value));
    match platform {
        Platform::Unix => {
            if let Some(xdg) = absolute(vars.xdg_config_home) {
                Ok(Path::new(xdg).join("minifactory").join(CONFIG))
            } else if let Some(home) = absolute(vars.home) {
                Ok(Path::new(home)
                    .join(".config")
                    .join("minifactory")
                    .join(CONFIG))
            } else {
                Err("neither XDG_CONFIG_HOME nor HOME is set to an absolute path".to_owned())
            }
        }
        Platform::Windows => {
            let appdata = absolute(vars.appdata)
                .ok_or_else(|| "APPDATA is not set to an absolute path".to_owned())?;
            // Joined by hand, so the separator is Windows' whatever the host.
            let mut path = appdata.to_os_string();
            if !appdata
                .as_encoded_bytes()
                .last()
                .is_some_and(|last| matches!(last, b'\\' | b'/'))
            {
                path.push("\\");
            }
            path.push("minifactory\\");
            path.push(CONFIG);
            Ok(PathBuf::from(path))
        }
    }
}

/// The variable `config_location` placed the configuration with, so a refusal can name it.
pub fn config_variable(platform: Platform, vars: &ConfigVars<'_>) -> Option<&'static str> {
    let absolute = |value: Option<&OsStr>| set(value).is_some_and(|v| absolute_on(platform, v));
    match platform {
        Platform::Unix if absolute(vars.xdg_config_home) => Some("XDG_CONFIG_HOME"),
        Platform::Unix if absolute(vars.home) => Some("HOME"),
        Platform::Unix => None,
        Platform::Windows if absolute(vars.appdata) => Some("APPDATA"),
        Platform::Windows => None,
    }
}

/// The configuration file in the user's configuration directory, from this process's
/// environment.
fn config_path(what: &str) -> Result<PathBuf, Failure> {
    let xdg_config_home = std::env::var_os("XDG_CONFIG_HOME");
    let home = std::env::var_os("HOME");
    let appdata = std::env::var_os("APPDATA");
    let vars = ConfigVars {
        xdg_config_home: xdg_config_home.as_deref(),
        home: home.as_deref(),
        appdata: appdata.as_deref(),
    };
    config_location(Platform::CURRENT, &vars).map_err(|why| {
        let fix = match Platform::CURRENT {
            Platform::Unix => "set HOME, or XDG_CONFIG_HOME, to an absolute path",
            Platform::Windows => "set APPDATA to an absolute path",
        };
        Failure::new(what, why, Some(fix.to_owned()))
    })
}

/// `path` with symbolic links resolved for the part that exists, the rest as written.
fn resolve_existing(path: &Path) -> std::io::Result<PathBuf> {
    for ancestor in path.ancestors() {
        match ancestor.canonicalize() {
            Ok(resolved) => {
                // `ancestor` is a prefix of `path`, so the strip cannot fail.
                return Ok(path
                    .strip_prefix(ancestor)
                    .map_or(resolved.clone(), |rest| resolved.join(rest)));
            }
            Err(err)
                if matches!(
                    err.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) => {}
            Err(err) => return Err(err),
        }
    }
    Ok(path.to_path_buf())
}

/// Refuses a configuration at `path` that is inside the working tree `store` opens, or
/// inside the main working tree that holds the mission worktrees (DEC-0033): a session
/// writes its tree, so it could rewrite the command the next session runs. Both sides
/// are compared after symbolic links are resolved. A bare repository has no tree.
pub(crate) fn refuse_inside_tree(store: &Store, path: &Path, what: &str) -> Result<(), Failure> {
    let Some(workdir) = store.workdir() else {
        return Ok(());
    };
    let unresolved = |file: &Path, err: std::io::Error| {
        Failure::new(
            what,
            format!("cannot resolve {}: {err}", file.display()),
            Some("make it a readable path".to_owned()),
        )
    };
    let resolved = resolve_existing(path).map_err(|err| unresolved(path, err))?;
    let current = workdir
        .canonicalize()
        .map_err(|err| unresolved(workdir, err))?;
    let main = store
        .main_root()
        .map_err(|err| Failure::store(what, &err))?;
    let Some(tree) = [current, main]
        .into_iter()
        .find(|tree| resolved.starts_with(tree))
    else {
        return Ok(());
    };
    let xdg_config_home = std::env::var_os("XDG_CONFIG_HOME");
    let home = std::env::var_os("HOME");
    let appdata = std::env::var_os("APPDATA");
    let variable = config_variable(
        Platform::CURRENT,
        &ConfigVars {
            xdg_config_home: xdg_config_home.as_deref(),
            home: home.as_deref(),
            appdata: appdata.as_deref(),
        },
    )
    // `config_path` succeeded, so a variable placed it.
    .unwrap_or("its variable");
    let file = path.display();
    let tree = tree.display();
    Err(Failure::new(
        what,
        format!(
            "the configuration {file} is placed by {variable} inside {tree}, which a session can write"
        ),
        Some(format!("set {variable} to a folder outside {tree}")),
    ))
}

/// The configuration a session could have written in the working tree `store` opens,
/// when one is there. It is never read: only named, so the human moves it.
fn planted_config(store: &Store) -> Option<PathBuf> {
    store
        .workdir()
        .map(|root| root.join(LOCAL_DIR).join(CONFIG))
        .filter(|path| path.symlink_metadata().is_ok())
}

/// Reads the configuration at `path`, or the failure that names the file and the key.
/// A missing file stays one line: the fix names the `planted` file, if any, as not read.
fn read_config(path: &Path, what: &str, planted: Option<&Path>) -> Result<AgentConfig, Failure> {
    let file = path.display();
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            let unread = planted.map_or_else(String::new, |planted| {
                format!(" ({} is not read)", planted.display())
            });
            return Err(Failure::new(
                what,
                format!("{file} does not exist"),
                Some(format!("{CONFIG_FORMAT} in {file}{unread}")),
            ));
        }
        Err(err) => {
            return Err(Failure::new(
                what,
                format!("cannot read {file}: {err}"),
                Some(format!("make {file} a readable file")),
            ));
        }
    };
    AgentConfig::parse(&text).map_err(|issue| config_failure(what, path, &issue))
}

fn config_failure(what: &str, path: &Path, issue: &ConfigIssue) -> Failure {
    let file = path.display();
    let why = match &issue.key {
        Some(key) => format!("in {file}, key {key} {}", issue.why),
        None => format!("{file} is not TOML: {}", issue.why),
    };
    let fix = issue
        .fix
        .clone()
        .unwrap_or_else(|| format!("{CONFIG_FORMAT} in {file}"));
    Failure::new(what, why, Some(fix))
}

/// The line a mission role gets when it is run outside the mission's worktree, and
/// none from the worktree, a subdirectory of it, or for `author`, which runs on a draft
/// before any worktree exists. DEC-0022 keeps a `run` by hand as it is: this warns and
/// does not refuse. The line is `None` when the directory cannot be told.
fn outside_worktree_line(store: &Store, id: MissionId, role: Role) -> Option<String> {
    match role {
        Role::Coder | Role::Reviewer | Role::Fixer => {}
        // Not a mission role: no worktree to run in. A human role never gets here.
        Role::Author | Role::Steward | Role::Human(_) => return None,
    }
    let here = std::env::current_dir().ok()?.canonicalize().ok()?;
    let expected = match store.mission_worktree(id).ok()? {
        Some(path) => path,
        None => store
            .main_root()
            .ok()?
            .join(minifactory_store::layout::LOCAL_DIR)
            .join("worktrees")
            .join(id.to_string()),
    };
    // A worktree that is not there yet cannot be canonicalized: compare as written.
    let wanted = expected.canonicalize().unwrap_or_else(|_| expected.clone());
    if here.starts_with(&wanted) {
        return None;
    }
    Some(format!(
        "{id} {role} runs in {}, not in the mission's worktree {}: minifactory worktree {id}, then run it from {}",
        here.display(),
        expected.display(),
        expected.display()
    ))
}

/// Why `run` could not launch a role now, and what to change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CannotLaunch {
    pub why: String,
    pub fix: Option<String>,
}

/// Whether `run` could launch each role now, and the file it judged them by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentReadiness {
    pub file: Result<PathBuf, String>,
    /// Author, coder, reviewer, fixer and steward, in that order.
    pub roles: Vec<(Role, Result<(), CannotLaunch>)>,
}

/// The roles `run` launches, in the order of the flow, each judged by
/// [`agent_readiness`].
const LAUNCHED: [Role; 5] = [
    Role::Author,
    Role::Coder,
    Role::Reviewer,
    Role::Fixer,
    Role::Steward,
];

impl CannotLaunch {
    /// The refusal `run` would give for the configuration: its reason and its fix.
    fn refused(failure: &Failure) -> Self {
        let value = failure.json_value();
        let text = |key: &str| value.get(key).and_then(|v| v.as_str()).map(str::to_owned);
        Self {
            why: text("why").unwrap_or_else(|| failure.to_string()),
            fix: text("fix"),
        }
    }
}

/// The configuration at `file`, read by the code `run` reads it with, or why `run` would
/// refuse it.
fn config_for(store: &Store, file: &Path) -> Result<AgentConfig, CannotLaunch> {
    let what = "cannot run";
    refuse_inside_tree(store, file, what).map_err(|failure| CannotLaunch::refused(&failure))?;
    let planted = planted_config(store);
    read_config(file, what, planted.as_deref()).map_err(|failure| CannotLaunch::refused(&failure))
}

/// Whether `run` could launch each role now, judged as `run --dry-run` judges a launch,
/// by the configuration at `file`: the file `run` refuses refuses every role with the
/// same reason. The coder always can, its model is the mission's (DEC-0029); the others
/// need their `[models]` entry. The fixer is judged on the last fix round, the only one
/// that reads `[models]`, and an entry by difficulty counts: a mission has a difficulty.
pub fn agent_readiness(store: &Store, file: Result<&Path, &str>) -> AgentReadiness {
    let config = match file {
        Ok(path) => config_for(store, path),
        Err(why) => Err(CannotLaunch {
            why: format!("cannot place {CONFIG}: {why}"),
            fix: None,
        }),
    };
    let roles = LAUNCHED
        .into_iter()
        .map(|role| {
            let launch = match &config {
                Err(refused) => Err(refused.clone()),
                Ok(config) => launchable(&config.models, role, file.ok()),
            };
            (role, launch)
        })
        .collect();
    AgentReadiness {
        file: file.map(Path::to_path_buf).map_err(str::to_owned),
        roles,
    }
}

/// Whether `models` lets `run` launch `role`.
fn launchable(models: &Models, role: Role, file: Option<&Path>) -> Result<(), CannotLaunch> {
    let missing = || CannotLaunch {
        why: format!("agent.toml has no [models] entry for the {role}"),
        fix: Some(match file {
            Some(file) => format!(
                "add {role} = \"<model>\" under [models] in {}",
                file.display()
            ),
            None => format!("add {role} = \"<model>\" under [models]"),
        }),
    };
    match role {
        Role::Coder => Ok(()),
        Role::Author | Role::Reviewer | Role::Fixer => {
            models.entry(role).map(drop).ok_or_else(missing)
        }
        Role::Steward => models.steward.as_ref().map(drop).ok_or_else(missing),
        Role::Human(HumanForm::Terminal) => Err(CannotLaunch {
            why: format!("the {role} is not an agent role"),
            fix: None,
        }),
    }
}

/// What `minifactory run` was asked.
pub struct Request<'a> {
    pub mission: &'a str,
    pub role: Role,
    pub lane: Option<Lane>,
    pub timeout: Option<NonZeroU64>,
    pub dry_run: bool,
    /// Whether a launch outside the mission's worktree is said. A dry run from the main
    /// tree is how a human sees the next phase, so `run --dry-run` says nothing of it.
    pub warn_outside: bool,
}

/// The variable that lets `run --launch` start: `run` and `orchestrate` set it to their own
/// process id on the `run` they spawn (DEC-0053). It stops a hand launch by mistake, not a
/// caller that sets it on purpose, and the agent never gets it.
pub const LAUNCHED_BY_VAR: &str = "MINIFACTORY_LAUNCHED_BY";

/// Refuses `run --launch` unless its parent put its process id in [`LAUNCHED_BY_VAR`]; on
/// a system without Unix process ids, unless the variable is set. Before any other step,
/// so a refused launch reads no store.
pub fn require_launcher(ids: &[String]) -> Result<(), Failure> {
    let value = std::env::var_os(LAUNCHED_BY_VAR);
    let allowed = match &value {
        None => false,
        #[cfg(unix)]
        Some(value) => {
            value.to_str().and_then(|text| text.parse::<u32>().ok())
                == Some(std::os::unix::process::parent_id())
        }
        #[cfg(not(unix))]
        Some(_) => true,
    };
    if allowed {
        return Ok(());
    }
    let id = match ids {
        [id] => id.as_str(),
        _ => "<MIS-ID>",
    };
    Err(Failure::new(
        "cannot launch a session by hand",
        format!("{LAUNCHED_BY_VAR} does not hold the process id of the command that launches"),
        Some(format!("minifactory run {id} --step")),
    )
    .refused())
}

pub fn run(request: &Request<'_>) -> Result<Output> {
    // An agent never launches another role, or a coder could start the reviewer of its
    // own work (DEC-0010).
    require_human(Actor::from_env()?, "run")?;
    let role = request.role;
    let what = format!("cannot run {} as {role}", request.mission);
    if role.is_human() {
        return Err(Failure::new(
            &what,
            format!("{role} is not an agent role"),
            Some("give one of author, coder, reviewer, fixer".to_owned()),
        )
        .into());
    }
    if role == Role::Steward {
        return Err(Failure::new(
            &what,
            "the steward has no mission: it is bound to the project",
            Some("minifactory run --steward".to_owned()),
        )
        .refused()
        .into());
    }
    let id: MissionId = shown::parse(request.mission, EntityKind::Mission)?;
    let store = crate::init::open()?;
    let read = crate::mission::board(&store, id, &what).map_err(|fault| match fault {
        Fault::Stop(failure) => failure,
        Fault::Store(err) => Failure::store_or(&what, &err, format!("minifactory show {id}")),
    })?;
    fits(read.board().mission(), role)
        .map_err(|(why, fix)| Failure::new(&what, why, Some(fix)).refused())?;
    resolve_lane(read.board().mission(), request.lane)
        .map_err(|(why, fix)| Failure::new(&what, why, Some(fix)))?;
    let (asked, unreadable) = questions(&store).map_err(|err| Failure::store(&what, &err))?;
    if let Some(question) = waiting_on(&asked, id, role) {
        return Err(Failure::new(
            &what,
            format!(
                "the {role} waits for the answer to {}: {}",
                question.id,
                question.first_line()
            ),
            Some(format!("minifactory answer {} <TEXT>", question.id)),
        )
        .into());
    }
    let ran = sessions(&store).map_err(|err| Failure::store(&what, &err))?;
    let answered = answers(&ran, &asked, id, role);
    let path = config_path(&what)?;
    refuse_inside_tree(&store, &path, &what)?;
    let planted = planted_config(&store);
    let config = read_config(&path, &what, planted.as_deref())?;
    let launching = match resumable(&config, read.board().mission(), role, &ran, &host()) {
        Some(earlier) => Launching::Resume(earlier),
        None => Launching::Fresh(new_agent_session(&what)?),
    };
    let plan = plan_of(
        &config,
        read.board().mission(),
        role,
        request.lane,
        &launching,
        &path,
        &what,
    )?;
    let outside_line = outside_worktree_line(&store, id, role).filter(|_| request.warn_outside);
    let planted_line = planted.as_ref().map(|planted| {
        format!(
            "{} is not read: the configuration is read from {}; delete it, or move it there",
            planted.display(),
            path.display()
        )
    });
    if request.dry_run {
        // Refused the same way as a launch, so a dry run shows what a launch would do.
        deadline(request.timeout, &what)?;
        let mut output = dry_run(Some(id), &plan, answered.as_deref());
        if let Some(line) = outside_line {
            output.warn(line);
        }
        if let Some(line) = planted_line {
            output.warn(line);
        }
        return Ok(output);
    }
    // From here on a launch is certain: what is known is said at once, not when the
    // session ends, and never again. The warnings left in the output are the end's.
    if let Some(line) = &outside_line {
        warn_now(line);
    }
    if let Some(line) = &planted_line {
        warn_now(line);
    }
    for line in &unreadable {
        warn_now(line);
    }
    let ignored = ignored_signals().map_err(|why| {
        Failure::new(
            &what,
            why,
            Some(
                "run minifactory run where /proc is mounted: it reads which signals its caller ignores"
                    .to_owned(),
            ),
        )
    })?;
    // Held until `run` returns, from before the session is recorded: a signal that comes
    // while `run` writes the session's end is caught, not lethal, and the writes finish
    // (DEC-0026). Without it, the default action `spawn_and_wait` puts back would end
    // `run` with the end unrecorded.
    let watch = Watch::start().map_err(|why| {
        Failure::new(
            &what,
            why,
            Some(
                "run minifactory run where /proc is mounted: it reads which signals its caller ignores"
                    .to_owned(),
            ),
        )
    })?;
    // Last of the refusals: one about the role or the mission is more useful than one
    // about the clock. Checked before the session is recorded, so it records nothing.
    deadline(request.timeout, &what)?;
    let mut told = unreadable;
    let mut ctx = Attempt {
        timeout: request.timeout,
        store: &store,
        id: Some(id),
        role,
        cwd: None,
        what: &what,
        path: &path,
        read: Some(&read),
        config_heartbeat: config.heartbeat_seconds,
        answered: answered.as_deref(),
        ignored,
        watch: &watch,
        told: &mut told,
        resume_failed: false,
        deadline: None,
        last_session: None,
    };
    let output = launch_session(&mut ctx, &launching, &plan)?;
    if !ctx.resume_failed {
        return Ok(output);
    }
    // One fresh launch of the same role, and no other: whatever it does is the outcome.
    // What the failed one printed is already out; its warnings go with the new output.
    let fresh = Launching::Fresh(new_agent_session(&what)?);
    let plan = plan_of(
        &config,
        read.board().mission(),
        role,
        request.lane,
        &fresh,
        &path,
        &what,
    )?;
    // Nothing left of the phase's timeout: the phase times out, with no second launch.
    if !time_left(ctx.deadline.flatten(), Instant::now()) {
        let session = ctx.last_session.clone().unwrap_or_default();
        let (output, failure) = timed_out(Some(id), role, request.timeout, &session);
        return Ok(output.failed(failure).with_code(TIMED_OUT));
    }
    ctx.resume_failed = false;
    let mut next = launch_session(&mut ctx, &fresh, &plan)?;
    for warning in output.warnings() {
        next.warn(warning.clone());
    }
    Ok(next)
}

/// What `minifactory run --steward` was asked.
pub struct StewardRequest {
    pub timeout: Option<NonZeroU64>,
    pub dry_run: bool,
}

/// `run --steward`: one session of the steward, bound to the project and not to a mission
/// (DEC-0051), started at the root of the main working tree. Never resumed, and no
/// mission's board is read. A human gate, checked before anything is read.
pub fn run_steward(request: &StewardRequest) -> Result<Output> {
    require_human(Actor::from_env()?, "run")?;
    let role = Role::Steward;
    let what = "cannot run the steward".to_owned();
    let store = crate::init::open()?;
    if store.workdir().is_none() {
        return Err(Failure::new(
            &what,
            "the repository has no working tree, and the steward runs from the root of one",
            Some("run it in a clone with a working tree".to_owned()),
        )
        .into());
    }
    let root = store
        .main_root()
        .map_err(|err| Failure::store_or(&what, &err, "minifactory status".to_owned()))?;
    let path = config_path(&what)?;
    refuse_inside_tree(&store, &path, &what)?;
    let planted = planted_config(&store);
    let config = read_config(&path, &what, planted.as_deref())?;
    // Never resumed: each steward session reads the course afresh.
    let launching = Launching::Fresh(new_agent_session(&what)?);
    let plan =
        plan_steward(&config, &launching).map_err(|issue| config_failure(&what, &path, &issue))?;
    let planted_line = planted.as_ref().map(|planted| {
        format!(
            "{} is not read: the configuration is read from {}; delete it, or move it there",
            planted.display(),
            path.display()
        )
    });
    if request.dry_run {
        deadline(request.timeout, &what)?;
        let mut output = dry_run(None, &plan, None);
        if let Some(line) = planted_line {
            output.warn(line);
        }
        return Ok(output);
    }
    if let Some(line) = &planted_line {
        warn_now(line);
    }
    let ignored = ignored_signals().map_err(|why| {
        Failure::new(
            &what,
            why,
            Some(
                "run minifactory run where /proc is mounted: it reads which signals its caller ignores"
                    .to_owned(),
            ),
        )
    })?;
    let watch = Watch::start().map_err(|why| {
        Failure::new(
            &what,
            why,
            Some(
                "run minifactory run where /proc is mounted: it reads which signals its caller ignores"
                    .to_owned(),
            ),
        )
    })?;
    deadline(request.timeout, &what)?;
    let mut told = Vec::new();
    let mut ctx = Attempt {
        timeout: request.timeout,
        store: &store,
        id: None,
        role,
        cwd: Some(root),
        what: &what,
        path: &path,
        read: None,
        config_heartbeat: config.heartbeat_seconds,
        answered: None,
        ignored,
        watch: &watch,
        told: &mut told,
        resume_failed: false,
        deadline: None,
        last_session: None,
    };
    launch_session(&mut ctx, &launching, &plan)
}

/// What one launch of a session needs besides how it starts; the same for the resume and
/// the fresh launch that may follow it.
struct Attempt<'a> {
    /// `--timeout`, which bounds the whole phase.
    timeout: Option<NonZeroU64>,
    store: &'a Store,
    /// The mission, none for the steward's session, which is bound to the project.
    id: Option<MissionId>,
    role: Role,
    /// Where the agent starts: the root of the main working tree for the steward, which
    /// works in no worktree. None keeps the directory `run` was started in.
    cwd: Option<PathBuf>,
    what: &'a str,
    /// The configuration file, named when the program cannot be launched.
    path: &'a Path,
    /// The mission's board as the run read it, before any session; none for the steward.
    read: Option<&'a minifactory_store::BoardRead>,
    config_heartbeat: NonZeroU64,
    answered: Option<&'a str>,
    ignored: crate::session::Ignored,
    watch: &'a Watch,
    /// The unreadable questions already said, so none is said twice.
    told: &'a mut Vec<String>,
    /// Set when the session was a resume that failed and a fresh launch is to follow.
    resume_failed: bool,
    /// The phase's deadline, fixed when the first session is spawned and shared by the
    /// fresh launch that follows a failed resume: `--timeout` bounds the whole phase.
    deadline: Option<Option<Instant>>,
    /// The last session launched, for the summary when the phase times out.
    last_session: Option<String>,
}

/// Whether the mission's board differs from `before`. A board that cannot be read counts
/// as moved: with no way to tell, a second launch could repeat what the first did.
fn moved_since(
    store: &Store,
    id: MissionId,
    what: &str,
    before: &minifactory_model::Board,
) -> bool {
    crate::mission::board(store, id, what).map_or(true, |after| after.board() != before)
}

/// One line added to the log of a session. A log that cannot be written is left as it is:
/// the line is also said on stderr.
fn append_to_log(path: &Path, line: &str) {
    use std::io::Write;
    let file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path);
    if let Ok(mut file) = file
        && writeln!(file, "{line}").is_err()
    {
        warn_now("cannot write the line to the session log");
    }
}

/// Records one session, launches the agent in it and waits for it: everything `run` does
/// once the launch is certain.
fn launch_session(
    ctx: &mut Attempt<'_>,
    launching: &Launching,
    plan: &LaunchPlan,
) -> Result<Output> {
    let (store, id, role, what, path, read, watch) = (
        ctx.store, ctx.id, ctx.role, ctx.what, ctx.path, ctx.read, ctx.watch,
    );
    let config_heartbeat = ctx.config_heartbeat;
    // The steward has no mission and so no round.
    let round = read.map(|read| read.board().mission().round);
    let mut recorder = Recorder::start(store, id, role, config_heartbeat, what, launching, round)?;
    if let Some(read) = read {
        recorder.watch(&read.board().mission().mission);
    }
    // Taken again at the spawn: the session's creation and its push are `run`'s time,
    // not the agent's.
    // A launch that fails once the session exists still prints the session's warnings
    // (NB-0092), before the failure.
    let failed = |recorder: &Recorder<'_>, failure: Failure| {
        let mut output = Output::new(Vec::new(), json!({}));
        for warning in &recorder.warnings {
            output.warn(warning.clone());
        }
        output.failed(failure)
    };
    ctx.last_session = Some(recorder.id.to_string());
    let deadline = match ctx.deadline {
        Some(shared) => shared,
        None => match deadline(ctx.timeout, what) {
            Ok(fixed) => {
                ctx.deadline = Some(fixed);
                fixed
            }
            Err(failure) => {
                recorder.end(Ending::Failed);
                return Ok(failed(&recorder, failure));
            }
        },
    };
    let mut command = plan.command();
    if let Some(dir) = &ctx.cwd {
        command.current_dir(dir);
    }
    command.env(SESSION_VAR, recorder.id.to_string());
    // The agent could otherwise launch by hand through its own parent (DEC-0053).
    command.env_remove(LAUNCHED_BY_VAR);
    // Never inherited: a value left in the caller's shell would name answers that are
    // not this session's.
    match ctx.answered {
        Some(answered) => command.env(ANSWERS_VAR, answered),
        None => command.env_remove(ANSWERS_VAR),
    };
    // A signal that came between the session's creation and now launches nothing: the
    // session ends as interrupted, as if the agent had been stopped at once.
    if watch.raised() {
        recorder.end(Ending::Interrupted);
        let code = watch.pending().exit_code().unwrap_or(1);
        let mut output = Output::new(
            Vec::new(),
            json!({ "mission": id.map(|id| id.to_string()), "role": role.as_str(), "session": recorder.id.to_string(), "status": code }),
        )
        .with_code(code);
        for warning in &recorder.warnings {
            output.warn(warning.clone());
        }
        return Ok(output);
    }
    // A signal that lands between the check above and the fork is passed to the agent
    // with the spawn: it never reached a process that did not exist yet.
    let relay = Relay {
        raised: watch.pending(),
        all: false,
    };
    // The agent's output goes through a copy to the session's log (DEC-0038). The command
    // is moved into the wait and dropped there, which closes this side of the pipes.
    let capture = crate::logs::capture(
        &mut command,
        &crate::logs::path(store.common_dir(), recorder.id),
    );
    let ended = spawn_and_wait_with(
        command,
        deadline,
        ctx.ignored,
        relay,
        Some(watch),
        &mut || recorder.tick(),
    );
    // Before the session's end is recorded: a reader that sees it ended sees its log whole.
    capture.finish();
    let ended = match ended {
        Ok(ended) => ended,
        Err(err) => {
            // Never left running: the end is written before the failure is reported.
            recorder.end(Ending::Failed);
            let failure = match err {
                SessionError::NotStarted(_) => Failure::new(
                    what,
                    format!("cannot launch {}: {err}", plan.program),
                    Some(format!("check command in {}", path.display())),
                ),
                SessionError::NotWaited(_) => Failure::new(
                    what,
                    format!("cannot wait for {}: {err}", plan.program),
                    None,
                ),
            };
            return Ok(failed(&recorder, failure));
        }
    };
    // Read once the agent stopped, so the questions it asked are there.
    let asked = match questions(store) {
        Ok((asked, unreadable)) => {
            // One line per question for the whole run: those read before are not said again.
            for line in unreadable {
                if !ctx.told.contains(&line) {
                    warn_now(&line);
                }
            }
            asked
        }
        Err(err) => {
            warn_now(&one_line(&format!(
                "cannot read the questions of {}, so it is not recorded as waiting: {err}",
                recorder.id
            )));
            Vec::new()
        }
    };
    let how = session_ending(ended, recorder.id, &asked);
    // A resume that failed without moving the mission is followed by a fresh launch
    // (DEC-0045). Said in the resumed session's log before its end keeps the log.
    if let Some(earlier) = launching.resumed()
        && matches!(how, Ending::Exited { code } if code != 0)
        && let (Some(id), Some(read)) = (id, read)
        && !moved_since(store, id, what, read.board())
    {
        let line = format!("resume of {earlier} failed, launching fresh");
        append_to_log(&crate::logs::path(store.common_dir(), recorder.id), &line);
        warn_now(&line);
        ctx.resume_failed = true;
    }
    recorder.end(how);
    let session = recorder.id.to_string();
    let warn = |mut output: Output| {
        for warning in &recorder.warnings {
            output.warn(warning.clone());
        }
        output
    };
    let summary = |status: serde_json::Value| json!({ "mission": id.map(|id| id.to_string()), "role": role.as_str(), "session": session, "status": status });
    match ended {
        Ended::Exited(status) | Ended::Interrupted(status) => {
            let code = exit_code(status);
            let status = match how {
                Ending::Waiting => json!("waiting"),
                Ending::Exited { .. } | Ending::TimedOut | Ending::Interrupted | Ending::Failed => {
                    json!(code)
                }
            };
            Ok(warn(
                Output::new(Vec::new(), summary(status)).with_code(code),
            ))
        }
        Ended::TimedOut => {
            let (output, failure) = timed_out(id, role, ctx.timeout, &session);
            Ok(warn(output).failed(failure).with_code(TIMED_OUT))
        }
    }
}

/// The outcome of a phase that used its whole `--timeout`.
fn timed_out(
    id: Option<MissionId>,
    role: Role,
    timeout: Option<NonZeroU64>,
    session: &str,
) -> (Output, Failure) {
    let seconds = timeout.map_or(0, NonZeroU64::get);
    let unit = if seconds == 1 { "second" } else { "seconds" };
    let output = Output::new(
        Vec::new(),
        json!({ "mission": id.map(|id| id.to_string()), "role": role.as_str(), "session": session, "status": "timed out" }),
    );
    let (title, fix) = match id {
        Some(id) => (
            format!("{id} {role} session stopped"),
            format!("minifactory run {id} --step with a longer --timeout"),
        ),
        None => (
            format!("{role} session stopped"),
            "minifactory run --steward with a longer --timeout".to_owned(),
        ),
    };
    let failure = Failure::new(
        title,
        format!("it timed out after {seconds} {unit}, so it was stopped with its children"),
        Some(fix),
    );
    (output, failure)
}

/// What refused the save of a drive folder, as far as a second warning is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SaveCause {
    /// The folder cannot be listed.
    Listing,
    /// The store's writer cannot be taken.
    Writer,
    /// The save itself was refused, for this kind of reason.
    Save(crate::drive::SaveClass),
}

/// The drives and causes already warned of: a save refused again for the same drive and
/// kind of cause says nothing more, until a save of that drive has succeeded.
#[derive(Default)]
struct SaveWarned {
    warned: Vec<(DriveId, SaveCause)>,
}

impl SaveWarned {
    /// Whether a refusal of `id` for `cause` is new, and so warned of.
    fn first(&mut self, id: DriveId, cause: SaveCause) -> bool {
        if self.warned.contains(&(id, cause)) {
            return false;
        }
        self.warned.push((id, cause));
        true
    }

    /// A save of `id` succeeded: its next refusal is news again.
    fn saved(&mut self, id: DriveId) {
        self.warned.retain(|(drive, _)| *drive != id);
    }
}

/// A drive folder `run` saves while its session runs (DEC-0020).
struct Watched {
    id: DriveId,
    folder: PathBuf,
    watch: watch::Watch,
}

/// How many unsaved paths the warning names.
const UNSAVED_SHOWN: usize = 3;

/// The record of the session `run` launches (DEC-0016): created before the agent, a
/// heartbeat at its interval, its end, each pushed to the authority when there is one.
/// It also saves the drives the session's role may write, once writing stops and at the
/// end (DEC-0020). Once the session exists, no write, save or push stops the agent: a
/// failure is one warning. Pushes run on a thread of their own (NB-0083), so none holds
/// the poll loop.
struct Recorder<'a> {
    store: &'a Store,
    id: SessionId,
    role: Role,
    head: Head,
    interval: Duration,
    /// When the last heartbeat was due, by the monotonic clock that schedules them.
    last: Instant,
    /// The time of the last record, so a clock that steps back never makes the model
    /// refuse a heartbeat or the end.
    last_at: Timestamp,
    authority: Option<String>,
    /// Set when there is an authority and its thread could start.
    pusher: Option<push::Pusher>,
    /// What only the end knows, kept for the output: the push warning. The others are said
    /// when they are known.
    warnings: Vec<String>,
    /// Why the first push failed, for the one push warning given at the end.
    push_failed: Option<String>,
    write_warned: bool,
    watched: Vec<Watched>,
    /// When the watched folders were last listed.
    last_scan: Instant,
    /// Each drive and kind of cause already warned of, so a save refused again for the
    /// same kind of reason says nothing more.
    save_warned: SaveWarned,
    /// The folders `watch` made read-only for this session's role: given back when it ends.
    fitted_read_only: Vec<PathBuf>,
}

impl<'a> Recorder<'a> {
    /// Refuses the launch while a session of `role` runs on `mission`; otherwise records
    /// the stale ones as lost and creates the new session, under the store lock, so two
    /// `run` on one clone cannot both pass.
    fn start(
        store: &'a Store,
        mission: Option<MissionId>,
        role: Role,
        interval: NonZeroU64,
        what: &str,
        launching: &Launching,
        round: Option<u8>,
    ) -> Result<Self, Failure> {
        let stored = |err: StoreError| Failure::store(what, &err);
        let writer = crate::write::writer(store)?;
        let mut sessions = Vec::new();
        for each in store.list::<SessionId>().map_err(stored)?.ids {
            // One that cannot be read is left to `list sessions`, which reports it.
            if let Ok(Some(entry)) = store.read::<Session>(each) {
                sessions.push((entry.snapshot, entry.head));
            }
        }
        let now = crate::write::now();
        let snapshots: Vec<Session> = sessions
            .iter()
            .map(|(session, _)| session.clone())
            .collect();
        let lost = match launch(&snapshots, mission, role, now) {
            Launch::Refused {
                running,
                host,
                started_at,
            } => {
                return Err(Failure::new(
                    what,
                    format!(
                        "{running} is running the {role}{}, on {host} since {}",
                        mission.map_or_else(String::new, |mission| format!(" on {mission}")),
                        crate::time::utc(started_at)
                    ),
                    Some(format!(
                        "wait for {running} to end; minifactory show {running}"
                    )),
                ));
            }
            Launch::Allowed { lost } => lost,
        };
        for (session, head) in &sessions {
            if lost.contains(&session.id) {
                let at = now.max(session.last_heartbeat);
                writer
                    .append::<Session>(
                        session.id,
                        Some(*head),
                        &Record::Event(SessionEvent::Lost { at }),
                        role_of(Actor::Human),
                    )
                    .map_err(stored)?;
            }
        }
        let id = writer
            .allocate::<SessionId>(role_of(Actor::Human))
            .map_err(stored)?;
        let session = match mission {
            Some(mission) => Session::start(id, mission, role, host(), now, interval.get()),
            None => Session::for_steward(id, host(), now, interval.get()),
        }
        .map_err(|err| Failure::new(what, err, None))?
        .with_agent_session(
            launching.agent_session().clone(),
            launching.resumed().cloned(),
        );
        let session = match round {
            Some(round) => session.with_round(round),
            None => session,
        };
        // The session's drive is created with it, in the same ref transaction: a session
        // that exists has exactly one (DEC-0052).
        let drive_id = writer
            .allocate::<DriveId>(role_of(Actor::Human))
            .map_err(stored)?;
        let drive = Drive::for_session(drive_id, id.to_string(), id, role);
        let (head, _) = writer
            .create_session_with_drive(&session, &drive, role_of(Actor::Human))
            .map_err(stored)?;
        drop(writer);
        // Restored empty and writable, here and not by `worktree`, which runs before the
        // session exists: the agent finds the folder, and the end save compares against it.
        // Not for the steward's: DEC-0051 closes what it writes, so its drive's folder is
        // neither restored nor watched and nothing is saved into it.
        if mission.is_some()
            && let Err(failure) = crate::drive::restore_folder(store, &drive, role, false, |err| {
                Failure::store(what, &err)
            })
        {
            warn_now(&one_line(&format!(
                "the drive {drive_id} of {id} is not restored: {failure}"
            )));
        }
        let authority = store.authority();
        let mut recorder = Self {
            store,
            id,
            role,
            head,
            interval: Duration::from_secs(interval.get()),
            last: Instant::now(),
            last_at: now,
            pusher: None,
            authority,
            warnings: Vec::new(),
            push_failed: None,
            write_warned: false,
            watched: Vec::new(),
            last_scan: Instant::now(),
            save_warned: SaveWarned::default(),
            fitted_read_only: Vec::new(),
        };
        recorder.pusher = recorder.pusher();
        recorder.push();
        // The first heartbeat is an interval after the spawn.
        recorder.last = Instant::now();
        Ok(recorder)
    }

    /// The thread that pushes to the authority. A `Store` cannot move to another thread
    /// (its repository holds `Rc`s), so each push opens its own handle on the same
    /// repository, there: a matter of milliseconds beside a push. `None`, with the push
    /// warning, when the thread cannot start.
    fn pusher(&mut self) -> Option<push::Pusher> {
        let authority = self.authority.clone()?;
        let dir = self
            .store
            .workdir()
            .unwrap_or_else(|| self.store.common_dir())
            .to_path_buf();
        let session = self.id;
        let started = push::Pusher::spawn(move |full| {
            Store::open(&dir)
                .and_then(|own| {
                    // After a drive save, the drive's refs go too (DEC-0020). Otherwise
                    // the session's ref alone, and its log's once it has one: a ref
                    // diverged elsewhere must not stop a heartbeat (NB-0084).
                    if full {
                        own.push(&authority)
                    } else {
                        own.push_session(&authority, session)
                    }
                })
                .map_err(|err| err.to_string())
        });
        match started {
            Ok(pusher) => Some(pusher),
            Err(err) => {
                self.push_warning(&format!("cannot start the thread that pushes: {err}"));
                None
            }
        }
    }

    /// Says at once what `folder` holds that its last restore did not: only the start of
    /// the watch can tell it from the agent's work, and the end save records both as this
    /// session's.
    fn warn_unsaved(&self, id: DriveId, folder: &Path) {
        let unsaved = crate::drive::restored_at(self.store, id)
            .map_err(|failure| failure.to_string())
            .and_then(|since| {
                crate::drive::unsaved(self.store, folder, since).map_err(|err| err.to_string())
            });
        match unsaved {
            Ok(paths) if paths.is_empty() => {}
            Ok(paths) => {
                let shown = paths
                    .iter()
                    .take(UNSAVED_SHOWN)
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join(", ");
                let more = match paths.len().saturating_sub(UNSAVED_SHOWN) {
                    0 => String::new(),
                    left => format!(" and {left} more"),
                };
                warn_now(&one_line(&format!(
                    "{id} holds changes never saved before {}: {shown}{more}; its end save records them as the {}'s; minifactory drive status {id} lists them",
                    self.id, self.role
                )));
            }
            Err(cause) => warn_now(&one_line(&format!(
                "cannot tell whether {id} holds changes never saved: {cause}"
            ))),
        }
    }

    /// Watches the mission's own drive and the drives it declares, each one the
    /// session's role may write. What their folders hold now is no change.
    fn watch(&mut self, mission: &Mission) {
        let mut ids: Vec<DriveId> = mission.drive.into_iter().collect();
        for id in &mission.drives {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
        // The drive of the mission's initiative (DEC-0048), whose writers the session's
        // role and mission decide (DEC-0047).
        if let Some(initiative) = mission.initiative {
            match self.store.initiative_drive(initiative) {
                Ok(Some(id)) if !ids.contains(&id) => ids.push(id),
                Ok(Some(_) | None) => {}
                Err(err) => warn_now(&one_line(&format!(
                    "the drive of {initiative} is not watched by {}: cannot find it: {err}",
                    self.id
                ))),
            }
        }
        // The drives of the sessions of this mission, after the initiative's: the
        // session's own is writable and watched, an earlier session's is read-only and
        // not (DEC-0047).
        match self.store.session_drives(mission.id) {
            Ok(found) => {
                for id in found {
                    if !ids.contains(&id) {
                        ids.push(id);
                    }
                }
            }
            Err(err) => warn_now(&one_line(&format!(
                "the drives of the sessions of {} are not watched by {}: cannot find them: {err}",
                mission.id, self.id
            ))),
        }
        for id in ids {
            let drive = match self.store.read::<Drive>(id) {
                Ok(Some(entry)) => entry.snapshot,
                Ok(None) => {
                    warn_now(&format!(
                        "{id} is not watched by {}: it does not exist",
                        self.id
                    ));
                    continue;
                }
                Err(err) => {
                    warn_now(&one_line(&format!(
                        "{id} is not watched by {}: cannot read it: {err}",
                        self.id
                    )));
                    continue;
                }
            };
            // The session before this one in the worktree may have been a reader, whose
            // restore left the folder read-only (NB-0225): each role gets its own access.
            let may_save = drive.may_save_from(self.role, Some(self.id), mission.initiative);
            if let Ok(folder) = crate::drive::folder(self.store, id)
                && folder.is_dir()
            {
                match minifactory_store::fit_folder(&folder, !may_save) {
                    Ok(()) if !may_save => self.fitted_read_only.push(folder),
                    Ok(()) => {}
                    Err(err) => warn_now(&one_line(&format!(
                        "{id} keeps the access its last restore gave: {err}"
                    ))),
                }
            }
            if !may_save {
                continue;
            }
            let folder = match crate::drive::folder(self.store, id) {
                Ok(folder) => folder,
                Err(failure) => {
                    warn_now(&one_line(&format!(
                        "{id} is not watched by {}: {failure}",
                        self.id
                    )));
                    continue;
                }
            };
            if folder.exists() {
                self.warn_unsaved(id, &folder);
            }
            // A folder that cannot be listed now counts as absent: once it can, it is a
            // change, and it is saved.
            let listing = watch::list(&folder).ok().flatten();
            self.watched.push(Watched {
                id,
                folder,
                watch: watch::Watch::new(listing),
            });
        }
        self.last_scan = Instant::now();
    }

    /// Between two checks of the agent: the heartbeat, when it is due, and the save of
    /// each watched folder whose writing stopped.
    fn tick(&mut self) {
        self.heartbeat();
        self.scan();
        self.push_failures();
    }

    fn heartbeat(&mut self) {
        let now = Instant::now();
        if !heartbeat_due(self.last, self.interval, now) {
            return;
        }
        // Set before the write, so a write that fails is tried at the next interval, not
        // at every check.
        self.last = now;
        let at = self.at();
        self.write(SessionEvent::Heartbeat { at }, "a heartbeat");
    }

    fn scan(&mut self) {
        let now = Instant::now();
        // A push holds the store lock only while it reads the refs, so a save here
        // never waits for one, whatever the pusher is doing.
        if self.watched.is_empty() || !watch::scan_due(self.last_scan, now) {
            return;
        }
        self.last_scan = now;
        let mut due = Vec::new();
        let mut unlisted = Vec::new();
        for each in &mut self.watched {
            match watch::list(&each.folder) {
                Ok(listing) => {
                    each.watch.observe(listing, now);
                }
                // Judged again at the next scan; the end save reads the folder anyway.
                Err(err) => unlisted.push((
                    each.id,
                    format!("cannot list {}: {err}", each.folder.display()),
                )),
            }
            if each.watch.due(now) {
                each.watch.attempted();
                due.push(each.id);
            }
        }
        for (id, cause) in unlisted {
            self.save_warning(id, SaveCause::Listing, &cause);
        }
        if due.is_empty() {
            return;
        }
        let message = format!("{} while running", self.id);
        if self.save(&due, &message) {
            self.push_save();
        }
    }

    /// Saves the folders of `ids` as the session's role; whether a commit was written.
    fn save(&mut self, ids: &[DriveId], message: &str) -> bool {
        let store = self.store;
        let writer = match store.writer() {
            Ok(writer) => writer,
            Err(err) => {
                let cause = err.to_string();
                for id in ids {
                    self.save_warning(*id, SaveCause::Writer, &cause);
                }
                return false;
            }
        };
        let mut written = false;
        for id in ids {
            if self.has_nothing_to_save(*id) {
                continue;
            }
            match crate::drive::save_folder_classed(&writer, *id, Actor::Agent(self.role), message)
            {
                Ok(saved) => {
                    written |= saved.written;
                    self.save_warned.saved(*id);
                }
                Err((class, failure)) => {
                    self.save_warning(*id, SaveCause::Save(class), &failure.to_string());
                }
            }
        }
        written
    }

    /// Whether `id` was never saved and its folder holds nothing: the session that writes
    /// nothing leaves the drive it was created with, with no content ref (DEC-0052). A
    /// drive that cannot be told is left to the save, which says why it fails.
    fn has_nothing_to_save(&self, id: DriveId) -> bool {
        let store = self.store;
        let Ok(None) = crate::drive::restored_at(store, id) else {
            return false;
        };
        let Ok(folder) = crate::drive::folder(store, id) else {
            return false;
        };
        crate::drive::unsaved(store, &folder, None).is_ok_and(|paths| paths.is_empty())
    }

    /// One warning per drive and kind of cause, until a save of the drive succeeds.
    fn save_warning(&mut self, id: DriveId, kind: SaveCause, cause: &str) {
        if self.save_warned.first(id, kind) {
            warn_now(&format!(
                "{id} not saved by {}: {}",
                self.id,
                one_line(cause)
            ));
        }
    }

    /// Saves every watched folder that exists and pushes, then writes the end: a reader
    /// that sees the session ended sees its drives saved. The end save's push is waited
    /// for before the end is written, so the authority gets the end in a later push. That
    /// wait and the last push share [`LAST_PUSH`].
    fn end(&mut self, how: Ending) {
        let limit = Instant::now().checked_add(LAST_PUSH);
        let existing: Vec<DriveId> = self
            .watched
            .iter()
            .filter(|each| each.folder.is_dir())
            .map(|each| each.id)
            .collect();
        if !existing.is_empty() {
            let message = format!("{} at its end", self.id);
            if self.save(&existing, &message) {
                self.push_save();
                if let (Some(pusher), Some(limit)) = (&self.pusher, limit) {
                    pusher.wait(limit);
                }
            }
        }
        self.write_end(how);
        self.give_folders_back();
        self.finish(limit);
    }

    /// Makes the folders `watch` made read-only writable again, so the human finds them
    /// so between sessions (NB-0227). The next session fits its own access.
    fn give_folders_back(&mut self) {
        for folder in std::mem::take(&mut self.fitted_read_only) {
            if folder.is_dir()
                && let Err(err) = minifactory_store::fit_folder(&folder, false)
            {
                warn_now(&one_line(&format!(
                    "{} stays read-only: {err}",
                    folder.display()
                )));
            }
        }
    }

    /// Records the end and keeps the session's log in the same write (DEC-0044): both
    /// refs move in one transaction under one hold of the store lock, so a reader sees
    /// the end with its log or neither. The agent's output is all in the file by now. A
    /// session with no file or an empty one gets no log ref, and that is no fault. When
    /// the combined write fails, the end is still recorded alone, as before, and the
    /// log's absence is one warning: a session is never left running for want of its
    /// log. The push the write asks for sends the session's ref and its log's.
    fn write_end(&mut self, how: Ending) {
        let at = self.at();
        let event = SessionEvent::Ended { at, how };
        let store = self.store;
        let id = self.id;
        let path = crate::logs::path(store.common_dir(), id);
        let written = store.end_session_with_log(
            id,
            self.head,
            event.clone(),
            &path,
            role_of(Actor::Human),
            self.role,
        );
        match written {
            Ok((head, kept)) => {
                self.head = head;
                self.last_at = at;
                if let LogKept::Unreadable { file, cause } = kept {
                    warn_now(&one_line(&format!(
                        "cannot read the log {} to keep it in the store: {cause}; minifactory logs {id} will not find it in another clone",
                        file.display()
                    )));
                }
                self.push();
            }
            Err(err) => {
                warn_now(&one_line(&format!(
                    "cannot keep the log of {id} in the store: {err}; minifactory logs {id} will not find it in another clone"
                )));
                self.write(event, "its end");
            }
        }
    }

    /// Waits for the last push until `limit`, then warns of what may not have reached
    /// the authority.
    fn finish(&mut self, limit: Option<Instant>) {
        let left = limit.map_or(LAST_PUSH, |limit| {
            limit.saturating_duration_since(Instant::now())
        });
        // With no thread, nothing is waited for; a thread that could not start was
        // recorded as a failed push.
        let complete = self
            .pusher
            .as_mut()
            .is_none_or(|pusher| pusher.finish(left));
        self.push_failures();
        let authority = self.authority.as_deref().unwrap_or_default();
        let id = self.id;
        let seconds = LAST_PUSH.as_secs();
        // One warning for everything the authority may lack, however many pushes failed.
        let warning = match (&self.push_failed, complete) {
            (None, true) => return,
            (Some(why), true) => format!(
                "cannot push {id} to {authority}: {why}; it is recorded here, and minifactory sync sends it"
            ),
            (Some(why), false) => format!(
                "cannot push {id} to {authority}: {why}, and its last push did not end within {seconds} seconds; it is recorded here, and minifactory sync sends it"
            ),
            (None, false) => format!(
                "the last push of {id} to {authority} did not end within {seconds} seconds, so the authority may lack its latest records and drive saves; they are recorded here, and minifactory sync sends them"
            ),
        };
        self.warnings.push(warning);
    }

    fn at(&self) -> Timestamp {
        crate::write::now().max(self.last_at)
    }

    fn write(&mut self, event: SessionEvent, what: &str) {
        let at = match event {
            SessionEvent::Heartbeat { at }
            | SessionEvent::Ended { at, .. }
            | SessionEvent::Lost { at } => at,
        };
        // One record on the session's own ref, moved by compare-and-swap: it needs no
        // store lock, so another writer of this repository never holds it up.
        let written = self.store.append::<Session>(
            self.id,
            Some(self.head),
            &Record::Event(event),
            role_of(Actor::Human),
        );
        match written {
            Ok(head) => {
                self.head = head;
                self.last_at = at;
                self.push();
            }
            Err(err) => {
                if !self.write_warned {
                    self.write_warned = true;
                    warn_now(&one_line(&format!(
                        "cannot record {what} of {}: {err}",
                        self.id
                    )));
                }
            }
        }
    }

    /// Best effort, as for drives: the session is recorded here whatever the authority
    /// says, and a later `sync` sends it. Asks for a push and never waits for it.
    fn push(&mut self) {
        if let Some(pusher) = &self.pusher {
            pusher.request();
        }
        self.push_failures();
    }

    /// [`Self::push`] for a push that must send what a drive save wrote.
    fn push_save(&mut self) {
        if let Some(pusher) = &self.pusher {
            pusher.request_save();
        }
        self.push_failures();
    }

    /// The pushes that failed since the last call: one warning for the whole session.
    fn push_failures(&mut self) {
        let Some(pusher) = &self.pusher else {
            return;
        };
        if let Some(why) = pusher.failures().first() {
            self.push_warning(why);
        }
    }

    fn push_warning(&mut self, why: &str) {
        if self.push_failed.is_none() {
            self.push_failed = Some(one_line(why));
        }
    }
}

/// A message on one line, whatever its source printed.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The instant `timeout` seconds from now, refused when the clock cannot hold it, so no
/// session is left behind by an addition that overflows.
fn deadline(timeout: Option<NonZeroU64>, what: &str) -> Result<Option<Instant>, Failure> {
    let Some(seconds) = timeout else {
        return Ok(None);
    };
    Instant::now()
        .checked_add(Duration::from_secs(seconds.get()))
        .map(Some)
        .ok_or_else(|| {
            Failure::new(
                what,
                format!("--timeout {seconds} is past what this system's clock can hold"),
                Some("give --timeout a smaller number of seconds".to_owned()),
            )
        })
}

/// Whether the phase's deadline leaves time to launch again. No deadline always does.
fn time_left(deadline: Option<Instant>, now: Instant) -> bool {
    deadline.is_none_or(|deadline| now < deadline)
}

fn dry_run(id: Option<MissionId>, plan: &LaunchPlan, answers: Option<&str>) -> Output {
    let (name, value) = plan.environment();
    let arguments = plan
        .args
        .iter()
        .map(|arg| format!("{arg:?}"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut lines = vec![
        format!("command: {}", plan.program),
        format!("arguments: {arguments}"),
        format!("environment: {name}={value}"),
    ];
    let mut environment = serde_json::Map::new();
    environment.insert(name.to_owned(), json!(value));
    if let Some(answers) = answers {
        lines.push(format!("environment: {ANSWERS_VAR}={answers}"));
        environment.insert(ANSWERS_VAR.to_owned(), json!(answers));
    }
    Output::new(
        lines,
        json!({
            "mission": id.map(|id| id.to_string()),
            "role": plan.role.as_str(),
            "command": plan.program,
            "arguments": plan.args,
            "environment": environment,
        }),
    )
}

pub mod push;
pub mod watch;

#[cfg(test)]
mod tests;
