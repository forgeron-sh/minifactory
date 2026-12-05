//! The research entry of DEC-0071: a finding with the sources it rests on, when it was
//! last checked and what it feeds. Whether it is stale is never stored: it follows from the
//! clock, the project's periods and what changed since the last check, so a recheck is the
//! only write that makes it current again.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::id::{EntityId, ResearchId};
use crate::note::{self, NoteError};
use crate::progress::{Refusal, Snapshot, SnapshotIssue, Timestamp};
use crate::role::Role;

const DAY_SECONDS: u64 = 86_400;

/// What kind of finding it is. It sets how long the finding is trusted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResearchKind {
    Benchmark,
    Survey,
    Study,
    Watch,
}

impl ResearchKind {
    pub const ALL: [ResearchKind; 4] = [
        ResearchKind::Benchmark,
        ResearchKind::Survey,
        ResearchKind::Study,
        ResearchKind::Watch,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            ResearchKind::Benchmark => "benchmark",
            ResearchKind::Survey => "survey",
            ResearchKind::Study => "study",
            ResearchKind::Watch => "watch",
        }
    }
}

impl fmt::Display for ResearchKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Where a finding comes from, named well enough to check again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "source", rename_all = "snake_case")]
pub enum Source {
    /// A page or a document outside the repository.
    Web { url: String },
    /// A file or a directory of the repository.
    Path { path: String },
    /// Another entity of the project, such as other research.
    Entry { id: EntityId },
}

impl Source {
    /// What the source is called in a listing and in a staleness reason.
    pub fn name(&self) -> String {
        match self {
            Source::Web { url } => url.clone(),
            Source::Path { path } => path.clone(),
            Source::Entry { id } => id.to_string(),
        }
    }

    fn check(&self) -> Result<(), ResearchError> {
        match self {
            Source::Web { url: text } | Source::Path { path: text } => {
                note::check_line("source", text)?;
            }
            Source::Entry { .. } => {}
        }
        Ok(())
    }
}

/// How many days a finding of each kind is trusted. A watch is the shortest: it exists to
/// follow what moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Periods {
    pub benchmark: u32,
    pub survey: u32,
    pub study: u32,
    pub watch: u32,
}

impl Default for Periods {
    fn default() -> Self {
        Self {
            benchmark: 90,
            survey: 180,
            study: 365,
            watch: 30,
        }
    }
}

impl Periods {
    pub const fn days(&self, kind: ResearchKind) -> u64 {
        (match kind {
            ResearchKind::Benchmark => self.benchmark,
            ResearchKind::Survey => self.survey,
            ResearchKind::Study => self.study,
            ResearchKind::Watch => self.watch,
        }) as u64
    }
}

/// What changed in the project since a point in time, as the caller read it from the
/// code's history and the store. A rename lists the old path: a source that named it no
/// longer says where the file is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changed {
    pub paths: Vec<String>,
    /// Pairs of the old and the new path of a rename.
    pub renamed: Vec<(String, String)>,
    pub entries: Vec<EntityId>,
}

impl Changed {
    fn path(&self, cited: &str) -> bool {
        let cited = cited.trim_end_matches('/');
        let within = |changed: &str| {
            changed == cited
                || changed
                    .strip_prefix(cited)
                    .is_some_and(|rest| rest.starts_with('/'))
        };
        self.paths.iter().any(|path| within(path))
            || self.renamed.iter().any(|(old, _)| within(old))
    }

    fn entry(&self, cited: EntityId) -> bool {
        self.entries.contains(&cited)
    }
}

/// Why research is stale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaleReason {
    /// The last check is older than the period of its kind.
    Period { age_days: u64, period_days: u64 },
    /// A source that is a path or an entry changed since the last check.
    SourceChanged { source: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Staleness {
    Current,
    Stale(StaleReason),
}

impl Staleness {
    pub const fn is_stale(&self) -> bool {
        match self {
            Staleness::Current => false,
            Staleness::Stale(_) => true,
        }
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            Staleness::Current => "current",
            Staleness::Stale(_) => "stale",
        }
    }
}

/// Why a research entry, or a part of one, is refused.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ResearchError {
    #[error(transparent)]
    Note(#[from] NoteError),
    #[error("a research entry names at least one source to check again")]
    NoSource,
}

/// A finding as it stood before a recheck replaced it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    pub finding: String,
    pub sources: Vec<Source>,
    pub checked: Timestamp,
    pub by: Role,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Research {
    pub id: ResearchId,
    pub title: String,
    /// What was found, in a few lines. A longer write-up goes in a drive file.
    pub finding: String,
    pub kind: ResearchKind,
    pub sources: Vec<Source>,
    /// Who wrote the current finding.
    pub author: Role,
    /// When the sources were last checked.
    pub checked: Timestamp,
    /// The base commit of the code at that check, so a path cited here is judged on what
    /// changed after it. None until the first recheck that records one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    /// What it feeds: pitches, benches, sketches, decisions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feeds: Vec<EntityId>,
    /// The findings it replaced, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<Revision>,
}

fn check_all(title: &str, finding: &str, sources: &[Source]) -> Result<(), ResearchError> {
    note::check_line("title", title)?;
    if finding.trim().is_empty() {
        return Err(NoteError::BlankLine { field: "finding" }.into());
    }
    note::check_body(finding)?;
    if sources.is_empty() {
        return Err(ResearchError::NoSource);
    }
    sources.iter().try_for_each(Source::check)
}

impl Research {
    /// The rules on the text and the sources, for a caller that checks them before it
    /// allocates an identifier.
    pub fn check(title: &str, finding: &str, sources: &[Source]) -> Result<(), ResearchError> {
        check_all(title, finding, sources)
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "every field of an entry is written at once and none has a default"
    )]
    pub fn new(
        id: ResearchId,
        title: impl Into<String>,
        finding: impl Into<String>,
        kind: ResearchKind,
        sources: Vec<Source>,
        author: Role,
        checked: Timestamp,
        feeds: Vec<EntityId>,
    ) -> Result<Self, ResearchError> {
        let (title, finding) = (title.into(), finding.into());
        check_all(&title, &finding, &sources)?;
        Ok(Self {
            id,
            title,
            finding,
            kind,
            sources,
            author,
            checked,
            commit: None,
            feeds,
            history: Vec::new(),
        })
    }

    /// Whether the entry can be trusted at `now`. A changed source is reported before the
    /// period, since it says what to look at.
    pub fn staleness(&self, now: Timestamp, periods: &Periods, changed: &Changed) -> Staleness {
        for source in &self.sources {
            let moved = match source {
                Source::Web { .. } => false,
                Source::Path { path } => changed.path(path),
                Source::Entry { id } => changed.entry(*id),
            };
            if moved {
                return Staleness::Stale(StaleReason::SourceChanged {
                    source: source.name(),
                });
            }
        }
        let age_days = now
            .as_unix_seconds()
            .saturating_sub(self.checked.as_unix_seconds())
            / DAY_SECONDS;
        let period_days = periods.days(self.kind);
        if age_days > period_days {
            Staleness::Stale(StaleReason::Period {
                age_days,
                period_days,
            })
        } else {
            Staleness::Current
        }
    }
}

/// The stale ones among the research a decision, a pitch or a sketch cites, so each can
/// show the mark wherever it cites them.
pub fn stale_among<'a>(
    cited: impl IntoIterator<Item = &'a Research>,
    now: Timestamp,
    periods: &Periods,
    changed: &Changed,
) -> Vec<ResearchId> {
    cited
        .into_iter()
        .filter(|research| research.staleness(now, periods, changed).is_stale())
        .map(|research| research.id)
        .collect()
}

/// An event on a research entry. Any role may send one: research is written by whoever
/// reads outside the code (DEC-0071).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResearchEvent {
    /// The sources were checked again: the finding and its sources are replaced, the old
    /// ones go to the history, and the entry is current from `at`.
    Rechecked {
        research: ResearchId,
        finding: String,
        sources: Vec<Source>,
        at: Timestamp,
        by: Role,
        /// The base commit of the code the check read, when the caller knows it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        commit: Option<String>,
    },
}

impl ResearchEvent {
    pub const fn research(&self) -> ResearchId {
        match self {
            ResearchEvent::Rechecked { research, .. } => *research,
        }
    }
}

impl Snapshot for Research {
    type Event = ResearchEvent;

    fn apply(&self, event: &ResearchEvent) -> Result<Self, Refusal> {
        if event.research() != self.id {
            return Err(Refusal::OtherEntity {
                expected: EntityId::Research(self.id),
                got: EntityId::Research(event.research()),
            });
        }
        let ResearchEvent::Rechecked {
            finding,
            sources,
            at,
            by,
            commit,
            ..
        } = event;
        let note = EntityId::Research(self.id);
        check_all(&self.title, finding, sources).map_err(|error| Refusal::ResearchRefused {
            research: self.id,
            error,
        })?;
        if *at < self.checked {
            return Err(Refusal::NoteBackwards {
                note,
                at: *at,
                written: self.checked,
            });
        }
        let mut history = self.history.clone();
        history.push(Revision {
            finding: self.finding.clone(),
            sources: self.sources.clone(),
            checked: self.checked,
            by: self.author,
        });
        Ok(Self {
            finding: finding.clone(),
            sources: sources.clone(),
            author: *by,
            checked: *at,
            // Cleared on purpose when the recheck names none: the old commit predates this
            // check, and a path changed since it would wrongly stale a rechecked entry.
            commit: commit.clone(),
            history,
            ..self.clone()
        })
    }

    /// `SnapshotIssue` has no variant for an entry with no source; it is reported as a blank
    /// `source` line, which names the missing field even if it says blank and not missing.
    fn validate(&self) -> Result<(), SnapshotIssue> {
        check_all(&self.title, &self.finding, &self.sources).map_err(|error| SnapshotIssue::Note {
            note: EntityId::Research(self.id),
            error: match error {
                ResearchError::Note(error) => error,
                ResearchError::NoSource => NoteError::BlankLine { field: "source" },
            },
        })
    }
}

#[cfg(test)]
mod tests;
