//! Progress of a work item (DEC-0002, DEC-0003, DEC-0009).
//!
//! A work item is a milestone, handled by the coder, or a fix item, handled by the
//! fixer. Each is an entity with its own events and a [`Snapshot`] folded from them.
//! The rules that span several entities are in [`crate::flow`]. Every function is pure
//! and returns the next state or a [`Refusal`] that says which step was expected. The clock and the hashing belong to the caller:
//! events carry the values.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::entity::{DecisionStatus, FixItem, Milestone};
use crate::flow::{MissionState, MissionStep};
use crate::id::{
    DecisionId, DriveId, EntityId, FixId, IdError, InitiativeId, MilestoneId, MissionId,
    QuestionId, ResearchId, SessionId, WorkItemId,
};
use crate::initiative::InitiativeStatus;
use crate::note::{NoteError, NoteLink};
use crate::question::QuestionError;
use crate::research::ResearchError;
use crate::role::Role;

/// A reviewer that still refuses after this many rounds of fix sends the mission to a
/// human (DEC-0002).
pub const MAX_FIX_ROUNDS: u8 = 3;

/// A mission whose merge conflicts this many times is sent back to its coder for a merge
/// round each time; the next conflict holds it (DEC-0042).
pub const MAX_MERGE_ROUNDS: u8 = 2;

/// A hash of files, as lowercase hex. The model compares hashes and never computes them.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ContentHash(String);

impl TryFrom<String> for ContentHash {
    type Error = IdError;

    fn try_from(text: String) -> Result<Self, IdError> {
        text.parse()
    }
}

impl From<ContentHash> for String {
    fn from(hash: ContentHash) -> Self {
        hash.0
    }
}

impl fmt::Display for ContentHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for ContentHash {
    type Err = IdError;

    fn from_str(input: &str) -> Result<Self, IdError> {
        let valid = !input.is_empty()
            && input
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if valid {
            Ok(Self(input.to_owned()))
        } else {
            Err(IdError::new("hash", input, "expected lowercase hex"))
        }
    }
}

/// Seconds since the Unix epoch, supplied by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(u64);

impl Timestamp {
    pub const fn from_unix_seconds(seconds: u64) -> Self {
        Self(seconds)
    }

    pub const fn as_unix_seconds(self) -> u64 {
        self.0
    }
}

/// A step an agent can declare. Refusals use it to say what was expected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    MilestoneStarted,
    TestsWritten,
    ImplementationDone,
    MilestoneDone,
    ItemStarted,
    ItemDone,
}

impl Step {
    pub const ALL: [Step; 6] = [
        Step::MilestoneStarted,
        Step::TestsWritten,
        Step::ImplementationDone,
        Step::MilestoneDone,
        Step::ItemStarted,
        Step::ItemDone,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Step::MilestoneStarted => "milestone started",
            Step::TestsWritten => "tests written",
            Step::ImplementationDone => "implementation done",
            Step::MilestoneDone => "milestone done",
            Step::ItemStarted => "review item started",
            Step::ItemDone => "review item done",
        }
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Step {
    type Err = IdError;

    fn from_str(input: &str) -> Result<Self, IdError> {
        Step::ALL
            .into_iter()
            .find(|step| step.as_str() == input)
            .ok_or_else(|| IdError::new("step", input, "expected a step name"))
    }
}

/// An event on a milestone's own ref. Each one names the milestone it concerns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MilestoneEvent {
    Started {
        milestone: MilestoneId,
    },
    /// Records the hash of the test files at this moment.
    TestsWritten {
        milestone: MilestoneId,
        tests: ContentHash,
    },
    /// Records the hash of the tree.
    ImplementationDone {
        milestone: MilestoneId,
        tree: ContentHash,
    },
    Done {
        milestone: MilestoneId,
        at: Timestamp,
    },
}

impl MilestoneEvent {
    pub const fn milestone(&self) -> MilestoneId {
        match self {
            MilestoneEvent::Started { milestone }
            | MilestoneEvent::TestsWritten { milestone, .. }
            | MilestoneEvent::ImplementationDone { milestone, .. }
            | MilestoneEvent::Done { milestone, .. } => *milestone,
        }
    }

    pub const fn step(&self) -> Step {
        match self {
            MilestoneEvent::Started { .. } => Step::MilestoneStarted,
            MilestoneEvent::TestsWritten { .. } => Step::TestsWritten,
            MilestoneEvent::ImplementationDone { .. } => Step::ImplementationDone,
            MilestoneEvent::Done { .. } => Step::MilestoneDone,
        }
    }
}

/// An event on a fix item's own ref. Each one names the fix item it concerns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixEvent {
    Started { item: FixId },
    Done { item: FixId, at: Timestamp },
}

impl FixEvent {
    pub const fn item(&self) -> FixId {
        match self {
            FixEvent::Started { item } | FixEvent::Done { item, .. } => *item,
        }
    }

    pub const fn step(&self) -> Step {
        match self {
            FixEvent::Started { .. } => Step::ItemStarted,
            FixEvent::Done { .. } => Step::ItemDone,
        }
    }
}

/// Why an event was refused. The state is left as it was.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Refusal {
    #[error("{item}: cannot declare {got}, expected {expected}")]
    OutOfOrder {
        item: WorkItemId,
        got: Step,
        expected: Step,
    },
    #[error("{rejected} cannot start: {open} is open, expected {expected} on it")]
    MilestoneOpen {
        open: MilestoneId,
        expected: Step,
        rejected: MilestoneId,
    },
    #[error("{got} cannot start before {expected}, the next milestone of the plan")]
    OutOfPlan {
        got: MilestoneId,
        expected: MilestoneId,
    },
    #[error("{milestone} is not a milestone of the plan")]
    NotInPlan { milestone: MilestoneId },
    #[error("{got}: {open} is the open item, expected {expected} on it")]
    WrongItem {
        open: WorkItemId,
        got: WorkItemId,
        expected: Step,
    },
    #[error("an event of {got} cannot apply to {expected}")]
    WrongEntity {
        expected: WorkItemId,
        got: WorkItemId,
    },
    #[error("{item} is already recorded")]
    AlreadyRecorded { item: WorkItemId },
    #[error("{item} is not an item of the open round")]
    UnknownItem { item: WorkItemId },
    #[error("{item} is untreated: close the round only after every item is done")]
    UntreatedItem { item: WorkItemId },
    #[error("no round is open")]
    NoRoundOpen,
    #[error("expected round {expected}, got {got}")]
    RoundOutOfSequence { expected: u8, got: u8 },
    #[error("at most {max} rounds of fix")]
    FixRoundsExhausted { max: u8 },
    #[error("a round needs at least one item")]
    EmptyRound,
    #[error("no milestone to review yet")]
    NothingToReview,
    #[error("milestones are over once a round of fix has begun")]
    MilestonePhaseOver,
    #[error("{milestone} is not done: review needs every milestone of the plan")]
    UnfinishedMilestone { milestone: MilestoneId },
    #[error("{mission}: cannot record {got}, the mission is {state}")]
    MissionOutOfOrder {
        mission: MissionId,
        got: MissionStep,
        state: MissionState,
    },
    #[error("{mission} is {state}: work steps need it running")]
    MissionNotRunning {
        mission: MissionId,
        state: MissionState,
    },
    #[error("this concerns {got}, not {expected}")]
    OtherMission { expected: MissionId, got: MissionId },
    #[error("every item of {mission} is done: the same group must request its review")]
    ReviewNotRequested { mission: MissionId },
    #[error("{item} must be created in the group of the verdict or conflict that opens its round")]
    FixOutsideVerdict { item: FixId },
    #[error("{mission} already had {max} merge rounds: a human resolves the next conflict")]
    MergeRoundsExhausted { mission: MissionId, max: u8 },
    #[error("{item} is not the item of the open merge round")]
    NotMergeItem { item: FixId },
    #[error("the verdict lists {item} but the group does not create it")]
    FixNotCreated { item: FixId },
    #[error("the group creates {item} but the verdict does not list it")]
    FixNotListed { item: FixId },
    #[error("the verdict lists {item} twice")]
    FixListedTwice { item: FixId },
    #[error("findings are kept only by the verdict that sends the mission to problem")]
    FindingsOutsideProblem,
    #[error("{findings} findings need as many fix items, got {fixes}")]
    FixesForFindings { findings: usize, fixes: usize },
    #[error("{decision} is {status}: it cannot become {got}")]
    DecisionOutOfOrder {
        decision: DecisionId,
        status: DecisionStatus,
        got: DecisionStatus,
    },
    #[error("the Product refuses the delta: {0}")]
    Product(#[from] crate::product::ProductRefusal),
    #[error("the Architecture refuses the delta: {0}")]
    Architecture(#[from] crate::architecture::ArchitectureRefusal),
    #[error("{decision} cannot be superseded by itself")]
    SupersededByItself { decision: DecisionId },
    #[error("{by} is {status}: only an accepted decision supersedes another")]
    SupersederNotAccepted {
        by: DecisionId,
        status: DecisionStatus,
    },
    #[error("an event of {got} cannot apply to {expected}")]
    OtherDecision {
        expected: DecisionId,
        got: DecisionId,
    },
    #[error("{initiative} is {status}: it cannot become {got}")]
    InitiativeOutOfOrder {
        initiative: InitiativeId,
        status: InitiativeStatus,
        got: InitiativeStatus,
    },
    #[error("an event of {got} cannot apply to {expected}")]
    OtherInitiative {
        expected: InitiativeId,
        got: InitiativeId,
    },
    /// A move of a delivery or a strategic initiative that its life cycle does not allow.
    #[error("{entity} is {status}: it cannot become {got}")]
    MoveOutOfOrder {
        entity: EntityId,
        status: &'static str,
        got: &'static str,
    },
    #[error("an event of {got} cannot apply to {expected}")]
    OtherEntity { expected: EntityId, got: EntityId },
    #[error("{entity} is {status}: a measure is read while it is active")]
    NotMeasurable {
        entity: EntityId,
        status: &'static str,
    },
    /// A drive's content is cleaned once (DEC-0014). `at` is the first clean, in seconds
    /// since the Unix epoch.
    #[error("{drive} was already cleaned at {} (Unix seconds)", .at.as_unix_seconds())]
    DriveCleaned { drive: DriveId, at: Timestamp },
    /// A drive's caps are positive (DEC-0018); `cap` is `bytes` or `files`.
    #[error("{drive}: a cap of zero {cap} is refused, since a drive's caps are positive")]
    ZeroCap { drive: DriveId, cap: &'static str },
    /// Times are in seconds since the Unix epoch.
    #[error("{session} has ended: nothing follows its end")]
    SessionOver { session: SessionId },
    #[error(
        "{session}: an event at {} cannot follow the last heartbeat at {} (Unix seconds)",
        .at.as_unix_seconds(),
        .last.as_unix_seconds()
    )]
    SessionBackwards {
        session: SessionId,
        at: Timestamp,
        last: Timestamp,
    },
    /// Times are in seconds since the Unix epoch.
    #[error("{question} was already answered at {} (Unix seconds): a question is answered once", .at.as_unix_seconds())]
    QuestionAnswered { question: QuestionId, at: Timestamp },
    #[error(
        "{question}: an answer at {} cannot come before the question, asked at {} (Unix seconds)",
        .at.as_unix_seconds(),
        .asked.as_unix_seconds()
    )]
    AnswerBeforeQuestion {
        question: QuestionId,
        at: Timestamp,
        asked: Timestamp,
    },
    #[error("{question}: an answer cannot be blank")]
    BlankAnswer { question: QuestionId },
    #[error("{question}: the agent it is routed to answers or declines it; it is not routed now")]
    QuestionNotRouted { question: QuestionId },
    #[error("{question}: an answer from the record names the reference it read")]
    BlankReference { question: QuestionId },
    #[error("{question}: declining says why the record cannot answer")]
    BlankReason { question: QuestionId },
    #[error("{question} states no assumption, so it cannot become assumed")]
    NothingAssumed { question: QuestionId },
    #[error("{question} is not assumed: only an assumption is contradicted, an answer stands")]
    QuestionNotAssumed { question: QuestionId },
    /// A session is lost only once its last heartbeat is stale; times are in seconds
    /// since the Unix epoch.
    /// Notes are named by [`EntityId`], and `event` by what it does, so every note type
    /// reuses these variants.
    #[error("{note}: {role} cannot {event}")]
    NoteRole {
        note: EntityId,
        role: Role,
        event: &'static str,
    },
    #[error("{note} is {status}: it cannot {event}, only an open note can")]
    NoteNotOpen {
        note: EntityId,
        status: &'static str,
        event: &'static str,
    },
    /// For a note whose life cycle does not start at `open`: `required` is the status the
    /// event needs.
    #[error("{note} is {status}: it cannot {event}, only a note that is {required} can")]
    NoteNotIn {
        note: EntityId,
        status: &'static str,
        event: &'static str,
        required: &'static str,
    },
    #[error(
        "{note}: it cannot be closed at {}, before it was acknowledged, at {} (Unix seconds)",
        .at.as_unix_seconds(),
        .acknowledged.as_unix_seconds()
    )]
    NoteClosedBeforeAcknowledged {
        note: EntityId,
        at: Timestamp,
        acknowledged: Timestamp,
    },
    /// Times are in seconds since the Unix epoch.
    #[error(
        "{note}: an event at {} cannot come before the note was written, at {} (Unix seconds)",
        .at.as_unix_seconds(),
        .written.as_unix_seconds()
    )]
    NoteBackwards {
        note: EntityId,
        at: Timestamp,
        written: Timestamp,
    },
    #[error("{bench}: {error}")]
    BenchRefused {
        bench: crate::id::BenchId,
        error: crate::bench::BenchError,
    },
    #[error("{research}: {error}")]
    ResearchRefused {
        research: ResearchId,
        error: ResearchError,
    },
    #[error("{note} is already at the project scope")]
    NoteAlreadyProject { note: EntityId },
    #[error("{note}: a fix claim cannot link {link}: it links code, a fix item or a milestone")]
    NoteClaimLink { note: EntityId, link: NoteLink },
    #[error("{note}: the link is refused: {error}")]
    NoteLinkRefused { note: EntityId, error: NoteError },
    #[error("{note}: the reason is refused: {error}")]
    NoteReason { note: EntityId, error: NoteError },
    #[error("{session} still runs at {} (Unix seconds): it cannot be recorded as lost", .at.as_unix_seconds())]
    SessionRunning { session: SessionId, at: Timestamp },
}

/// Refuses `text` when it holds a control character (`char::is_control`: a line break, a
/// tab, U+0085), so a free-text field that is printed on one line stays on one line.
pub(crate) fn one_line(
    entity: EntityId,
    field: &'static str,
    text: &str,
) -> Result<(), SnapshotIssue> {
    if text.chars().any(char::is_control) {
        Err(SnapshotIssue::ControlCharacter { entity, field })
    } else {
        Ok(())
    }
}

/// Why a snapshot read from storage cannot be one the fold of its events produced.
/// Deserialization checks the shape of a snapshot; these are the rules between fields.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SnapshotIssue {
    #[error(
        "{decision} has no {field}: a decision says what it gains, what it risks and how big it is"
    )]
    TemplateMissing {
        decision: DecisionId,
        field: &'static str,
    },
    #[error("{decision} carries a delta and no template")]
    DeltaWithoutTemplate { decision: DecisionId },
    #[error("{bench}: {error}")]
    Bench {
        bench: crate::id::BenchId,
        error: crate::bench::BenchError,
    },
    #[error("the Product holds {entry} twice")]
    EntryTwice { entry: crate::product::EntryId },
    #[error("the Architecture holds {entry} twice")]
    ArchitectureEntryTwice { entry: crate::architecture::EntryId },
    #[error("{mission} is at round {round}, past the last round {max}", max = MAX_FIX_ROUNDS)]
    RoundOutOfRange { mission: MissionId, round: u8 },
    #[error("{milestone} is past tests written without a test hash")]
    MissingTestHash { milestone: MilestoneId },
    #[error("{milestone} is past implementation done without a tree hash")]
    MissingTreeHash { milestone: MilestoneId },
    #[error("{item} claims round {round}, outside rounds 1 to {max}", max = MAX_FIX_ROUNDS)]
    FixRoundOutOfRange { item: FixId, round: u8 },
    #[error("{mission} is at merge round {merge_rounds}, past the last merge round {max}", max = MAX_MERGE_ROUNDS)]
    MergeRoundsOutOfRange {
        mission: MissionId,
        merge_rounds: u8,
    },
    #[error("{item} claims merge round {merge_round}, outside merge rounds 1 to {max}, or has a fix round too", max = MAX_MERGE_ROUNDS)]
    MergeRoundOutOfRange { item: FixId, merge_round: u8 },
    #[error("{item} claims merge round {merge_round}, but only {opened} merge rounds are opened")]
    MergeRoundNotOpened {
        item: FixId,
        merge_round: u8,
        opened: u8,
    },
    #[error("{mission}: its open merge item and its state disagree")]
    MergeMismatch { mission: MissionId },
    #[error("{item} belongs to {mission}, not {expected}")]
    FixOfOtherMission {
        item: FixId,
        mission: MissionId,
        expected: MissionId,
    },
    #[error("{item} claims round {round}, but only {opened} rounds are opened")]
    FixRoundNotOpened { item: FixId, round: u8, opened: u8 },
    #[error("{item} is given twice")]
    DuplicateFix { item: FixId },
    #[error("{session} is run by {role}: a session runs an agent role")]
    SessionNotAnAgent { session: SessionId, role: Role },
    #[error("{session} is run by the steward, which is bound to the project and has no mission")]
    SessionStewardWithMission { session: SessionId },
    #[error("{session} is run by {role} and names no mission: only the steward has none")]
    SessionWithoutMission { session: SessionId, role: Role },
    #[error("{initiative}: {error}")]
    InitiativeLinks {
        initiative: InitiativeId,
        error: crate::initiative::InitiativeError,
    },
    #[error("{session} has a heartbeat interval of 0 seconds")]
    SessionZeroInterval { session: SessionId },
    #[error("{session} has a time earlier than the one before it")]
    SessionBackwards { session: SessionId },
    /// The message names the entity and the field, never the value, so it stays one line.
    #[error("{entity}: its {field} holds a control character")]
    ControlCharacter {
        entity: EntityId,
        field: &'static str,
    },
    /// `cap` is `bytes` or `files`, as [`Refusal::ZeroCap`] names it.
    #[error("{drive} is stored with a cap of zero {cap}, since a drive's caps are positive")]
    DriveZeroCap { drive: DriveId, cap: &'static str },
    #[error("{drive} is of scope initiative and names no initiative")]
    DriveWithoutInitiative { drive: DriveId },
    #[error("{drive} is of scope session and names no session")]
    DriveWithoutSession { drive: DriveId },
    #[error("{drive} names an initiative, which only a drive of scope initiative takes")]
    DriveForeignInitiative { drive: DriveId },
    #[error("{drive} names a session, which only a drive of scope session takes")]
    DriveForeignSession { drive: DriveId },
    #[error("{mission}: its held state and its hold disagree")]
    HoldMismatch { mission: MissionId },
    #[error("{question}: {error}")]
    Question {
        question: QuestionId,
        error: QuestionError,
    },
    #[error("{question} has a blank answer")]
    QuestionBlankAnswer { question: QuestionId },
    #[error("{question} is answered before it was asked")]
    QuestionAnsweredBefore { question: QuestionId },
    #[error(
        "{question} keeps a superseded assumption that is not an assumption the human contradicted"
    )]
    QuestionSuperseded { question: QuestionId },
    /// A note breaks a rule of its writing. Notes are named by [`EntityId`] so every note
    /// type reuses these variants.
    #[error("{note}: {error}")]
    Note { note: EntityId, error: NoteError },
    #[error("{note} holds a fix claim by {role}: only a coder or a fixer claims a fix")]
    NoteClaimRole { note: EntityId, role: Role },
    #[error(
        "{note} holds a fix claim linking {link}: a claim links code, a fix item or a milestone"
    )]
    NoteClaimLink { note: EntityId, link: NoteLink },
    #[error("{note} holds a time earlier than the time it was written")]
    NoteBackwards { note: EntityId },
    #[error("{note}: its status and its record of who set it disagree")]
    NoteStatusRecord { note: EntityId },
    /// A ticket whose source contradicts its author.
    #[error("{ticket}: {error}")]
    TicketSource {
        ticket: EntityId,
        error: crate::ticket::TicketError,
    },
    #[error("{note} was set by {role}: only a reviewer or the human sets it")]
    NoteRecordRole { note: EntityId, role: Role },
    #[error("{note} is obsolete with no reason")]
    NoteNoReason { note: EntityId },
    #[error("{note} was closed before it was acknowledged")]
    NoteClosedBeforeAcknowledged { note: EntityId },
    /// A status that only the human sets (DEC-0010) was set by an agent role.
    #[error("{note} is {status}, set by {role}: only the human sets that status (DEC-0010)")]
    NoteGateRole {
        note: EntityId,
        role: Role,
        status: &'static str,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MilestoneState {
    /// In the plan, not begun.
    Planned,
    Started,
    TestsWritten,
    ImplementationDone,
    Done {
        at: Timestamp,
    },
}

impl MilestoneState {
    /// The name of the state, as the snapshot writes it.
    pub const fn name(&self) -> &'static str {
        match self {
            MilestoneState::Planned => "planned",
            MilestoneState::Started => "started",
            MilestoneState::TestsWritten => "tests_written",
            MilestoneState::ImplementationDone => "implementation_done",
            MilestoneState::Done { .. } => "done",
        }
    }

    /// The step this state expects next; `None` once the milestone is done.
    pub const fn next_step(&self) -> Option<Step> {
        match self {
            MilestoneState::Planned => Some(Step::MilestoneStarted),
            MilestoneState::Started => Some(Step::TestsWritten),
            MilestoneState::TestsWritten => Some(Step::ImplementationDone),
            MilestoneState::ImplementationDone => Some(Step::MilestoneDone),
            MilestoneState::Done { .. } => None,
        }
    }

    /// The step an open milestone expects next; `None` when it is not open. Giving the
    /// step only for open states spares callers a case that cannot happen.
    pub const fn open_step(&self) -> Option<Step> {
        match self {
            MilestoneState::Started => Some(Step::TestsWritten),
            MilestoneState::TestsWritten => Some(Step::ImplementationDone),
            MilestoneState::ImplementationDone => Some(Step::MilestoneDone),
            MilestoneState::Planned | MilestoneState::Done { .. } => None,
        }
    }

    pub const fn is_done(&self) -> bool {
        match self {
            MilestoneState::Done { .. } => true,
            MilestoneState::Planned
            | MilestoneState::Started
            | MilestoneState::TestsWritten
            | MilestoneState::ImplementationDone => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixState {
    Pending,
    Started,
    Done { at: Timestamp },
}

impl FixState {
    /// The name of the state, as the snapshot writes it.
    pub const fn name(&self) -> &'static str {
        match self {
            FixState::Pending => "pending",
            FixState::Started => "started",
            FixState::Done { .. } => "done",
        }
    }

    pub const fn is_started(&self) -> bool {
        match self {
            FixState::Started => true,
            FixState::Pending | FixState::Done { .. } => false,
        }
    }

    pub const fn is_done(&self) -> bool {
        match self {
            FixState::Done { .. } => true,
            FixState::Pending | FixState::Started => false,
        }
    }
}

/// The current state of one entity, derived from its definition by folding its events.
/// It is what the latest commit of the entity's ref holds, so a reader shows the entity
/// without replaying its history; replaying gives the same value.
pub trait Snapshot: Clone {
    type Event;

    /// The snapshot after one more event, or why the event is refused.
    fn apply(&self, event: &Self::Event) -> Result<Self, Refusal>;

    /// Whether this snapshot, read from storage, is one the fold could produce, as far
    /// as the entity alone can tell. A reader checks it before trusting the snapshot.
    fn validate(&self) -> Result<(), SnapshotIssue>;

    /// Folds events in order. Stops at the first refusal.
    fn replay<'a>(&self, events: impl IntoIterator<Item = &'a Self::Event>) -> Result<Self, Refusal>
    where
        Self::Event: 'a,
    {
        events
            .into_iter()
            .try_fold(self.clone(), |snapshot, event| snapshot.apply(event))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MilestoneSnapshot {
    pub milestone: Milestone,
    pub state: MilestoneState,
    /// Recorded at "tests written" and kept after the milestone closes, so a test
    /// changed afterwards can be seen by comparison.
    pub tests: Option<ContentHash>,
    /// Recorded at "implementation done".
    pub tree: Option<ContentHash>,
}

impl MilestoneSnapshot {
    pub const fn new(milestone: Milestone) -> Self {
        Self {
            milestone,
            state: MilestoneState::Planned,
            tests: None,
            tree: None,
        }
    }

    /// Whether the tests now differ from those recorded; `None` when none was recorded.
    pub fn tests_changed(&self, current: &ContentHash) -> Option<bool> {
        self.tests.as_ref().map(|recorded| recorded != current)
    }
}

impl Snapshot for MilestoneSnapshot {
    type Event = MilestoneEvent;

    fn apply(&self, event: &MilestoneEvent) -> Result<Self, Refusal> {
        let item = WorkItemId::from(self.milestone.id);
        if event.milestone() != self.milestone.id {
            return Err(Refusal::WrongEntity {
                expected: item,
                got: event.milestone().into(),
            });
        }
        let expected = self
            .state
            .next_step()
            .ok_or(Refusal::AlreadyRecorded { item })?;
        if event.step() != expected {
            return Err(Refusal::OutOfOrder {
                item,
                got: event.step(),
                expected,
            });
        }
        let mut next = self.clone();
        match event {
            MilestoneEvent::Started { .. } => next.state = MilestoneState::Started,
            MilestoneEvent::TestsWritten { tests, .. } => {
                next.state = MilestoneState::TestsWritten;
                next.tests = Some(tests.clone());
            }
            MilestoneEvent::ImplementationDone { tree, .. } => {
                next.state = MilestoneState::ImplementationDone;
                next.tree = Some(tree.clone());
            }
            MilestoneEvent::Done { at, .. } => next.state = MilestoneState::Done { at: *at },
        }
        Ok(next)
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        let milestone = self.milestone.id;
        one_line(
            EntityId::Milestone(milestone),
            "title",
            &self.milestone.title,
        )?;
        let (tested, implemented) = match self.state {
            MilestoneState::Planned | MilestoneState::Started => (false, false),
            MilestoneState::TestsWritten => (true, false),
            MilestoneState::ImplementationDone | MilestoneState::Done { .. } => (true, true),
        };
        if tested && self.tests.is_none() {
            return Err(SnapshotIssue::MissingTestHash { milestone });
        }
        if implemented && self.tree.is_none() {
            return Err(SnapshotIssue::MissingTreeHash { milestone });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixSnapshot {
    pub item: FixItem,
    pub state: FixState,
}

impl FixSnapshot {
    pub const fn new(item: FixItem) -> Self {
        Self {
            item,
            state: FixState::Pending,
        }
    }
}

impl Snapshot for FixSnapshot {
    type Event = FixEvent;

    fn apply(&self, event: &FixEvent) -> Result<Self, Refusal> {
        let item = WorkItemId::from(self.item.id);
        if event.item() != self.item.id {
            return Err(Refusal::WrongEntity {
                expected: item,
                got: event.item().into(),
            });
        }
        let state = match (&self.state, event) {
            (FixState::Pending, FixEvent::Started { .. }) => FixState::Started,
            (FixState::Started, FixEvent::Done { at, .. }) => FixState::Done { at: *at },
            (FixState::Pending, FixEvent::Done { .. }) => {
                return Err(Refusal::OutOfOrder {
                    item,
                    got: event.step(),
                    expected: Step::ItemStarted,
                });
            }
            (FixState::Started, FixEvent::Started { .. }) => {
                return Err(Refusal::OutOfOrder {
                    item,
                    got: event.step(),
                    expected: Step::ItemDone,
                });
            }
            (FixState::Done { .. }, FixEvent::Started { .. } | FixEvent::Done { .. }) => {
                return Err(Refusal::AlreadyRecorded { item });
            }
        };
        Ok(Self {
            item: self.item.clone(),
            state,
        })
    }

    /// Whether the item belongs to its mission and to a round it opened needs the
    /// mission: [`crate::flow::Board::from_snapshots`] checks it.
    fn validate(&self) -> Result<(), SnapshotIssue> {
        one_line(EntityId::Fix(self.item.id), "title", &self.item.title)?;
        let round = self.item.round;
        let merge_round = self.item.merge_round;
        // A merge item belongs to a merge round and to no fix round; any other item to a
        // fix round only.
        if merge_round > 0 {
            if round != 0 || merge_round > MAX_MERGE_ROUNDS {
                return Err(SnapshotIssue::MergeRoundOutOfRange {
                    item: self.item.id,
                    merge_round,
                });
            }
        } else if round == 0 || round > MAX_FIX_ROUNDS {
            return Err(SnapshotIssue::FixRoundOutOfRange {
                item: self.item.id,
                round,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
