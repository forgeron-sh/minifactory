//! The Architecture (DEC-0070): what the project is made with and how its code is written
//! here, as entries changed only by the delta of an accepted decision (DEC-0068). Six
//! kinds: components, conventions, pitfalls, libraries, tools and third parties. Entries
//! use the knowledge format of DEC-0089 and apply like the Product's: purely, in the
//! transaction that accepts the decision, every refusal leaving the Architecture as it was.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod claude_md;

use crate::DecisionId;
use crate::id::{ArchitectureId, IdError};
use crate::knowledge::{Author, Citation, Draft, DraftError, End, Entry, check_version};
use crate::progress::{Refusal, Snapshot, SnapshotIssue};

/// How many times a convention must be found broken by a review before it is worth a lint.
pub const BROKEN_BEFORE_LINT: u32 = 3;

/// The identifier of an entry. Each kind has its own counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum EntryId {
    Component(u32),
    Convention(u32),
    Pitfall(u32),
    Library(u32),
    Tool(u32),
    ThirdParty(u32),
}

/// An entry prefix and the id it builds from its number.
type Prefix = (&'static str, fn(u32) -> EntryId);

const PREFIXES: [Prefix; 6] = [
    ("CMP-", EntryId::Component),
    ("CNV-", EntryId::Convention),
    ("TRP-", EntryId::Pitfall),
    ("LIB-", EntryId::Library),
    ("TOOL-", EntryId::Tool),
    ("TPA-", EntryId::ThirdParty),
];

impl EntryId {
    pub const fn prefix(self) -> &'static str {
        match self {
            EntryId::Component(_) => "CMP",
            EntryId::Convention(_) => "CNV",
            EntryId::Pitfall(_) => "TRP",
            EntryId::Library(_) => "LIB",
            EntryId::Tool(_) => "TOOL",
            EntryId::ThirdParty(_) => "TPA",
        }
    }

    pub const fn number(self) -> u32 {
        match self {
            EntryId::Component(n)
            | EntryId::Convention(n)
            | EntryId::Pitfall(n)
            | EntryId::Library(n)
            | EntryId::Tool(n)
            | EntryId::ThirdParty(n) => n,
        }
    }
}

impl fmt::Display for EntryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{:04}", self.prefix(), self.number())
    }
}

impl From<EntryId> for String {
    fn from(id: EntryId) -> Self {
        id.to_string()
    }
}

impl TryFrom<String> for EntryId {
    type Error = IdError;

    fn try_from(text: String) -> Result<Self, IdError> {
        text.parse()
    }
}

impl FromStr for EntryId {
    type Err = IdError;

    fn from_str(input: &str) -> Result<Self, IdError> {
        let bad = || {
            IdError::new(
                "architecture entry",
                input,
                "expected CMP-, CNV-, TRP-, LIB-, TOOL- or TPA- and four digits",
            )
        };
        for (prefix, make) in PREFIXES {
            if let Some(digits) = input.strip_prefix(prefix) {
                let parsed: u32 = digits.parse().map_err(|_| bad())?;
                // Canonical only, so printing the value gives the input back.
                if parsed == 0 || format!("{parsed:04}") != digits {
                    return Err(bad());
                }
                return Ok(make(parsed));
            }
        }
        Err(bad())
    }
}

/// A part of the project, with the paths it owns and the components it uses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Component {
    pub id: EntryId,
    pub name: String,
    pub purpose: String,
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub depends_on: Vec<EntryId>,
}

/// Where a convention comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "from", content = "id", rename_all = "snake_case")]
pub enum ConventionSource {
    /// A rule of the repository's `CLAUDE.md`, read in once (DEC-0070).
    ClaudeMd,
    Decision(DecisionId),
    /// Found by a review, written by a mission.
    Review,
}

/// What makes a convention hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Enforcer {
    Lint,
    Test,
    Check,
    /// Nothing mechanical: a reviewer has to notice.
    Review,
}

impl Enforcer {
    pub const fn as_str(self) -> &'static str {
        match self {
            Enforcer::Lint => "lint",
            Enforcer::Test => "test",
            Enforcer::Check => "check",
            Enforcer::Review => "review",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Polarity {
    Must,
    MustNot,
}

/// A rule in a form a program can compare with another: a subject and whether it is
/// required or forbidden. Only conventions that carry one are compared (DEC-0089).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleKey {
    pub subject: String,
    pub polarity: Polarity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Convention {
    pub id: EntryId,
    pub rule: String,
    pub source: ConventionSource,
    pub enforcer: Enforcer,
    /// Where it applies, as globs.
    #[serde(default)]
    pub paths: Vec<String>,
    /// How many reviews found it broken.
    #[serde(default)]
    pub broken: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<RuleKey>,
}

impl Convention {
    /// Whether a lint should replace the reviewers: only review keeps it, and reviews keep
    /// finding it broken.
    pub const fn wants_a_lint(&self) -> bool {
        match self.enforcer {
            Enforcer::Review => self.broken >= BROKEN_BEFORE_LINT,
            Enforcer::Lint | Enforcer::Test | Enforcer::Check => false,
        }
    }
}

/// A lesson the next agent must know, tied to the code it is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pitfall {
    pub id: EntryId,
    pub title: String,
    pub lesson: String,
    pub paths: Vec<String>,
    /// What taught it: a review, a mission, a session.
    pub origin: String,
}

/// Where a library stands: the rings of a technology radar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ring {
    Adopt,
    Trial,
    Assess,
    Hold,
}

impl Ring {
    pub const ALL: [Ring; 4] = [Ring::Adopt, Ring::Trial, Ring::Assess, Ring::Hold];

    pub const fn as_str(self) -> &'static str {
        match self {
            Ring::Adopt => "adopt",
            Ring::Trial => "trial",
            Ring::Assess => "assess",
            Ring::Hold => "hold",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Library {
    pub id: EntryId,
    pub name: String,
    pub ring: Ring,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tool {
    pub id: EntryId,
    pub name: String,
    pub used_for: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThirdParty {
    pub id: EntryId,
    pub name: String,
    pub used_for: String,
}

/// What a draft of the Architecture says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "entry", rename_all = "snake_case")]
pub enum Content {
    Component(Component),
    Convention(Convention),
    Pitfall(Pitfall),
    Library(Library),
    Tool(Tool),
    ThirdParty(ThirdParty),
}

fn line(text: &str) -> bool {
    !text.trim().is_empty() && !text.chars().any(char::is_control)
}

fn paths_ok(paths: &[String]) -> bool {
    paths.iter().all(|path| line(path))
}

impl Content {
    pub const fn id(&self) -> EntryId {
        match self {
            Content::Component(entry) => entry.id,
            Content::Convention(entry) => entry.id,
            Content::Pitfall(entry) => entry.id,
            Content::Library(entry) => entry.id,
            Content::Tool(entry) => entry.id,
            Content::ThirdParty(entry) => entry.id,
        }
    }

    /// Why the content cannot be stored, when it cannot.
    fn invalid(&self) -> Option<&'static str> {
        match self {
            Content::Component(c) => {
                if !matches!(c.id, EntryId::Component(_)) {
                    Some("a component is named CMP-NNNN")
                } else if !line(&c.name) || c.purpose.trim().is_empty() {
                    Some("a component has a name on one line and a purpose")
                } else if !paths_ok(&c.paths) {
                    Some("a path is one line")
                } else if !c
                    .depends_on
                    .iter()
                    .all(|id| matches!(id, EntryId::Component(_)) && *id != c.id)
                {
                    Some("a component depends on other components only")
                } else {
                    None
                }
            }
            Content::Convention(c) => {
                if !matches!(c.id, EntryId::Convention(_)) {
                    Some("a convention is named CNV-NNNN")
                } else if c.rule.trim().is_empty() {
                    Some("a convention states its rule")
                } else if !paths_ok(&c.paths) {
                    Some("a path is one line")
                } else if c.key.as_ref().is_some_and(|key| !line(&key.subject)) {
                    Some("a rule key names its subject on one line")
                } else {
                    None
                }
            }
            Content::Pitfall(p) => {
                if !matches!(p.id, EntryId::Pitfall(_)) {
                    Some("a pitfall is named TRP-NNNN")
                } else if !line(&p.title) || p.lesson.trim().is_empty() {
                    Some("a pitfall has a title on one line and a lesson")
                } else if p.paths.is_empty() || !paths_ok(&p.paths) {
                    Some("a pitfall names the paths it is about")
                } else if !line(&p.origin) {
                    Some("a pitfall says where it was learned")
                } else {
                    None
                }
            }
            Content::Library(l) => {
                if !matches!(l.id, EntryId::Library(_)) {
                    Some("a library is named LIB-NNNN")
                } else if !line(&l.name) || l.reason.trim().is_empty() {
                    Some("a library has a name on one line and a reason")
                } else {
                    None
                }
            }
            Content::Tool(t) => {
                if !matches!(t.id, EntryId::Tool(_)) {
                    Some("a tool is named TOOL-NNNN")
                } else if !line(&t.name) || t.used_for.trim().is_empty() {
                    Some("a tool has a name on one line and what it is used for")
                } else {
                    None
                }
            }
            Content::ThirdParty(t) => {
                if !matches!(t.id, EntryId::ThirdParty(_)) {
                    Some("a third party is named TPA-NNNN")
                } else if !line(&t.name) || t.used_for.trim().is_empty() {
                    Some("a third party has a name on one line and what it is used for")
                } else {
                    None
                }
            }
        }
    }
}

/// A draft of the Architecture, as a decision carries it.
pub type ArchitectureDraft = Draft<EntryId, Content>;

/// The Architecture of one project. Entries are only ever added, changed or ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Architecture {
    pub id: ArchitectureId,
    #[serde(default)]
    pub entries: Vec<Entry<Content>>,
}

/// An event on the Architecture: the delta of an accepted decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchitectureEvent {
    Applied {
        decision: DecisionId,
        delta: Vec<ArchitectureDraft>,
    },
}

impl Architecture {
    pub const fn empty(id: ArchitectureId) -> Self {
        Self {
            id,
            entries: Vec::new(),
        }
    }

    pub fn entry(&self, id: EntryId) -> Option<&Entry<Content>> {
        self.entries.iter().find(|entry| entry.content.id() == id)
    }

    /// The convention `id`, whether current or ended.
    pub fn convention(&self, id: EntryId) -> Option<Entry<&Convention>> {
        self.entry(id).and_then(|entry| match &entry.content {
            Content::Convention(convention) => Some(Entry {
                version: entry.version,
                content: convention,
                citations: entry.citations.clone(),
                wrote: entry.wrote,
                confirmed: entry.confirmed,
                ended: entry.ended,
            }),
            Content::Component(_)
            | Content::Pitfall(_)
            | Content::Library(_)
            | Content::Tool(_)
            | Content::ThirdParty(_) => None,
        })
    }

    /// The version of the entry `id`, for a draft to be written on.
    pub fn version_of(&self, id: EntryId) -> Option<u32> {
        self.entry(id).map(|entry| entry.version)
    }

    /// The entries of one kind that are not ended, in the order they were added.
    pub fn current<'a>(
        &'a self,
        keep: impl Fn(&Content) -> bool + 'a,
    ) -> impl Iterator<Item = &'a Entry<Content>> + 'a {
        self.entries
            .iter()
            .filter(move |entry| entry.is_current() && keep(&entry.content))
    }

    /// The Architecture after `delta`, the drafts of `decision`, or why it cannot be
    /// applied. Drafts apply in order, each on what the ones before it wrote, and any
    /// refusal leaves the Architecture as it was.
    pub fn applying(
        &self,
        decision: DecisionId,
        delta: &[ArchitectureDraft],
    ) -> Result<Self, DraftError> {
        let by = Author::Decision(decision);
        let mut next = self.clone();
        for draft in delta {
            next.apply_one(draft, by)?;
        }
        Ok(next)
    }

    /// A component depends on components that exist and are current.
    fn check_dependencies(&self, id: EntryId, content: &Content) -> Result<(), DraftError> {
        if let Content::Component(component) = content {
            for dependency in &component.depends_on {
                if !self.entry(*dependency).is_some_and(Entry::is_current) {
                    return Err(invalid(id, "a component depends on a current component"));
                }
            }
        }
        Ok(())
    }

    fn apply_one(&mut self, draft: &ArchitectureDraft, by: Author) -> Result<(), DraftError> {
        match draft {
            Draft::Add { content, citations } => {
                let id = content.id();
                check_content(id, content, citations)?;
                if self.version_of(id).is_some() {
                    return Err(DraftError::Exists {
                        entry: id.to_string(),
                    });
                }
                self.check_dependencies(id, content)?;
                self.entries
                    .push(Entry::written(content.clone(), citations.clone(), by));
            }
            Draft::Change {
                id,
                based_on,
                content,
                citations,
            } => {
                check_content(*id, content, citations)?;
                if content.id() != *id {
                    return Err(invalid(
                        *id,
                        "the change names another entry than its content",
                    ));
                }
                check_version(&id.to_string(), self.entry(*id), *based_on)?;
                self.check_dependencies(*id, content)?;
                if let Some(entry) = self.entries.iter_mut().find(|e| e.content.id() == *id) {
                    entry.version = entry.version.saturating_add(1);
                    entry.content = content.clone();
                    entry.citations = citations.clone();
                    entry.wrote = by;
                    entry.confirmed = by;
                }
            }
            Draft::End { id, based_on } => {
                check_version(&id.to_string(), self.entry(*id), *based_on)?;
                if let Some(entry) = self.entries.iter_mut().find(|e| e.content.id() == *id) {
                    entry.version = entry.version.saturating_add(1);
                    entry.ended = Some(End { by });
                }
            }
        }
        Ok(())
    }
}

fn invalid(id: EntryId, reason: &str) -> DraftError {
    DraftError::Invalid {
        entry: id.to_string(),
        reason: reason.to_owned(),
    }
}

fn check_content(id: EntryId, content: &Content, citations: &[Citation]) -> Result<(), DraftError> {
    if let Some(reason) = content.invalid() {
        return Err(invalid(id, reason));
    }
    for citation in citations {
        citation
            .validate()
            .map_err(|err| invalid(id, &err.to_string()))?;
    }
    Ok(())
}

/// Why an Architecture cannot be the fold of its events.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct ArchitectureRefusal(pub DraftError);

impl Snapshot for Architecture {
    type Event = ArchitectureEvent;

    fn apply(&self, event: &ArchitectureEvent) -> Result<Self, Refusal> {
        match event {
            ArchitectureEvent::Applied { decision, delta } => self
                .applying(*decision, delta)
                .map_err(|err| Refusal::Architecture(ArchitectureRefusal(err))),
        }
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let twice = self
            .entries
            .iter()
            .enumerate()
            .find(|(index, entry)| {
                self.entries
                    .iter()
                    .take(*index)
                    .any(|earlier| earlier.content.id() == entry.content.id())
            })
            .map(|(_, entry)| entry.content.id());
        match twice {
            Some(entry) => Err(SnapshotIssue::ArchitectureEntryTwice { entry }),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
