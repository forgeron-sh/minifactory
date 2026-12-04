//! The list of projects: `projects.toml` in the user's configuration directory.

use std::path::{Path, PathBuf};

use toml::Value;

use crate::failure::Failure;
use crate::run::{CONFIG, ConfigVars, Platform, config_location};

/// The file name, beside `agent.toml`.
pub const FILE: &str = "projects.toml";

const EXAMPLE: &str = "[[projects]] then path = \"/home/me/src/app\" (an absolute path to a directory inside the repository), and optionally name = \"app\"";

/// One project of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
}

/// Where `projects.toml` is: the directory of `agent.toml`, with this file's name. Built
/// as text on Windows, so the form keeps `\` on any host.
pub fn location(platform: Platform, vars: &ConfigVars<'_>) -> Result<PathBuf, String> {
    location_of(platform, vars, FILE)
}

/// Where the file `name` is, beside `agent.toml`: `projects.toml` and `views.toml` are
/// placed by one rule.
pub fn location_of(
    platform: Platform,
    vars: &ConfigVars<'_>,
    name: &str,
) -> Result<PathBuf, String> {
    let agent = config_location(platform, vars)?;
    match platform {
        Platform::Unix => Ok(agent.with_file_name(name)),
        Platform::Windows => {
            let text = agent
                .to_str()
                .ok_or_else(|| "the configuration directory is not valid UTF-8".to_owned())?;
            let directory = text
                .strip_suffix(CONFIG)
                .ok_or_else(|| "the configuration file has an unexpected name".to_owned())?;
            Ok(PathBuf::from(format!("{directory}{name}")))
        }
    }
}

/// The location from this process's environment.
pub fn path() -> Result<PathBuf, Failure> {
    placed(FILE, location)
}

/// The location of the file `name` beside `agent.toml`, from this process's environment.
pub fn path_of(name: &str) -> Result<PathBuf, Failure> {
    placed(name, |platform, vars| location_of(platform, vars, name))
}

fn placed(
    name: &str,
    place: impl FnOnce(Platform, &ConfigVars<'_>) -> Result<PathBuf, String>,
) -> Result<PathBuf, Failure> {
    let xdg_config_home = std::env::var_os("XDG_CONFIG_HOME");
    let home = std::env::var_os("HOME");
    let appdata = std::env::var_os("APPDATA");
    let vars = ConfigVars {
        xdg_config_home: xdg_config_home.as_deref(),
        home: home.as_deref(),
        appdata: appdata.as_deref(),
    };
    place(Platform::CURRENT, &vars).map_err(|why| {
        let fix = match Platform::CURRENT {
            Platform::Unix => "set HOME, or XDG_CONFIG_HOME, to an absolute path",
            Platform::Windows => "set APPDATA to an absolute path",
        };
        Failure::new(format!("cannot place {name}"), why, Some(fix.to_owned()))
    })
}

/// The refusal of a file that is not there: its path, and the format.
pub fn missing(file: &Path) -> Failure {
    Failure::new(
        format!("cannot use {}", file.display()),
        "the file does not exist",
        Some(format!("create it with {EXAMPLE}")),
    )
}

/// Reads the list from the file at `file`.
pub fn load(file: &Path) -> Result<Vec<Project>, Failure> {
    match std::fs::read_to_string(file) {
        Ok(text) => parse(&text, file),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Err(missing(file)),
        Err(err) => Err(Failure::new(
            format!("cannot read {}", file.display()),
            err,
            None,
        )),
    }
}

/// The projects `text` lists, in file order; `file` names the file in every refusal.
pub fn parse(text: &str, file: &Path) -> Result<Vec<Project>, Failure> {
    let refuse = |why: String, fix: Option<String>| {
        Failure::new(format!("cannot use {}", file.display()), why, fix)
    };
    let table: toml::Table = text
        .parse()
        .map_err(|err: toml::de::Error| refuse(format!("is not valid TOML: {err}"), None))?;
    if let Some(key) = table.keys().find(|key| key.as_str() != "projects") {
        return Err(refuse(
            format!("unknown key {key:?}, only projects is read"),
            Some(format!("write {EXAMPLE}")),
        ));
    }
    let entries = match table.get("projects") {
        None => &[][..],
        Some(Value::Array(entries)) => entries,
        Some(_) => {
            return Err(refuse(
                "projects must be an array of tables".to_owned(),
                Some(format!("write {EXAMPLE}")),
            ));
        }
    };
    if entries.is_empty() {
        return Err(refuse(
            "it lists no project".to_owned(),
            Some(format!("write {EXAMPLE}")),
        ));
    }
    let mut projects: Vec<Project> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let number = index + 1;
        let Value::Table(entry) = entry else {
            return Err(refuse(
                format!("project {number}: each project is a table"),
                Some(format!("write {EXAMPLE}")),
            ));
        };
        if let Some(key) = entry
            .keys()
            .find(|key| !matches!(key.as_str(), "path" | "name"))
        {
            return Err(refuse(
                format!("project {number}: unknown key {key:?}, only path and name are read"),
                None,
            ));
        }
        let text_of = |key: &str| match entry.get(key) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err(refuse(
                format!("project {number}: {key} must be a string"),
                None,
            )),
        };
        let path = text_of("path")?
            .ok_or_else(|| refuse(format!("project {number}: path is required"), None))?;
        let path = PathBuf::from(path);
        if !path.is_absolute() {
            return Err(refuse(
                format!(
                    "project {number}: path {:?} is not absolute",
                    path.display().to_string()
                ),
                Some("write the full path of a directory inside the repository".to_owned()),
            ));
        }
        let name = match text_of("name")? {
            Some(name) => name,
            None => path.file_name().map_or_else(
                || path.display().to_string(),
                |last| last.to_string_lossy().into_owned(),
            ),
        };
        if let Some(first) = projects.iter().find(|known| known.name == name) {
            return Err(refuse(
                format!(
                    "two projects are named {name:?}: {} and {}",
                    first.path.display(),
                    path.display()
                ),
                Some("give one of them another name = \"...\"".to_owned()),
            ));
        }
        projects.push(Project { name, path });
    }
    Ok(projects)
}
