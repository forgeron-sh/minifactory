//! `minifactory run` (DEC-0110) is a request to the server, and the rest of this module is
//! what the screens read: whose turn a mission is, the configuration of `agent.toml` and
//! whether each role could be launched by a runner (DEC-0013).

use std::ffi::OsStr;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};

use crate::actor::{Actor, require_human};
use crate::state::Store;
use anyhow::Result;
use minifactory_model::review::{DefectRuns, Stage};
use minifactory_model::{
    Difficulty, HumanForm, MissionId, ModelName, Question, QuestionState, Role, Session, SessionId,
};
use minifactory_protocol::{Release, Waiting};
use minifactory_store::StoreError;
use minifactory_store::layout::LOCAL_DIR;

use crate::failure::Failure;
use crate::output::Output;

mod named;

pub use named::AgentFile;

/// `run MIS-ID...` and `run --triage` (DEC-0110): the request for a runner of the server.
/// Nothing runs on this machine. The server releases the jobs it holds for these missions
/// (under `dispatch = manual`, or any job still waiting) and says where each one waits; a
/// runner that is free takes it from there.
pub fn request(ids: &[String], triage: bool) -> Result<Output> {
    let mut missions = Vec::new();
    for id in ids {
        missions.push(id.parse::<MissionId>().map_err(|err| {
            Failure::new(
                format!("cannot ask for a run of {id}"),
                err,
                Some("minifactory run <MIS-ID>".to_owned()),
            )
            .usage_error()
        })?);
    }
    let what = if triage {
        "cannot ask for a triage session".to_owned()
    } else {
        format!("cannot ask for a run of {}", ids.join(", "))
    };
    require_human(Actor::from_env()?, "run")?;
    let released = crate::init::open()?
        .client()
        .map_err(|err| Failure::store(&what, &err))?
        .release(&Release { missions, triage })
        .map_err(|err| Failure::new(&what, err, Some("minifactory list missions".to_owned())))?;
    if !released.none.is_empty() {
        let none: Vec<String> = released.none.iter().map(ToString::to_string).collect();
        return Err(Failure::new(
            &what,
            format!("the flow calls for no session on {} now", none.join(", ")),
            Some(format!("minifactory show {}", none.join(" "))),
        )
        .into());
    }
    let lines: Vec<String> = released.waiting.iter().map(waits).collect();
    let jobs: Vec<serde_json::Value> = released
        .waiting
        .iter()
        .map(|job| {
            serde_json::json!({
                "job": job.job,
                "mission": job.mission.map(|mission| mission.to_string()),
                "role": job.role,
                "state": job.state,
                "ahead": job.ahead,
            })
        })
        .collect();
    if lines.is_empty() {
        return Ok(Output::new(
            vec!["no job waits for a runner".to_owned()],
            serde_json::json!({ "jobs": jobs }),
        ));
    }
    Ok(Output::new(lines, serde_json::json!({ "jobs": jobs })))
}

/// One line of where a job waits.
fn waits(job: &Waiting) -> String {
    let who = job
        .mission
        .map_or_else(|| "project".to_owned(), |mission| mission.to_string());
    let place = match job.state.as_str() {
        "leased" => "a runner has it".to_owned(),
        _ if job.ahead == 0 => "next for a runner".to_owned(),
        _ => format!("{} jobs ahead", job.ahead),
    };
    format!("{who} {} job {} {}: {place}", job.role, job.job, job.state)
}

/// The variable that gives the agent its session's identifier, beside the role marker.
pub const SESSION_VAR: &str = "MINIFACTORY_SESSION";

/// The agent configuration file, under `minifactory` in the user's configuration directory.
pub const CONFIG: &str = "agent.toml";

/// What a configuration looks like, for the fix of a failure.
const CONFIG_FORMAT: &str = "write command = [\"<program>\", \"<argument>\", …] and prompt = \"<text using {mission}, {role}, {difficulty}, {model} and {agent_session}>\", optionally a [models] table with author, reviewer and fixer, each a model name or a table of low, medium and high, and steward, a model name";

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
            Role::Coder | Role::Steward | Role::Policy | Role::Human(HumanForm::Terminal) => None,
        }
    }
}

/// What `[review]` of `agent.toml` holds (DEC-0086): how many defect runs a difficulty gets,
/// and the model of each stage. A stage with no model runs on the machine's own choice.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReviewConfig {
    pub defect_runs: DefectRuns,
    contract: Option<ModelEntry>,
    defect: Option<ModelEntry>,
    verify: Option<ModelEntry>,
}

impl ReviewConfig {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the runner that launches the stages is MIS-0167")
    )]
    pub const fn model(&self, stage: Stage, difficulty: Difficulty) -> Option<&ModelName> {
        let entry = match stage {
            Stage::Contract => self.contract.as_ref(),
            Stage::Defect => self.defect.as_ref(),
            Stage::Verifier => self.verify.as_ref(),
        };
        match entry {
            None => None,
            Some(ModelEntry::Any(name)) => Some(name),
            Some(ModelEntry::ByDifficulty { low, medium, high }) => Some(match difficulty {
                Difficulty::Low => low,
                Difficulty::Medium => medium,
                Difficulty::High => high,
            }),
        }
    }

    fn parse(table: &toml::Table) -> Result<Self, ConfigIssue> {
        let mut review = Self::default();
        for (word, value) in table {
            let key = format!("review.{word}");
            let slot = match word.as_str() {
                "defect_runs" => {
                    review.defect_runs = defect_runs(&key, value)?;
                    continue;
                }
                "contract" => &mut review.contract,
                "defect" => &mut review.defect,
                "verify" => &mut review.verify,
                _ => {
                    return Err(ConfigIssue::key(
                        &key,
                        "is unknown: only defect_runs, contract, defect and verify are read",
                    ));
                }
            };
            *slot = Some(ModelEntry::parse(&key, value)?);
        }
        Ok(review)
    }
}

/// `{ low, medium, high }`, each from 1 to 3.
fn defect_runs(key: &str, value: &toml::Value) -> Result<DefectRuns, ConfigIssue> {
    let table = match value {
        toml::Value::Table(table) => table,
        toml::Value::Integer(runs) => {
            let runs = u32::try_from(*runs).unwrap_or(u32::MAX);
            return DefectRuns::new(runs, runs, runs)
                .map_err(|err| ConfigIssue::key(key, err.to_string()));
        }
        other => {
            return Err(ConfigIssue::key(
                key,
                format!(
                    "must be a number, or a table with low, medium and high, not a {}",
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
            key,
            format!("has {other}: only low, medium and high are read"),
        ));
    }
    let level = |word: &str| match table.get(word) {
        Some(toml::Value::Integer(runs)) => Ok(u32::try_from(*runs).unwrap_or(u32::MAX)),
        Some(other) => Err(ConfigIssue::key(
            key,
            format!("{word} must be a whole number, not a {}", other.type_str()),
        )),
        None => Err(ConfigIssue::key(
            key,
            format!("is missing {word}: a table gives low, medium and high"),
        )),
    };
    DefectRuns::new(level("low")?, level("medium")?, level("high")?)
        .map_err(|err| ConfigIssue::key(key, err.to_string()))
}

/// What `agent.toml` holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentConfig {
    /// The model of the roles whose model is not the mission's.
    pub models: Models,
    /// The stages of the review.
    pub review: ReviewConfig,
    /// The program, then its arguments; never empty.
    pub command: Vec<String>,
    /// The program and arguments that resume an agent session, when the agent can
    /// (DEC-0045): like `command`, with `{agent_session}` naming the session to resume.
    pub resume: Option<Vec<String>>,
    /// The template of the prompt, given to the program as its last argument.
    pub prompt: String,
    /// How often a running session writes its heartbeat.
    pub heartbeat_seconds: NonZeroU64,
    /// The folder, inside a worktree, where the agent tool reads skills from.
    pub skills: Option<String>,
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
    /// The fix when it is not in the file.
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

/// `text` as a TOML table, a syntax error naming its line.
fn toml_table(text: &str) -> Result<toml::Table, ConfigIssue> {
    text.parse().map_err(|err: toml::de::Error| {
        let line = err.span().map_or_else(String::new, |span| {
            format!("line {}: ", line_of(text, span.start))
        });
        ConfigIssue {
            key: None,
            why: format!("{line}{}", err.message()),
            fix: None,
        }
    })
}

/// The folder of an agent's skills: it is written into the worktree, so a path that
/// leaves it is refused.
fn skills_folder(folder: &str) -> Result<String, ConfigIssue> {
    let path = Path::new(folder);
    let inside = path
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)));
    if folder.is_empty() || !inside {
        return Err(ConfigIssue::key(
            "skills",
            format!("must be a folder inside the worktree, such as .claude/skills, not {folder:?}"),
        ));
    }
    // Rebuilt from its parts, so a trailing slash cannot reach an exclusion line.
    let parts: Vec<_> = path
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect();
    Ok(parts.join("/"))
}

impl AgentConfig {
    /// Reads the configuration. Each key is checked by hand rather than through serde,
    /// so a failure names the key at fault, not only the line.
    #[cfg(test)]
    pub fn parse(text: &str) -> Result<Self, ConfigIssue> {
        Self::from_table(&toml_table(text)?)
    }

    /// The configuration a table holds: the whole file in the top-level form, or one
    /// `[agents.<name>]` table.
    fn from_table(table: &toml::Table) -> Result<Self, ConfigIssue> {
        if let Some(unknown) = table.keys().find(|key| {
            !matches!(
                key.as_str(),
                "command"
                    | "resume"
                    | "prompt"
                    | "heartbeat_seconds"
                    | "skills"
                    | "models"
                    | "review"
            )
        }) {
            return Err(ConfigIssue::key(
                unknown,
                "is unknown: only command, resume, prompt, heartbeat_seconds, skills, models and review are read",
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
        let skills = match table.get("skills") {
            None => None,
            Some(toml::Value::String(folder)) => Some(skills_folder(folder)?),
            Some(other) => {
                return Err(ConfigIssue::key(
                    "skills",
                    format!("must be a string, not a {}", other.type_str()),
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
        let review = match table.get("review") {
            None => ReviewConfig::default(),
            Some(toml::Value::Table(review)) => ReviewConfig::parse(review)?,
            Some(other) => {
                return Err(ConfigIssue::key(
                    "review",
                    format!("must be a table, not a {}", other.type_str()),
                ));
            }
        };
        Ok(Self {
            models,
            review,
            command,
            resume,
            prompt,
            heartbeat_seconds,
            skills,
        })
    }
}

pub use minifactory_model::schedule::{Turn, turn};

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

/// The machine's name as the system gave it, or `unknown`: the host is free text that
/// tells a human where a session runs, never an identity.
pub fn host_name(raw: Option<&str>) -> String {
    raw.map(str::trim)
        .filter(|name| !name.is_empty())
        .map_or_else(|| "unknown".to_owned(), str::to_owned)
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

/// The names of the agents `agent.toml` declares: none when the file is missing, so a pool
/// naming an agent is refused with that said.
pub(crate) fn declared_agents(what: &str) -> Result<Vec<String>, Failure> {
    let path = crate::overview::projects::path_of(CONFIG)?;
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(Failure::new(
                what,
                format!("cannot read {}: {err}", path.display()),
                Some(format!("make {} a readable file", path.display())),
            ));
        }
    };
    let file = AgentFile::parse(&text).map_err(|issue| config_failure(what, &path, &issue))?;
    Ok(file.names().map(str::to_owned).collect())
}

/// The agent `run` uses, as `agent.toml` declares it. None when the file is missing or
/// declares no agent named default: `start` then falls back on the tool this project
/// runs under.
pub(crate) fn default_agent(what: &str) -> Result<Option<AgentConfig>, Failure> {
    let path = crate::overview::projects::path_of(CONFIG)?;
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => {
            return Err(Failure::new(
                what,
                format!("cannot read {}: {err}", path.display()),
                Some(format!("make {} a readable file", path.display())),
            ));
        }
    };
    let file = AgentFile::parse(&text).map_err(|issue| config_failure(what, &path, &issue))?;
    Ok(file.into_default().ok())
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
    AgentFile::parse(&text)
        .and_then(AgentFile::into_default)
        .map_err(|issue| config_failure(what, path, &issue))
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
        Role::Policy | Role::Human(HumanForm::Terminal) => Err(CannotLaunch {
            why: format!("the {role} is not an agent role"),
            fix: None,
        }),
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod named_tests;
