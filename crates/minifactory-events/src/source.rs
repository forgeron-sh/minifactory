//! Declared sources (DEC-0090): `sources.toml` names instances of adapter kinds, and every
//! adapter does the same four steps: parse, scrub, wrap in the envelope, append.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use minifactory_model::event::SPEC_VERSION;
use minifactory_model::event::time::format_rfc3339;
use serde::Deserialize;

use crate::scrub::Scrubber;
use crate::spool::Sink;
use crate::{Event, EventsError};

/// The kinds of adapter DEC-0090 lists. `cli`, `git` and `transcript` have an adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceKind {
    Cli,
    Checks,
    ClaudeCode,
    Git,
    Transcript,
    Report,
    GithubIssues,
    Sentry,
    HttpLogs,
}

impl SourceKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            SourceKind::Cli => "cli",
            SourceKind::Checks => "checks",
            SourceKind::ClaudeCode => "claude-code",
            SourceKind::Git => "git",
            SourceKind::Transcript => "transcript",
            SourceKind::Report => "report",
            SourceKind::GithubIssues => "github-issues",
            SourceKind::Sentry => "sentry",
            SourceKind::HttpLogs => "http-logs",
        }
    }

    /// Whether this version has an adapter for the kind.
    pub const fn has_adapter(self) -> bool {
        match self {
            SourceKind::Cli | SourceKind::Git | SourceKind::Transcript => true,
            SourceKind::Checks
            | SourceKind::ClaudeCode
            | SourceKind::Report
            | SourceKind::GithubIssues
            | SourceKind::Sentry
            | SourceKind::HttpLogs => false,
        }
    }
}

/// One declared source.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declared {
    pub kind: SourceKind,
    /// The project its events belong to, when the source cannot tell.
    #[serde(default)]
    pub project: Option<String>,
    /// Where the source reads: the repository of `git`, the folder of transcripts of
    /// `transcript`. A default stands when it is absent.
    #[serde(default)]
    pub path: Option<String>,
}

/// `sources.toml`: `[source.<name>]` tables, in name order.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sources {
    #[serde(default)]
    pub source: BTreeMap<String, Declared>,
}

impl Sources {
    pub fn parse(text: &str, path: &Path) -> Result<Self, EventsError> {
        toml::from_str(text).map_err(|err| EventsError::Config {
            path: path.to_path_buf(),
            cause: err.message().to_owned(),
        })
    }

    /// The sources declared in `path`; `None` when the file does not exist.
    pub fn read(path: &Path) -> Result<Option<Self>, EventsError> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text, path).map(Some),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(EventsError::io("read", path)(err)),
        }
    }
}

/// Step one of an adapter: its input, read into events whose `source`, `specversion`,
/// `recordedtime`, versions and `scrubbed` the pipeline sets. The `id` of an event must
/// be the same each time the same input is parsed, so a replay adds nothing.
pub trait Adapter {
    fn parse(&self, input: &[u8]) -> Result<Vec<Event>, String>;
}

/// What the pipeline stamps on every event of one run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamp {
    /// The declared name of the source, for messages.
    pub name: String,
    /// The `source` attribute.
    pub source: String,
    pub project: Option<String>,
    pub cliversion: Option<String>,
    pub instrversion: Option<String>,
    /// The time of the run, stamped as `recordedtime`.
    pub now_ms: i64,
}

/// What one run of a source did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ingested {
    pub read: usize,
    pub written: usize,
    pub duplicates: usize,
    pub scrubbed: u64,
    /// One line per event the envelope's validation refused.
    pub refused: Vec<String>,
}

/// Runs the four steps over `input`. `clock` is read at each append, so a run that
/// crosses midnight writes its later lines to the new day and never to a closed one. `known` holds the ids already in the warehouse
/// for this source: an event whose `source` and `id` are there is not written again.
pub fn ingest(
    adapter: &dyn Adapter,
    input: &[u8],
    stamp: &Stamp,
    scrubber: &Scrubber,
    known: &HashSet<String>,
    writer: &mut dyn Sink,
    clock: &dyn Fn() -> i64,
) -> Result<Ingested, EventsError> {
    let events = adapter.parse(input).map_err(|cause| EventsError::Input {
        source_name: stamp.name.clone(),
        cause,
    })?;
    let mut report = Ingested {
        read: events.len(),
        ..Ingested::default()
    };
    let mut seen: HashSet<String> = HashSet::new();
    for mut event in events {
        if known.contains(&event.id) || !seen.insert(event.id.clone()) {
            report.duplicates += 1;
            continue;
        }
        // Scrub.
        let mut scrubbed = 0;
        if let Some(data) = &mut event.data {
            scrubbed += scrubber.scrub(data);
        }
        if let Some(subject) = &mut event.subject {
            scrubbed += scrubber.scrub_text(subject);
        }
        // Wrap.
        event.specversion = SPEC_VERSION.to_owned();
        event.source = stamp.source.clone();
        event.recordedtime = Some(format_rfc3339(stamp.now_ms));
        if event.project.is_none() {
            event.project = stamp.project.clone();
        }
        // Free text that can come from the user's environment, as a folder's name.
        for text in [&mut event.project, &mut event.role].into_iter().flatten() {
            scrubbed += scrubber.scrub_text(text);
        }
        event.cliversion = event.cliversion.or_else(|| stamp.cliversion.clone());
        event.instrversion = event.instrversion.or_else(|| stamp.instrversion.clone());
        event.scrubbed = event.scrubbed.saturating_add(scrubbed);
        // Append.
        match writer.append(&event, clock()) {
            Ok(()) => {
                report.written += 1;
                report.scrubbed += u64::from(scrubbed);
            }
            Err(EventsError::Invalid(issue)) => {
                report.refused.push(format!("{}: {issue}", event.id));
            }
            Err(err) => return Err(err),
        }
    }
    Ok(report)
}
