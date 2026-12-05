//! Typed identifiers. Each one prints exactly the text it was parsed from.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// A malformed identifier. It keeps the input so the message can quote it.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid {kind} identifier {input:?}: {expected}")]
pub struct IdError {
    kind: &'static str,
    input: String,
    expected: &'static str,
}

impl IdError {
    pub(crate) fn new(kind: &'static str, input: &str, expected: &'static str) -> Self {
        Self {
            kind,
            input: input.to_owned(),
            expected,
        }
    }
}

/// Parses `<prefix>-<digits>` in its canonical form only: at least four digits and no
/// leading zero beyond the padding, so printing the value gives the input back. The
/// alphabet has no `.`, `/` or `\`, so an identifier is always one safe folder name.
/// Numbering starts at 1, so 0 is refused: no counter ever hands it out.
fn parse_numbered(kind: EntityKind, input: &str) -> Result<u32, IdError> {
    let fail = || {
        IdError::new(
            kind.as_str(),
            input,
            "expected its prefix, '-' and at least 4 digits, not all zero",
        )
    };
    let digits = input
        .strip_prefix(kind.prefix())
        .and_then(|rest| rest.strip_prefix('-'))
        .ok_or_else(fail)?;
    if digits.len() < 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(fail());
    }
    let number: u32 = digits.parse().map_err(|_| fail())?;
    if number == 0 || format!("{number:04}") != digits {
        return Err(fail());
    }
    Ok(number)
}

/// What a global identifier names. Each kind has its own prefix and its own counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EntityKind {
    Mission,
    Milestone,
    Fix,
    Decision,
    Drive,
    Session,
    Question,
    Debt,
    Defect,
    Risk,
    Note,
    Trap,
    Alert,
    Initiative,
    Delivery,
    StrategicInitiative,
    Ticket,
    Product,
    Research,
    Bench,
    Architecture,
}

impl EntityKind {
    pub const ALL: [EntityKind; 21] = [
        EntityKind::Mission,
        EntityKind::Milestone,
        EntityKind::Fix,
        EntityKind::Decision,
        EntityKind::Drive,
        EntityKind::Session,
        EntityKind::Question,
        EntityKind::Debt,
        EntityKind::Defect,
        EntityKind::Risk,
        EntityKind::Note,
        EntityKind::Trap,
        EntityKind::Alert,
        EntityKind::Initiative,
        EntityKind::Delivery,
        EntityKind::StrategicInitiative,
        EntityKind::Ticket,
        EntityKind::Product,
        EntityKind::Research,
        EntityKind::Bench,
        EntityKind::Architecture,
    ];

    pub const fn prefix(self) -> &'static str {
        match self {
            EntityKind::Mission => "MIS",
            EntityKind::Milestone => "MIL",
            EntityKind::Fix => "FIX",
            EntityKind::Decision => "DEC",
            EntityKind::Drive => "DRV",
            EntityKind::Session => "SES",
            EntityKind::Question => "QST",
            EntityKind::Debt => "DBT",
            EntityKind::Defect => "DEF",
            EntityKind::Risk => "RSK",
            EntityKind::Note => "NTE",
            EntityKind::Trap => "TRP",
            EntityKind::Alert => "ALR",
            EntityKind::Initiative => "INI",
            EntityKind::Delivery => "DLV",
            // Provisional: INI is still the old delivery until the CLI stops using it.
            EntityKind::StrategicInitiative => "SIN",
            // Provisional: DEC-0065 gives each type its own prefix, which DEF, DBT, RSK and
            // ALR still carry as notes. One counter until those notes are gone.
            EntityKind::Ticket => "TKT",
            EntityKind::Product => "PRD",
            EntityKind::Research => "RES",
            EntityKind::Bench => "BEN",
            EntityKind::Architecture => "ARC",
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            EntityKind::Mission => "mission",
            EntityKind::Milestone => "milestone",
            EntityKind::Fix => "fix item",
            EntityKind::Decision => "decision",
            EntityKind::Drive => "drive",
            EntityKind::Session => "session",
            EntityKind::Question => "question",
            EntityKind::Debt => "debt",
            EntityKind::Defect => "defect",
            EntityKind::Risk => "risk",
            EntityKind::Note => "note",
            EntityKind::Trap => "trap",
            EntityKind::Alert => "alert",
            EntityKind::Initiative => "initiative",
            EntityKind::Delivery => "delivery",
            EntityKind::StrategicInitiative => "strategic initiative",
            EntityKind::Ticket => "ticket",
            EntityKind::Product => "product",
            EntityKind::Research => "research",
            EntityKind::Bench => "bench",
            EntityKind::Architecture => "architecture",
        }
    }
}

impl fmt::Display for EntityKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A global identifier `PREFIX-NNNN`, allocated in sequence per kind.
///
/// Only the eight identifier types of this crate implement it. A counter records an
/// identifier as its `Display` prints it, so a caller's own type could print a lower
/// number than the one it was given and move a counter back.
pub trait NumberedId: sealed::Sealed + Copy + Ord + fmt::Display + FromStr<Err = IdError> {
    const KIND: EntityKind;

    fn from_number(number: u32) -> Self;

    fn to_number(self) -> u32;
}

/// Public in a private module: callers can name `NumberedId` but cannot implement it.
mod sealed {
    pub trait Sealed {}
}

/// Every number of this kind is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("no {kind} identifier left")]
pub struct IdsExhausted {
    kind: EntityKind,
}

/// The identifier after the counter's last value, or number 1 when the counter was
/// never advanced.
///
/// This is the rule a counter ref applies under compare-and-swap. It takes the last
/// number handed out, not the identifiers of the entities that exist: once the newest
/// entity is gone, those would hand its number out again.
pub fn next<I: NumberedId>(last: Option<I>) -> Result<I, IdsExhausted> {
    match last {
        None => Ok(I::from_number(1)),
        Some(last) => last
            .to_number()
            .checked_add(1)
            .map(I::from_number)
            .ok_or(IdsExhausted { kind: I::KIND }),
    }
}

macro_rules! numbered_id {
    ($(#[$doc:meta])* $name:ident, $kind:expr) => {
        $(#[$doc])*
        ///
        /// Written as its text in a snapshot, and read back through the same parser.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(u32);

        impl TryFrom<String> for $name {
            type Error = IdError;

            fn try_from(text: String) -> Result<Self, IdError> {
                text.parse()
            }
        }

        impl From<$name> for String {
            fn from(id: $name) -> Self {
                id.to_string()
            }
        }

        impl $name {
            pub const fn new(number: u32) -> Self {
                Self(number)
            }

            pub const fn number(self) -> u32 {
                self.0
            }
        }

        impl sealed::Sealed for $name {}

        impl NumberedId for $name {
            const KIND: EntityKind = $kind;

            fn from_number(number: u32) -> Self {
                Self(number)
            }

            fn to_number(self) -> u32 {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}-{:04}", <Self as NumberedId>::KIND.prefix(), self.0)
            }
        }

        impl FromStr for $name {
            type Err = IdError;

            fn from_str(input: &str) -> Result<Self, IdError> {
                parse_numbered(<Self as NumberedId>::KIND, input).map(Self)
            }
        }
    };
}

numbered_id!(
    /// `MIS-0001`.
    MissionId,
    EntityKind::Mission
);
numbered_id!(
    /// `MIL-0001`. A milestone is an entity of its own; its mission is a field.
    MilestoneId,
    EntityKind::Milestone
);
numbered_id!(
    /// `FIX-0001`. A fix item is an entity of its own; its mission and round are fields.
    FixId,
    EntityKind::Fix
);
numbered_id!(
    /// `DEC-0001`.
    DecisionId,
    EntityKind::Decision
);
numbered_id!(
    /// `DRV-0001`. What a mission or an agent calls the drive is its name, not this.
    DriveId,
    EntityKind::Drive
);
numbered_id!(
    /// `SES-0001`. An agent session that `run` launched (DEC-0016); its mission is a field.
    SessionId,
    EntityKind::Session
);
numbered_id!(
    /// `QST-0001`. An agent's question to the human (DEC-0017); its mission and session
    /// are fields.
    QuestionId,
    EntityKind::Question
);
numbered_id!(
    /// `DBT-0001`. A debt is a note (DEC-0046): design, refactoring, naming or a missing
    /// test that someone saw and left.
    DebtId,
    EntityKind::Debt
);
numbered_id!(
    /// `DEF-0001`. A defect is a note (DEC-0046): a flaw in the product that someone saw,
    /// with how bad it is and how it was shown.
    DefectId,
    EntityKind::Defect
);
numbered_id!(
    /// `RSK-0001`. A risk is a note (DEC-0046): something that may go wrong, which the
    /// human may accept (DEC-0010).
    RiskId,
    EntityKind::Risk
);
numbered_id!(
    /// `NTE-0001`. A note is the plain note type (DEC-0046): anything that fits no other
    /// type.
    NoteId,
    EntityKind::Note
);
numbered_id!(
    /// `TRP-0001`. A trap is a note (DEC-0046): a lesson the next agent must know.
    TrapId,
    EntityKind::Trap
);
numbered_id!(
    /// `ALR-0001`. An alert is a note (DEC-0046): something critical, pointing at other
    /// entities, which the human acknowledges and closes.
    AlertId,
    EntityKind::Alert
);
numbered_id!(
    /// `INI-0001`. An initiative groups missions under one goal (DEC-0048); a mission
    /// names it, and it holds no list of missions.
    InitiativeId,
    EntityKind::Initiative
);
numbered_id!(
    /// `DLV-0001`. A delivery groups missions toward a result (DEC-0063); a mission names
    /// it, and it holds no list of missions.
    DeliveryId,
    EntityKind::Delivery
);
numbered_id!(
    /// `TKT-0001`. A ticket is work to do (DEC-0065); its type is a field.
    TicketId,
    EntityKind::Ticket
);
numbered_id!(
    /// `PRD-0001`. The Product of a project (DEC-0069): one per project, so its number is
    /// always 1. Its entries (`TRM`, `FEAT`) are numbered inside it.
    ProductId,
    EntityKind::Product
);
numbered_id!(
    /// `RES-0001`. A research entry: a finding with its sources (DEC-0071).
    ResearchId,
    EntityKind::Research
);
numbered_id!(
    /// `BEN-0001`. A bench: a problem taken through research, tries and a workshop to a
    /// recommendation (DEC-0075).
    BenchId,
    EntityKind::Bench
);
numbered_id!(
    /// `ARC-0001`. The Architecture of a project (DEC-0070): one per project, so its number
    /// is always 1. Its entries (`CMP`, `CNV`, `TRP`, `LIB`, `TOOL`, `TPA`) are numbered
    /// inside it.
    ArchitectureId,
    EntityKind::Architecture
);
numbered_id!(
    /// `SIN-0001`. The strategic initiative of DEC-0063: why, a measure and a target.
    /// Becomes `INI` once the old initiative is gone.
    StrategicInitiativeId,
    EntityKind::StrategicInitiative
);

/// Any global identifier, read by its prefix. Written as its text, so a link to any
/// entity is one string in a snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum EntityId {
    Mission(MissionId),
    Milestone(MilestoneId),
    Fix(FixId),
    Decision(DecisionId),
    Drive(DriveId),
    Session(SessionId),
    Question(QuestionId),
    Debt(DebtId),
    Defect(DefectId),
    Risk(RiskId),
    Note(NoteId),
    Trap(TrapId),
    Alert(AlertId),
    Initiative(InitiativeId),
    Delivery(DeliveryId),
    StrategicInitiative(StrategicInitiativeId),
    Ticket(TicketId),
    Product(ProductId),
    Research(ResearchId),
    Bench(BenchId),
    Architecture(ArchitectureId),
}

impl TryFrom<String> for EntityId {
    type Error = IdError;

    fn try_from(text: String) -> Result<Self, IdError> {
        text.parse()
    }
}

impl From<EntityId> for String {
    fn from(id: EntityId) -> Self {
        id.to_string()
    }
}

impl EntityId {
    pub const fn kind(self) -> EntityKind {
        match self {
            EntityId::Mission(_) => EntityKind::Mission,
            EntityId::Milestone(_) => EntityKind::Milestone,
            EntityId::Fix(_) => EntityKind::Fix,
            EntityId::Decision(_) => EntityKind::Decision,
            EntityId::Drive(_) => EntityKind::Drive,
            EntityId::Session(_) => EntityKind::Session,
            EntityId::Question(_) => EntityKind::Question,
            EntityId::Debt(_) => EntityKind::Debt,
            EntityId::Defect(_) => EntityKind::Defect,
            EntityId::Risk(_) => EntityKind::Risk,
            EntityId::Note(_) => EntityKind::Note,
            EntityId::Trap(_) => EntityKind::Trap,
            EntityId::Alert(_) => EntityKind::Alert,
            EntityId::Initiative(_) => EntityKind::Initiative,
            EntityId::Delivery(_) => EntityKind::Delivery,
            EntityId::StrategicInitiative(_) => EntityKind::StrategicInitiative,
            EntityId::Ticket(_) => EntityKind::Ticket,
            EntityId::Product(_) => EntityKind::Product,
            EntityId::Research(_) => EntityKind::Research,
            EntityId::Bench(_) => EntityKind::Bench,
            EntityId::Architecture(_) => EntityKind::Architecture,
        }
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EntityId::Mission(id) => id.fmt(f),
            EntityId::Milestone(id) => id.fmt(f),
            EntityId::Fix(id) => id.fmt(f),
            EntityId::Decision(id) => id.fmt(f),
            EntityId::Drive(id) => id.fmt(f),
            EntityId::Session(id) => id.fmt(f),
            EntityId::Question(id) => id.fmt(f),
            EntityId::Debt(id) => id.fmt(f),
            EntityId::Defect(id) => id.fmt(f),
            EntityId::Risk(id) => id.fmt(f),
            EntityId::Note(id) => id.fmt(f),
            EntityId::Trap(id) => id.fmt(f),
            EntityId::Alert(id) => id.fmt(f),
            EntityId::Initiative(id) => id.fmt(f),
            EntityId::Delivery(id) => id.fmt(f),
            EntityId::StrategicInitiative(id) => id.fmt(f),
            EntityId::Ticket(id) => id.fmt(f),
            EntityId::Product(id) => id.fmt(f),
            EntityId::Research(id) => id.fmt(f),
            EntityId::Bench(id) => id.fmt(f),
            EntityId::Architecture(id) => id.fmt(f),
        }
    }
}

impl FromStr for EntityId {
    type Err = IdError;

    fn from_str(input: &str) -> Result<Self, IdError> {
        let kind = EntityKind::ALL
            .into_iter()
            .find(|kind| input.starts_with(kind.prefix()))
            .ok_or_else(|| IdError::new("entity", input, "expected a known prefix"))?;
        let number = parse_numbered(kind, input)?;
        Ok(match kind {
            EntityKind::Mission => EntityId::Mission(MissionId(number)),
            EntityKind::Milestone => EntityId::Milestone(MilestoneId(number)),
            EntityKind::Fix => EntityId::Fix(FixId(number)),
            EntityKind::Decision => EntityId::Decision(DecisionId(number)),
            EntityKind::Drive => EntityId::Drive(DriveId(number)),
            EntityKind::Session => EntityId::Session(SessionId(number)),
            EntityKind::Question => EntityId::Question(QuestionId(number)),
            EntityKind::Debt => EntityId::Debt(DebtId(number)),
            EntityKind::Defect => EntityId::Defect(DefectId(number)),
            EntityKind::Risk => EntityId::Risk(RiskId(number)),
            EntityKind::Note => EntityId::Note(NoteId(number)),
            EntityKind::Trap => EntityId::Trap(TrapId(number)),
            EntityKind::Alert => EntityId::Alert(AlertId(number)),
            EntityKind::Initiative => EntityId::Initiative(InitiativeId(number)),
            EntityKind::Delivery => EntityId::Delivery(DeliveryId(number)),
            EntityKind::StrategicInitiative => {
                EntityId::StrategicInitiative(StrategicInitiativeId(number))
            }
            EntityKind::Ticket => EntityId::Ticket(TicketId(number)),
            EntityKind::Research => EntityId::Research(ResearchId(number)),
            EntityKind::Bench => EntityId::Bench(BenchId(number)),
            EntityKind::Product => EntityId::Product(ProductId(number)),
            EntityKind::Architecture => EntityId::Architecture(ArchitectureId(number)),
        })
    }
}

/// What the coder or the fixer works on: a milestone or a fix item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorkItemId {
    Milestone(MilestoneId),
    Fix(FixId),
}

impl From<MilestoneId> for WorkItemId {
    fn from(id: MilestoneId) -> Self {
        WorkItemId::Milestone(id)
    }
}

impl From<FixId> for WorkItemId {
    fn from(id: FixId) -> Self {
        WorkItemId::Fix(id)
    }
}

impl fmt::Display for WorkItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkItemId::Milestone(id) => id.fmt(f),
            WorkItemId::Fix(id) => id.fmt(f),
        }
    }
}

impl FromStr for WorkItemId {
    type Err = IdError;

    fn from_str(input: &str) -> Result<Self, IdError> {
        match input.parse::<EntityId>() {
            Ok(EntityId::Milestone(id)) => Ok(WorkItemId::Milestone(id)),
            Ok(EntityId::Fix(id)) => Ok(WorkItemId::Fix(id)),
            Ok(
                EntityId::Mission(_)
                | EntityId::Decision(_)
                | EntityId::Drive(_)
                | EntityId::Session(_)
                | EntityId::Question(_)
                | EntityId::Debt(_)
                | EntityId::Defect(_)
                | EntityId::Risk(_)
                | EntityId::Note(_)
                | EntityId::Trap(_)
                | EntityId::Alert(_)
                | EntityId::Initiative(_)
                | EntityId::Delivery(_)
                | EntityId::StrategicInitiative(_)
                | EntityId::Ticket(_)
                | EntityId::Product(_)
                | EntityId::Research(_)
                | EntityId::Bench(_)
                | EntityId::Architecture(_),
            )
            | Err(_) => Err(IdError::new(
                "work item",
                input,
                "expected MIL- or FIX- followed by at least 4 digits",
            )),
        }
    }
}

#[cfg(test)]
mod tests;
