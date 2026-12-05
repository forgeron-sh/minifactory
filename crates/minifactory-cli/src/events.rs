//! `minifactory events`: the events of a project (DEC-0090, DEC-0106).
//!
//! The warehouse is the server's: `events query` asks it. Views are under the user's
//! configuration directory (DEC-0013) and the machine's spool under its data directory.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Result;
use minifactory_events::query::{is_view_name, view_sql};
use minifactory_events::{EventsError, Warehouse};
use minifactory_protocol::EventsTable;
use serde_json::{Value, json};

use crate::failure::Failure;
use crate::output::Output;
use crate::run::{ConfigVars, Platform, config_location, host_name};

pub(crate) mod send;

/// The views every warehouse has; a file of the same name in the views directory wins.
const BUILTIN_VIEWS: &[(&str, &str)] = &[
    ("per_type", include_str!("events/views/per_type.sql")),
    ("per_day", include_str!("events/views/per_day.sql")),
    ("verdicts", include_str!("events/views/verdicts.sql")),
];

/// The names `events query` answers: the builtin views and the files of the user's views
/// directory. Without a configuration directory only the builtin ones exist.
pub(crate) fn known_views() -> Vec<String> {
    let mut names: Vec<String> = BUILTIN_VIEWS
        .iter()
        .map(|(name, _)| (*name).to_owned())
        .collect();
    if let Ok(places) = Places::from_env()
        && let Ok(entries) = std::fs::read_dir(places.views())
    {
        for path in entries.filter_map(|entry| entry.ok().map(|entry| entry.path())) {
            if path.extension().is_some_and(|ext| ext == "sql")
                && let Some(stem) = path.file_stem()
            {
                names.push(stem.to_string_lossy().into_owned());
            }
        }
    }
    names
}

/// `events query <view | sql>`.
pub fn query(target: &str) -> Result<Output> {
    let places = Places::from_env()?;
    let sql = if is_view_name(target) {
        view_sql(target, &places.views(), BUILTIN_VIEWS).map_err(|err| match err {
            EventsError::UnknownView { .. } => Failure::new(
                format!("cannot answer the view {target}"),
                &err,
                Some(format!(
                    "write {}, or use one of {}",
                    places.views().join(format!("{target}.sql")).display(),
                    BUILTIN_VIEWS
                        .iter()
                        .map(|(name, _)| *name)
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
            ),
            other => fail("cannot read the view", &other),
        })?
    } else {
        target.to_owned()
    };
    let store = crate::init::open()?;
    let table = store
        .client()
        .map_err(|err| Failure::store("cannot reach the project server", &err))?
        .events_query(&sql)
        .map_err(|err| Failure::new("cannot answer the query", err, None))?;
    Ok(table_output(&table))
}

fn table_output(table: &EventsTable) -> Output {
    let cell = |value: &Value| match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Bool(_) | Value::Number(_) | Value::Array(_) | Value::Object(_) => value.to_string(),
    };
    let mut lines = vec![table.columns.join("\t")];
    lines.extend(
        table
            .rows
            .iter()
            .map(|row| row.iter().map(cell).collect::<Vec<_>>().join("\t")),
    );
    let rows: Vec<Value> = table
        .rows
        .iter()
        .map(|row| {
            Value::Object(
                table
                    .columns
                    .iter()
                    .cloned()
                    .zip(row.iter().cloned())
                    .collect(),
            )
        })
        .collect();
    Output::new(lines, json!({"columns": table.columns, "rows": rows}))
}

fn fail(what: &str, err: &EventsError) -> Failure {
    Failure::new(what, err, None)
}

pub(crate) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or(0)
}

pub(crate) fn host() -> String {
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

/// The user's directories the warehouse uses.
pub(crate) struct Places {
    config: PathBuf,
    data: PathBuf,
}

impl Places {
    pub(crate) fn from_env() -> Result<Self, Failure> {
        let xdg_config_home = std::env::var_os("XDG_CONFIG_HOME");
        let home = std::env::var_os("HOME");
        let appdata = std::env::var_os("APPDATA");
        let vars = ConfigVars {
            xdg_config_home: xdg_config_home.as_deref(),
            home: home.as_deref(),
            appdata: appdata.as_deref(),
        };
        let fix = || match Platform::CURRENT {
            Platform::Unix => "set HOME, or XDG_CONFIG_HOME and XDG_DATA_HOME, to an absolute path",
            Platform::Windows => "set APPDATA and LOCALAPPDATA to an absolute path",
        };
        let config = config_location(Platform::CURRENT, &vars).map_err(|why| {
            Failure::new(
                "cannot find the configuration directory",
                why,
                Some(fix().to_owned()),
            )
        })?;
        // `config_location` names agent.toml in the directory.
        let config = config.parent().map(Path::to_path_buf).unwrap_or(config);
        let xdg_data_home = std::env::var_os("XDG_DATA_HOME");
        let local_appdata = std::env::var_os("LOCALAPPDATA");
        let data = data_location(
            Platform::CURRENT,
            xdg_data_home.as_deref(),
            home.as_deref(),
            local_appdata.as_deref(),
        )
        .ok_or_else(|| {
            Failure::new(
                "cannot find the data directory",
                "no absolute path to place it under",
                Some(fix().to_owned()),
            )
        })?;
        Ok(Self { config, data })
    }

    /// The user's data directory, where the project caches live.
    pub(crate) fn data(&self) -> &Path {
        &self.data
    }

    pub(crate) fn warehouse(&self) -> Warehouse {
        Warehouse::new(self.data.join("events"))
    }

    /// The events of this machine for one project, not yet acknowledged by its server.
    pub(crate) fn spool(&self, slug: &str) -> PathBuf {
        self.data.join("spool").join(slug)
    }

    fn views(&self) -> PathBuf {
        self.config.join("views")
    }
}

/// The user's data directory for Minifactory: `$XDG_DATA_HOME/minifactory` when it is
/// absolute, else `$HOME/.local/share/minifactory`; `%LOCALAPPDATA%\minifactory` on
/// Windows.
fn data_location<'a>(
    platform: Platform,
    xdg_data_home: Option<&'a OsStr>,
    home: Option<&'a OsStr>,
    local_appdata: Option<&'a OsStr>,
) -> Option<PathBuf> {
    let absolute = |value: Option<&'a OsStr>| {
        value.filter(|value| match platform {
            Platform::Unix => value.as_encoded_bytes().first() == Some(&b'/'),
            Platform::Windows => {
                Path::new(value).is_absolute() || value.as_encoded_bytes().get(1) == Some(&b':')
            }
        })
    };
    match platform {
        Platform::Unix => absolute(xdg_data_home)
            .map(|xdg| Path::new(xdg).join("minifactory"))
            .or_else(|| {
                absolute(home).map(|home| {
                    Path::new(home)
                        .join(".local")
                        .join("share")
                        .join("minifactory")
                })
            }),
        Platform::Windows => absolute(local_appdata).map(|dir| Path::new(dir).join("minifactory")),
    }
}

#[cfg(test)]
mod tests;
