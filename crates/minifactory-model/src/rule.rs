//! The rules of DEC-0050: a repository declares, in `.minifactory/rules.toml`, rules that
//! count typed notes and propose work. This module reads the file's text into a closed
//! [`RuleSet`] and evaluates it over a snapshot of the notes and missions, with no I/O:
//! reading the file and writing what a rule proposes is the caller's.

use std::fmt;
use std::num::NonZeroU32;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::entity::{Difficulty, ModelName};
use crate::note::{Actor, Effort, Evidence, Level, NoteError, NoteScope, Priority, Severity};
use crate::question::QuestionError;
use crate::ticket::TicketType;

mod evaluate;
mod facts;
mod parse;
mod steward;

pub use evaluate::{Proposal, evaluate};
pub use facts::{Facts, MissionFacts, NoteFacts};
pub use parse::parse;
pub use steward::{StewardDue, steward_due};

/// The most characters of a rule's name: it is read in a title and a body.
pub const NAME_MAX: usize = 40;

/// A rule's name, which identifies it (DEC-0050): 1 to 40 characters from `a-z`, `0-9`
/// and `-`, not starting with `-`. Written as its text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RuleName(String);

/// Why a text is not a rule's name.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0:?} is not 1 to {NAME_MAX} characters from a-z, 0-9 and -, not starting with -")]
pub struct RuleNameError(String);

impl RuleName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RuleName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl TryFrom<String> for RuleName {
    type Error = RuleNameError;

    fn try_from(text: String) -> Result<Self, RuleNameError> {
        let valid = !text.is_empty()
            && text.len() <= NAME_MAX
            && !text.starts_with('-')
            && text
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if valid {
            Ok(Self(text))
        } else {
            Err(RuleNameError(text))
        }
    }
}

impl FromStr for RuleName {
    type Err = RuleNameError;

    fn from_str(input: &str) -> Result<Self, RuleNameError> {
        input.to_owned().try_into()
    }
}

impl From<RuleName> for String {
    fn from(name: RuleName) -> Self {
        name.0
    }
}

/// What a rule selects: notes, questions, and the tickets that replaced four of the note
/// types (DEC-0065). The words of a rule file did not change, so `debt`, `defect`, `risk`
/// and `alert` name the tickets of type debt, bug, risk and incident.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NoteType {
    Debt,
    Defect,
    Risk,
    Note,
    Trap,
    Alert,
    Question,
    Task,
    Request,
}

impl NoteType {
    pub const ALL: [NoteType; 9] = [
        NoteType::Debt,
        NoteType::Defect,
        NoteType::Risk,
        NoteType::Note,
        NoteType::Trap,
        NoteType::Alert,
        NoteType::Question,
        NoteType::Task,
        NoteType::Request,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            NoteType::Debt => "debt",
            NoteType::Defect => "defect",
            NoteType::Risk => "risk",
            NoteType::Note => "note",
            NoteType::Trap => "trap",
            NoteType::Alert => "alert",
            NoteType::Question => "question",
            NoteType::Task => "task",
            NoteType::Request => "request",
        }
    }

    /// The ticket type a rule type selects, or none for the notes and the question.
    pub const fn ticket_type(self) -> Option<TicketType> {
        match self {
            NoteType::Debt => Some(TicketType::Debt),
            NoteType::Defect => Some(TicketType::Bug),
            NoteType::Risk => Some(TicketType::Risk),
            NoteType::Alert => Some(TicketType::Incident),
            NoteType::Task => Some(TicketType::Task),
            NoteType::Request => Some(TicketType::Request),
            NoteType::Note | NoteType::Trap | NoteType::Question => None,
        }
    }

    /// The properties a rule may filter this type on (DEC-0046's table). A match with no
    /// `_`, so a new type must say which it has.
    pub const fn properties(self) -> &'static [&'static str] {
        match self {
            NoteType::Debt => &["priority", "effort"],
            NoteType::Defect => &["priority", "severity", "effort", "evidence", "actor"],
            NoteType::Risk => &["priority", "severity", "actor"],
            NoteType::Note | NoteType::Trap => &[],
            NoteType::Alert => &["priority", "level"],
            NoteType::Question => &["blocking"],
            NoteType::Task => &["priority", "effort"],
            NoteType::Request => &["priority"],
        }
    }

    /// The words of the type's statuses, from the type's own list. A ticket type also has
    /// `open`, the word its notes had: any status but `done` and `won't do`, so a rule file
    /// written for the notes keeps its selection.
    pub fn statuses(self) -> Vec<&'static str> {
        use crate::plain_note::NoteStatus;
        use crate::question::QuestionState;
        use crate::ticket::TicketStatus;
        use crate::trap::TrapStatus;
        match self {
            NoteType::Debt
            | NoteType::Defect
            | NoteType::Risk
            | NoteType::Alert
            | NoteType::Task
            | NoteType::Request => ["open"]
                .into_iter()
                .chain(TicketStatus::ALL.map(TicketStatus::as_str))
                .collect(),
            NoteType::Note => NoteStatus::ALL.map(NoteStatus::as_str).to_vec(),
            NoteType::Trap => TrapStatus::ALL.map(TrapStatus::as_str).to_vec(),
            NoteType::Question => QuestionState::ALL.map(QuestionState::as_str).to_vec(),
        }
    }
}

impl fmt::Display for NoteType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for NoteType {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, String> {
        NoteType::ALL
            .into_iter()
            .find(|kind| kind.as_str() == input)
            .ok_or_else(|| {
                format!("{input:?} is not a note type: expected debt, defect, risk, note, trap, alert, question, task or request")
            })
    }
}

/// The kind of a note's scope, without the entity it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ScopeKind {
    Project,
    Initiative,
    Mission,
}

impl ScopeKind {
    pub const ALL: [ScopeKind; 3] = [
        ScopeKind::Project,
        ScopeKind::Initiative,
        ScopeKind::Mission,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            ScopeKind::Project => "project",
            ScopeKind::Initiative => "initiative",
            ScopeKind::Mission => "mission",
        }
    }

    pub const fn of(scope: NoteScope) -> Self {
        match scope {
            NoteScope::Project => ScopeKind::Project,
            NoteScope::Initiative(_) => ScopeKind::Initiative,
            NoteScope::Mission(_) => ScopeKind::Mission,
        }
    }
}

impl FromStr for ScopeKind {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, String> {
        ScopeKind::ALL
            .into_iter()
            .find(|kind| kind.as_str() == input)
            .ok_or_else(|| {
                format!("{input:?} is not a scope: expected project, initiative or mission")
            })
    }
}

/// How a rule groups the notes it counts. Only the file of a code link (DEC-0050).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grouping {
    File,
}

/// What a rule proposes (DEC-0050). One action per rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// A draft mission, over debts and defects only.
    Propose {
        title: String,
        difficulty: Difficulty,
        model: ModelName,
    },
    /// An alert at `level`.
    Alert { title: String, level: Level },
    /// An entry in the human's inbox: a non-blocking question.
    Inbox { title: String },
}

impl Action {
    pub fn title(&self) -> &str {
        match self {
            Action::Propose { title, .. }
            | Action::Alert { title, .. }
            | Action::Inbox { title } => title,
        }
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            Action::Propose { .. } => "propose",
            Action::Alert { .. } => "alert",
            Action::Inbox { .. } => "inbox",
        }
    }
}

/// One rule. A list that is empty was not given: a filter that is not set keeps every note.
///
/// Built by [`parse`] only: its fields are private, so a rule that `parse` would refuse
/// (a type a filter does not fit, an empty status list) cannot be made by hand:
///
/// ```compile_fail,E0451
/// use minifactory_model::rule::Rule;
///
/// let rule = Rule { name: "r".parse().unwrap() };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    name: RuleName,
    types: Vec<NoteType>,
    /// Status words, each one of at least one listed type.
    status: Vec<String>,
    scope: Vec<ScopeKind>,
    priority: Vec<Priority>,
    severity: Vec<Severity>,
    effort: Vec<Effort>,
    evidence: Vec<Evidence>,
    actor: Vec<Actor>,
    level: Vec<Level>,
    blocking: Option<bool>,
    files: Vec<String>,
    missions_since: Option<NonZeroU32>,
    group: Option<Grouping>,
    at_least: NonZeroU32,
    action: Action,
}

/// The rules of a file, in file order. Empty when the file declares none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuleSet {
    rules: Vec<Rule>,
    steward: Option<Steward>,
}

/// The `[steward]` table of DEC-0051: `orchestrate` launches a steward session once
/// `every` missions are done since the last one ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Steward {
    pub every: NonZeroU32,
}

impl Rule {
    pub fn name(&self) -> &RuleName {
        &self.name
    }

    pub fn action(&self) -> &Action {
        &self.action
    }
}

impl RuleSet {
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    pub fn steward(&self) -> Option<Steward> {
        self.steward
    }
}

/// A rule in a refusal: by its name, or by its position from 1 when its name is the fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleRef {
    Named(RuleName),
    Position(usize),
}

impl fmt::Display for RuleRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RuleRef::Named(name) => write!(f, "rule {name}"),
            RuleRef::Position(position) => write!(f, "rule {position}"),
        }
    }
}

/// Why a rule file is refused: one cause, the first found.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RuleError {
    #[error("the rules are not valid TOML: {cause}")]
    NotToml { cause: String },
    /// `found` says what the `rule` key holds instead of a list of tables.
    #[error("rule must be a list of [[rule]] tables, not {found}")]
    NotAList { found: &'static str },
    /// `rule` is none for a key at the top of the file. `key` is the path of the key, as
    /// `propose.colour` for a key of an action table.
    #[error("{}unknown key {key}", match rule { Some(rule) => format!("{rule}: "), None => String::new() })]
    UnknownKey { rule: Option<RuleRef>, key: String },
    /// A fault in the `[steward]` table; `key` is `steward` or `steward.every`.
    #[error("{key} {cause}")]
    Steward { key: String, cause: String },
    #[error("{rule}: {key} {cause}")]
    Refused {
        rule: RuleRef,
        key: String,
        cause: String,
    },
}

/// Why a proposal cannot build an entity.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProposalError {
    #[error("rule {rule} proposes `{found}`, not `{expected}`: it cannot build that entity")]
    WrongAction {
        rule: RuleName,
        expected: &'static str,
        found: &'static str,
    },
    #[error(transparent)]
    Note(#[from] NoteError),
    #[error(transparent)]
    Question(#[from] QuestionError),
    #[error(transparent)]
    Ticket(#[from] crate::ticket::TicketError),
}

#[cfg(test)]
mod tests;
