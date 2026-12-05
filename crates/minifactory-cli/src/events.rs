//! `minifactory events`: the local warehouse of events (DEC-0090).
//!
//! The warehouse is under the user's data directory and its sources, views and alert
//! rules under the user's configuration directory (DEC-0013): none of it is in the
//! repository or the store.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use minifactory_events::alert::{self, Rule};
use minifactory_events::cli_source::CliAdapter;
use minifactory_events::compact::CONTENT_DAYS;
use minifactory_events::git_source::{GitAdapter, LOG_ARGS};
use minifactory_events::query::{Table, is_view_name, view_sql};
use minifactory_events::scrub::{Scrubber, load_key};
use minifactory_events::source::{Adapter, SourceKind, Sources, Stamp, ingest as run_source};
use minifactory_events::spool::{Sink, Spool};
use minifactory_events::transcript_source::TranscriptAdapter;
use minifactory_events::write::Writer;
use minifactory_events::{EventsError, Warehouse};
use serde_json::{Value, json};

use crate::failure::Failure;
use crate::output::Output;
use crate::run::{ConfigVars, Platform, config_location, host_name};

pub(crate) mod send;

use send::Target;

/// The views every warehouse has; a file of the same name in the views directory wins.
const BUILTIN_VIEWS: &[(&str, &str)] = &[
    ("per_type", include_str!("events/views/per_type.sql")),
    ("per_day", include_str!("events/views/per_day.sql")),
    ("verdicts", include_str!("events/views/verdicts.sql")),
];

const SOURCES_FORMAT: &str =
    "[source.<name>] tables with kind = \"cli\", for example [source.cli] kind = \"cli\"";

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
    let table = places
        .warehouse()
        .query(&sql)
        .map_err(|err| fail("cannot answer the query", &err))?;
    Ok(table_output(&table))
}

/// `events ingest`: every declared source, then compaction, the content horizon and
/// the alert rules.
pub fn ingest() -> Result<Output> {
    let places = Places::from_env()?;
    let sources_path = places.config.join("sources.toml");
    let sources = Sources::read(&sources_path)
        .map_err(|err| fail("cannot read the sources", &err))?
        .ok_or_else(|| {
            Failure::new(
                "cannot ingest",
                format!("{} does not exist", sources_path.display()),
                Some(format!("write it: {SOURCES_FORMAT}")),
            )
        })?;
    let warehouse = places.warehouse();
    let host = host();
    let now = now_ms();
    let key = load_key(&warehouse.root().join("key"))
        .map_err(|err| fail("cannot read the warehouse's key", &err))?;
    let env: Vec<(String, String)> = std::env::vars_os()
        .map(|(name, value)| {
            (
                name.to_string_lossy().into_owned(),
                value.to_string_lossy().into_owned(),
            )
        })
        .collect();
    let scrubber = Scrubber::new(env, &key).map_err(|err| fail("cannot scrub", &err))?;
    let mut writer =
        Writer::for_process(&warehouse, &host).map_err(|err| fail("cannot write events", &err))?;
    // With a server named, events leave the machine through the spool (DEC-0106) and the
    // local warehouse stays as it is until `events query` moves to the server (MIS-0176).
    let target = Target::from_env()
        .map_err(|why| Failure::new("cannot reach the project server", why, None))?;
    let mut spool = target
        .as_ref()
        .map(|target| Spool::new(places.spool(&target.slug)));
    let mut text = Vec::new();
    let mut warnings = Vec::new();
    let mut reports = Vec::new();
    for (name, declared) in &sources.source {
        let input = match declared.kind {
            SourceKind::Cli => cli_input()?,
            SourceKind::Git => git_input(declared.path.as_deref())?,
            SourceKind::Transcript => transcript_input(declared.path.as_deref())?,
            SourceKind::Checks
            | SourceKind::ClaudeCode
            | SourceKind::Report
            | SourceKind::GithubIssues
            | SourceKind::Sentry
            | SourceKind::HttpLogs => {
                warnings.push(format!(
                    "source {name}: kind {} has no adapter in this version, skipped",
                    declared.kind.as_str()
                ));
                continue;
            }
        };
        let adapter: &dyn Adapter = match declared.kind {
            SourceKind::Cli => &CliAdapter,
            SourceKind::Git => &GitAdapter,
            SourceKind::Transcript => &TranscriptAdapter,
            // Skipped above.
            SourceKind::Checks
            | SourceKind::ClaudeCode
            | SourceKind::Report
            | SourceKind::GithubIssues
            | SourceKind::Sentry
            | SourceKind::HttpLogs => continue,
        };
        let source = if name == declared.kind.as_str() {
            format!("minifactory://{}/{host}", declared.kind.as_str())
        } else {
            format!("minifactory://{}/{host}/{name}", declared.kind.as_str())
        };
        let stamp = Stamp {
            name: name.clone(),
            project: declared.project.clone().or_else(project_name),
            source: source.clone(),
            cliversion: Some(env!("CARGO_PKG_VERSION").to_owned()),
            instrversion: Some(
                include_str!("../../../instructions/VERSION")
                    .trim()
                    .to_owned(),
            ),
            now_ms: now,
        };
        // The server deduplicates what leaves the machine, so there is nothing to ask
        // the local warehouse then.
        let known = match spool {
            Some(_) => HashSet::new(),
            None => warehouse
                .known_ids(&source)
                .map_err(|err| fail("cannot read the warehouse", &err))?,
        };
        let sink: &mut dyn Sink = match &mut spool {
            Some(spool) => spool,
            None => &mut writer,
        };
        let result = run_source(adapter, &input, &stamp, &scrubber, &known, sink, &now_ms);
        let report = match result {
            Ok(report) => report,
            Err(err) => {
                // What earlier sources appended must survive this one's failure.
                if let Some(spool) = &mut spool {
                    spool
                        .close(now)
                        .map_err(|err| fail("cannot write the spool", &err))?;
                }
                return Err(fail(&format!("cannot ingest source {name}"), &err).into());
            }
        };
        text.push(format!(
            "source {name}: {} read, {} written, {} already held, {} masked",
            report.read, report.written, report.duplicates, report.scrubbed
        ));
        for refused in &report.refused {
            warnings.push(format!("source {name}: refused {refused}"));
        }
        reports.push(json!({
            "source": name,
            "read": report.read,
            "written": report.written,
            "duplicates": report.duplicates,
            "masked": report.scrubbed,
            "refused": report.refused,
        }));
    }
    if let (Some(spool), Some(target)) = (&mut spool, &target) {
        let places = &places;
        return finish_sent(spool, target, places, text, warnings, reports);
    }
    let compacted = warehouse
        .compact(now)
        .map_err(|err| fail("cannot compact", &err))?;
    for day in &compacted.days {
        text.push(format!("compacted day={day}"));
    }
    for mismatch in &compacted.mismatches {
        warnings.push(format!(
            "day={} stays as JSONL: {} lines, {} rows read back; see {}",
            mismatch.day,
            mismatch.expected,
            mismatch.read,
            warehouse.compaction_log().display()
        ));
    }
    let dropped = warehouse
        .drop_content(now, CONTENT_DAYS)
        .map_err(|err| fail("cannot drop old content", &err))?;
    for day in &dropped {
        text.push(format!("content dropped day={day}"));
    }
    let rules = Rule::read_dir(&places.alert_rules())
        .map_err(|err| fail("cannot read the alert rules", &err))?;
    let transitions = alert::evaluate(
        &warehouse,
        &rules,
        &format!("minifactory://events/{host}"),
        now_ms(),
        &mut writer,
    )
    .map_err(|err| fail("cannot evaluate the alert rules", &err))?;
    for event in &transitions {
        text.push(format!("alert {}", alert::describe(event)));
    }
    let mut output = Output::new(
        text,
        json!({
            "sources": reports,
            "compacted": compacted.days,
            "mismatches": compacted.mismatches.iter().map(|m| json!({"day": m.day, "expected": m.expected, "read": m.read})).collect::<Vec<_>>(),
            "content_dropped": dropped,
            "alerts": transitions.iter().map(|event| event.data.clone().unwrap_or(Value::Null)).collect::<Vec<_>>(),
        }),
    );
    for warning in warnings {
        output.warn(warning);
    }
    Ok(output)
}

/// Closes the spool, sends it with whatever an earlier run left, and reports. A server
/// that cannot be reached is a warning, not a failure: the events wait in the spool.
fn finish_sent(
    spool: &mut Spool,
    target: &Target,
    places: &Places,
    mut text: Vec<String>,
    mut warnings: Vec<String>,
    reports: Vec<Value>,
) -> Result<Output> {
    spool
        .close(now_ms())
        .map_err(|err| fail("cannot write the spool", &err))?;
    let client = target
        .client()
        .map_err(|err| Failure::new("cannot reach the project server", err, None))?;
    let sent = send::send(&places.spool(&target.slug), &client)
        .map_err(|err| fail("cannot send the spool", &err))?;
    text.push(format!(
        "sent {} files to {}: {} written, {} already held",
        sent.files, target.url, sent.accepted, sent.duplicates
    ));
    for refused in &sent.refused {
        warnings.push(format!("the server refused {refused}"));
    }
    if let Some(why) = &sent.stopped {
        warnings.push(format!("{} files wait in the spool: {why}", sent.waiting));
    }
    let mut output = Output::new(
        text,
        json!({
            "sources": reports,
            "sent": {
                "files": sent.files,
                "accepted": sent.accepted,
                "duplicates": sent.duplicates,
                "waiting": sent.waiting,
            },
        }),
    );
    for warning in warnings {
        output.warn(warning);
    }
    Ok(output)
}

/// The store's log of the repository the command runs in.
fn cli_input() -> Result<Vec<u8>> {
    let log = crate::read::log(None)?;
    Ok(serde_json::to_vec(log.value())?)
}

/// `git log` of the repository at `path`, or of the working directory.
fn git_input(path: Option<&str>) -> Result<Vec<u8>> {
    let mut command = std::process::Command::new("git");
    if let Some(path) = path {
        command.arg("-C").arg(path);
    }
    let output = command.args(LOG_ARGS).output()?;
    anyhow::ensure!(
        output.status.success(),
        "git log failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(output.stdout)
}

/// Every `.jsonl` transcript under `path`, or under `~/.claude/projects`, in name order.
fn transcript_input(path: Option<&str>) -> Result<Vec<u8>> {
    let root = match path {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(
            std::env::var_os("HOME").ok_or_else(|| anyhow::anyhow!("HOME is not set"))?,
        )
        .join(".claude/projects"),
    };
    let mut files = Vec::new();
    let mut pending = vec![root];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir)
            .with_context(|| format!("cannot read the transcripts in {}", dir.display()))?
        {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension() == Some(OsStr::new("jsonl")) {
                files.push(path);
            }
        }
    }
    files.sort();
    let mut text = Vec::new();
    for file in files {
        text.extend(std::fs::read(&file)?);
        text.push(b'\n');
    }
    Ok(text)
}

/// The name of the working tree's folder, which stands for the project.
fn project_name() -> Option<String> {
    let store = crate::init::open().ok()?;
    let workdir = store.workdir()?;
    workdir
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
}

fn table_output(table: &Table) -> Output {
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

    fn alert_rules(&self) -> PathBuf {
        self.config.join("rules").join("alerts")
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
