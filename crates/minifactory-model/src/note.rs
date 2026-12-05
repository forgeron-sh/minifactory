//! What every note shares (DEC-0046): a one-line title, a short body, a scope, an author,
//! links and the time it was written. A note type holds its own identifier and status
//! beside a [`NoteBase`], because each type has its own prefix and its own life cycle.

use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::drive::content::{PathIssue, check_path};
use crate::id::{DriveId, EntityId, InitiativeId, MissionId, SessionId};
use crate::progress::Timestamp;
use crate::role::Role;

/// The longest title, in characters: a title is one line of a row.
pub const MAX_TITLE_CHARS: usize = 120;

/// The longest body, in bytes. Anything longer goes in a drive and the note links to it
/// (DEC-0046). The longest existing note body was 1391 bytes when the cap was set.
pub const MAX_BODY_BYTES: usize = 2048;

/// A commit is named by 7 to 64 lowercase hex digits: an abbreviated or a full hash.
pub const MIN_COMMIT_DIGITS: usize = 7;
pub const MAX_COMMIT_DIGITS: usize = 64;

/// Why a note, or a part of one, is refused.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum NoteError {
    #[error("the {field} cannot be blank")]
    BlankLine { field: &'static str },
    #[error("the {field} holds a control character: it is one line")]
    LineControl { field: &'static str },
    #[error("the {field} is {chars} characters, over the {max} allowed")]
    LineTooLong {
        field: &'static str,
        chars: usize,
        max: usize,
    },
    #[error(
        "the body is {bytes} bytes, over the {MAX_BODY_BYTES} allowed: put the rest in a drive and link it"
    )]
    BodyTooLong { bytes: usize },
    #[error("the period must end after it starts")]
    EmptyPeriod,
    #[error("the body holds a control character other than a line break or a tab")]
    BodyControl,
    #[error("{role} is an agent role: it writes from a session")]
    AgentWithoutSession { role: Role },
    #[error("{session} is given for the human: a human has no session")]
    HumanWithSession { session: SessionId },
    #[error("link {position}: the path {path:?} is refused: {issue}")]
    LinkPath {
        position: usize,
        path: String,
        issue: PathIssue,
    },
    #[error(
        "link {position}: the commit {commit:?} is not {MIN_COMMIT_DIGITS} to {MAX_COMMIT_DIGITS} lowercase hex digits"
    )]
    LinkCommit { position: usize, commit: String },
    #[error("links {first} and {second} are the same")]
    SameLinks { first: usize, second: usize },
    #[error("{note} links to itself")]
    LinkToItself { note: EntityId },
    #[error("{role} cannot write at the scope of {mission}: it is not the mission of its session")]
    NotItsMission { role: Role, mission: MissionId },
    #[error("{role} cannot write at the project scope: only a reviewer or the human does")]
    ProjectScope { role: Role },
    #[error(
        "{role} cannot write at the scope of {initiative}: it is not the initiative of its session's mission"
    )]
    NotItsInitiative {
        role: Role,
        initiative: InitiativeId,
    },
    #[error("unknown priority {input:?}: expected urgent, high, medium or low")]
    UnknownPriority { input: String },
    #[error("unknown effort {input:?}: expected XS, S, M, L or XL")]
    UnknownEffort { input: String },
    #[error("unknown severity {input:?}: expected critical, high, medium or low")]
    UnknownSeverity { input: String },
    #[error("unknown evidence {input:?}: expected reproduced or read only")]
    UnknownEvidence { input: String },
    #[error("unknown level {input:?}: expected warning or critical")]
    UnknownLevel { input: String },
    #[error("an alert must link at least one entity")]
    NoEntityLink { note: EntityId },
    #[error("unknown actor {input:?}: expected normal use, plausible misuse or crafted")]
    UnknownActor { input: String },
}

/// Where a note applies (DEC-0047).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteScope {
    Project,
    Mission(MissionId),
    Initiative(InitiativeId),
}

/// What an agent's session says about where it works: its mission, and the initiative that
/// mission names (DEC-0046). The CLI reads both from the stored mission, so an agent cannot
/// claim an initiative its mission does not name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionPlace {
    pub mission: MissionId,
    pub initiative: Option<InitiativeId>,
}

/// Who wrote a note: an agent role and its session, or the human and no session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NoteAuthor {
    pub role: Role,
    pub session: Option<SessionId>,
}

impl NoteAuthor {
    pub fn check(&self) -> Result<(), NoteError> {
        match (self.role.is_human(), self.session) {
            (false, Some(_)) | (true, None) => Ok(()),
            (false, None) => Err(NoteError::AgentWithoutSession { role: self.role }),
            (true, Some(session)) => Err(NoteError::HumanWithSession { session }),
        }
    }
}

/// What a note points at.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteLink {
    /// A file of the repository at a commit.
    Code { path: String, commit: String },
    /// A file of a drive.
    Drive { drive: DriveId, path: String },
    /// Any entity: the list of DEC-0046 is of examples, so a new type needs no change here.
    Entity(EntityId),
}

impl fmt::Display for NoteLink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NoteLink::Code { path, commit } => write!(f, "{path} at {commit}"),
            NoteLink::Drive { drive, path } => write!(f, "{drive}:{path}"),
            NoteLink::Entity(id) => id.fmt(f),
        }
    }
}

/// How urgent a note's work is. Written as its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Priority {
    Urgent,
    High,
    Medium,
    Low,
}

impl Priority {
    pub const ALL: [Priority; 4] = [
        Priority::Urgent,
        Priority::High,
        Priority::Medium,
        Priority::Low,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Priority::Urgent => "urgent",
            Priority::High => "high",
            Priority::Medium => "medium",
            Priority::Low => "low",
        }
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Priority {
    type Err = NoteError;

    fn from_str(input: &str) -> Result<Self, NoteError> {
        Priority::ALL
            .into_iter()
            .find(|priority| priority.as_str() == input)
            .ok_or_else(|| NoteError::UnknownPriority {
                input: input.to_owned(),
            })
    }
}

impl TryFrom<String> for Priority {
    type Error = NoteError;

    fn try_from(text: String) -> Result<Self, NoteError> {
        text.parse()
    }
}

impl From<Priority> for String {
    fn from(priority: Priority) -> Self {
        priority.as_str().to_owned()
    }
}

/// How much work a note's fix takes, from extra small to extra large. Written as its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Effort {
    Xs,
    S,
    M,
    L,
    Xl,
}

impl Effort {
    pub const ALL: [Effort; 5] = [Effort::Xs, Effort::S, Effort::M, Effort::L, Effort::Xl];

    pub const fn as_str(self) -> &'static str {
        match self {
            Effort::Xs => "XS",
            Effort::S => "S",
            Effort::M => "M",
            Effort::L => "L",
            Effort::Xl => "XL",
        }
    }
}

impl fmt::Display for Effort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Effort {
    type Err = NoteError;

    fn from_str(input: &str) -> Result<Self, NoteError> {
        Effort::ALL
            .into_iter()
            .find(|effort| effort.as_str() == input)
            .ok_or_else(|| NoteError::UnknownEffort {
                input: input.to_owned(),
            })
    }
}

impl TryFrom<String> for Effort {
    type Error = NoteError;

    fn try_from(text: String) -> Result<Self, NoteError> {
        text.parse()
    }
}

impl From<Effort> for String {
    fn from(effort: Effort) -> Self {
        effort.as_str().to_owned()
    }
}

/// How bad a note's flaw or danger is. Written as its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
}

impl Severity {
    pub const ALL: [Severity; 4] = [
        Severity::Critical,
        Severity::High,
        Severity::Medium,
        Severity::Low,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Severity::Critical => "critical",
            Severity::High => "high",
            Severity::Medium => "medium",
            Severity::Low => "low",
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Severity {
    type Err = NoteError;

    fn from_str(input: &str) -> Result<Self, NoteError> {
        Severity::ALL
            .into_iter()
            .find(|severity| severity.as_str() == input)
            .ok_or_else(|| NoteError::UnknownSeverity {
                input: input.to_owned(),
            })
    }
}

impl TryFrom<String> for Severity {
    type Error = NoteError;

    fn try_from(text: String) -> Result<Self, NoteError> {
        text.parse()
    }
}

impl From<Severity> for String {
    fn from(severity: Severity) -> Self {
        severity.as_str().to_owned()
    }
}

/// How serious an alert is. Written as its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Level {
    Warning,
    Critical,
}

impl Level {
    pub const ALL: [Level; 2] = [Level::Warning, Level::Critical];

    pub const fn as_str(self) -> &'static str {
        match self {
            Level::Warning => "warning",
            Level::Critical => "critical",
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Level {
    type Err = NoteError;

    fn from_str(input: &str) -> Result<Self, NoteError> {
        Level::ALL
            .into_iter()
            .find(|level| level.as_str() == input)
            .ok_or_else(|| NoteError::UnknownLevel {
                input: input.to_owned(),
            })
    }
}

impl TryFrom<String> for Level {
    type Error = NoteError;

    fn try_from(text: String) -> Result<Self, NoteError> {
        text.parse()
    }
}

impl From<Level> for String {
    fn from(level: Level) -> Self {
        level.as_str().to_owned()
    }
}

/// How a note's claim was shown: by running it, or by reading the code only. Written as its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Evidence {
    Reproduced,
    ReadOnly,
}

impl Evidence {
    pub const ALL: [Evidence; 2] = [Evidence::Reproduced, Evidence::ReadOnly];

    pub const fn as_str(self) -> &'static str {
        match self {
            Evidence::Reproduced => "reproduced",
            Evidence::ReadOnly => "read only",
        }
    }
}

impl fmt::Display for Evidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Evidence {
    type Err = NoteError;

    fn from_str(input: &str) -> Result<Self, NoteError> {
        Evidence::ALL
            .into_iter()
            .find(|evidence| evidence.as_str() == input)
            .ok_or_else(|| NoteError::UnknownEvidence {
                input: input.to_owned(),
            })
    }
}

impl TryFrom<String> for Evidence {
    type Error = NoteError;

    fn try_from(text: String) -> Result<Self, NoteError> {
        text.parse()
    }
}

impl From<Evidence> for String {
    fn from(evidence: Evidence) -> Self {
        evidence.as_str().to_owned()
    }
}

/// Who can trigger what a note describes. Not the CLI's `actor::Actor`, which is who runs a command. Written as its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Actor {
    NormalUse,
    PlausibleMisuse,
    Crafted,
}

impl Actor {
    pub const ALL: [Actor; 3] = [Actor::NormalUse, Actor::PlausibleMisuse, Actor::Crafted];

    pub const fn as_str(self) -> &'static str {
        match self {
            Actor::NormalUse => "normal use",
            Actor::PlausibleMisuse => "plausible misuse",
            Actor::Crafted => "crafted",
        }
    }
}

impl fmt::Display for Actor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Actor {
    type Err = NoteError;

    fn from_str(input: &str) -> Result<Self, NoteError> {
        Actor::ALL
            .into_iter()
            .find(|actor| actor.as_str() == input)
            .ok_or_else(|| NoteError::UnknownActor {
                input: input.to_owned(),
            })
    }
}

impl TryFrom<String> for Actor {
    type Error = NoteError;

    fn try_from(text: String) -> Result<Self, NoteError> {
        text.parse()
    }
}

impl From<Actor> for String {
    fn from(actor: Actor) -> Self {
        actor.as_str().to_owned()
    }
}

/// A one-line free text field: not blank, no control character or Unicode line or
/// paragraph separator, at most
/// [`MAX_TITLE_CHARS`] characters. A title and a reason follow it.
pub fn check_line(field: &'static str, text: &str) -> Result<(), NoteError> {
    if text.trim().is_empty() {
        return Err(NoteError::BlankLine { field });
    }
    // U+2028 and U+2029 are not control characters but break a line in the viewers that
    // read a title, so they are as much a second line as a line feed.
    if text
        .chars()
        .any(|ch| ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}'))
    {
        return Err(NoteError::LineControl { field });
    }
    let chars = text.chars().count();
    if chars > MAX_TITLE_CHARS {
        return Err(NoteError::LineTooLong {
            field,
            chars,
            max: MAX_TITLE_CHARS,
        });
    }
    Ok(())
}

/// A body may be empty, holds at most [`MAX_BODY_BYTES`] bytes and no control character
/// but a line break and a tab.
pub fn check_body(text: &str) -> Result<(), NoteError> {
    if text.len() > MAX_BODY_BYTES {
        return Err(NoteError::BodyTooLong { bytes: text.len() });
    }
    if text
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(NoteError::BodyControl);
    }
    Ok(())
}

/// One link on its own: its path passes [`check_path`] and a commit is 7 to 64 lowercase
/// hex digits. `position` counts from 1.
pub fn check_link(position: usize, link: &NoteLink) -> Result<(), NoteError> {
    let path_issue = |path: &str| {
        check_path(path).map_err(|issue| NoteError::LinkPath {
            position,
            path: path.to_owned(),
            issue,
        })
    };
    match link {
        NoteLink::Code { path, commit } => {
            path_issue(path)?;
            let digits = (MIN_COMMIT_DIGITS..=MAX_COMMIT_DIGITS).contains(&commit.len())
                && commit
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
            if digits {
                Ok(())
            } else {
                Err(NoteError::LinkCommit {
                    position,
                    commit: commit.clone(),
                })
            }
        }
        NoteLink::Drive { path, .. } => path_issue(path),
        NoteLink::Entity(_) => Ok(()),
    }
}

/// Every link, and that no two are equal.
pub fn check_links(links: &[NoteLink]) -> Result<(), NoteError> {
    let mut seen: HashSet<&NoteLink> = HashSet::new();
    for (index, link) in links.iter().enumerate() {
        check_link(index + 1, link)?;
        if !seen.insert(link) {
            let first = links
                .iter()
                .position(|other| other == link)
                .unwrap_or(index)
                + 1;
            return Err(NoteError::SameLinks {
                first,
                second: index + 1,
            });
        }
    }
    Ok(())
}

/// Whether `author` may write at `scope`. `place` is the mission of the author's session
/// and its initiative, which only an agent has. The human writes at any mission, at any
/// initiative and at the project; an agent at its own mission and at its mission's
/// initiative, and a reviewer also at the project.
pub fn check_scope(
    author: &NoteAuthor,
    place: Option<SessionPlace>,
    scope: &NoteScope,
) -> Result<(), NoteError> {
    let role = author.role;
    // The steward's session is bound to the project and has no mission or initiative: a
    // place given for it changes nothing (DEC-0051).
    let place = if role == Role::Steward { None } else { place };
    match scope {
        NoteScope::Initiative(initiative) => {
            if role.is_human() || place.and_then(|place| place.initiative) == Some(*initiative) {
                Ok(())
            } else {
                Err(NoteError::NotItsInitiative {
                    role,
                    initiative: *initiative,
                })
            }
        }
        NoteScope::Project => match role {
            Role::Reviewer | Role::Human(_) => Ok(()),
            Role::Author | Role::Coder | Role::Fixer | Role::Steward | Role::Policy => {
                Err(NoteError::ProjectScope { role })
            }
        },
        NoteScope::Mission(mission) => {
            if role.is_human() || place.map(|place| place.mission) == Some(*mission) {
                Ok(())
            } else {
                Err(NoteError::NotItsMission {
                    role,
                    mission: *mission,
                })
            }
        }
    }
}

/// The fields every note type holds. Each type holds its own `id` and `status` beside it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteBase {
    pub title: String,
    pub body: String,
    pub scope: NoteScope,
    pub author: NoteAuthor,
    pub links: Vec<NoteLink>,
    pub written_at: Timestamp,
}

impl NoteBase {
    /// A base as its author writes it, after every check of writing. `place` is the
    /// mission of the author's session and its initiative, or `None` for the human.
    pub fn new(
        title: impl Into<String>,
        body: impl Into<String>,
        scope: NoteScope,
        author: NoteAuthor,
        place: Option<SessionPlace>,
        links: Vec<NoteLink>,
        written_at: Timestamp,
    ) -> Result<Self, NoteError> {
        let base = Self {
            title: title.into(),
            body: body.into(),
            scope,
            author,
            links,
            written_at,
        };
        base.check_content()?;
        check_scope(&base.author, place, &base.scope)?;
        Ok(base)
    }

    /// The rules on what a note holds, which a stored note keeps: its title, body,
    /// author and links. The scope rules need the author's session and are not here.
    pub fn check_content(&self) -> Result<(), NoteError> {
        check_line("title", &self.title)?;
        check_body(&self.body)?;
        self.author.check()?;
        check_links(&self.links)
    }

    /// Refuses links holding no link to an entity: a note that points at other entities
    /// (an alert) needs one. Code and drive links may sit beside it.
    pub fn check_entity_link(&self, note: EntityId) -> Result<(), NoteError> {
        if self
            .links
            .iter()
            .any(|link| matches!(link, NoteLink::Entity(_)))
        {
            Ok(())
        } else {
            Err(NoteError::NoEntityLink { note })
        }
    }

    /// Refuses a link to `note` itself.
    pub fn check_not_linked_to(&self, note: EntityId) -> Result<(), NoteError> {
        if self
            .links
            .iter()
            .any(|link| matches!(link, NoteLink::Entity(id) if *id == note))
        {
            Err(NoteError::LinkToItself { note })
        } else {
            Ok(())
        }
    }
}

/// Who set a note's `archived` or `obsolete`, when, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusRecord {
    pub by: Role,
    pub at: Timestamp,
    pub reason: Option<String>,
}

/// Whether `role` sets `archived`, `obsolete` or the project scope.
pub(crate) const fn is_reviewer_or_human(role: Role) -> bool {
    match role {
        Role::Reviewer | Role::Human(_) => true,
        Role::Author | Role::Coder | Role::Fixer | Role::Steward | Role::Policy => false,
    }
}

#[cfg(test)]
mod tests;
