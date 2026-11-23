//! Progress of a work item (DEC-0002, DEC-0003, DEC-0009).
//!
//! A work item is a milestone, handled by the coder, or a fix item, handled by the
//! fixer. Each is an entity with its own events and a [`Snapshot`] folded from them.
//! [`Progress`] holds the snapshots of one mission and applies the rules that span
//! several of them. Every function is pure and returns the next state or a [`Refusal`]
//! that says which step was expected. The clock and the hashing belong to the caller:
//! events carry the values.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::entity::{FixItem, Milestone};
use crate::id::{FixId, IdError, MilestoneId, WorkItemId};

/// A reviewer that still refuses after this many rounds of fix sends the mission to a
/// human (DEC-0002).
pub const MAX_FIX_ROUNDS: u8 = 3;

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
    RoundOpened,
    ItemStarted,
    ItemDone,
    RoundClosed,
    ProblemDeclared,
}

impl Step {
    pub const ALL: [Step; 9] = [
        Step::MilestoneStarted,
        Step::TestsWritten,
        Step::ImplementationDone,
        Step::MilestoneDone,
        Step::RoundOpened,
        Step::ItemStarted,
        Step::ItemDone,
        Step::RoundClosed,
        Step::ProblemDeclared,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Step::MilestoneStarted => "milestone started",
            Step::TestsWritten => "tests written",
            Step::ImplementationDone => "implementation done",
            Step::MilestoneDone => "milestone done",
            Step::RoundOpened => "round opened",
            Step::ItemStarted => "review item started",
            Step::ItemDone => "review item done",
            Step::RoundClosed => "round closed",
            Step::ProblemDeclared => "problem declared",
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
#[derive(Debug, Clone, PartialEq, Eq)]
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixEvent {
    Started {
        item: FixId,
    },
    Done {
        item: FixId,
        at: Timestamp,
    },
    /// The reviewer still refuses this item after the last round.
    ProblemDeclared {
        item: FixId,
    },
}

impl FixEvent {
    pub const fn item(&self) -> FixId {
        match self {
            FixEvent::Started { item }
            | FixEvent::Done { item, .. }
            | FixEvent::ProblemDeclared { item } => *item,
        }
    }

    pub const fn step(&self) -> Step {
        match self {
            FixEvent::Started { .. } => Step::ItemStarted,
            FixEvent::Done { .. } => Step::ItemDone,
            FixEvent::ProblemDeclared { .. } => Step::ProblemDeclared,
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
    #[error("round {round} is still open")]
    RoundOpen { round: u8 },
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
    #[error("only {rounds} rounds closed, a problem needs {required}")]
    ProblemTooEarly { rounds: u8, required: u8 },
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
    Done {
        at: Timestamp,
    },
    /// Refused again after the last round: a human decides.
    Problem,
}

impl FixState {
    const fn is_started(&self) -> bool {
        match self {
            FixState::Started => true,
            FixState::Pending | FixState::Done { .. } | FixState::Problem => false,
        }
    }

    const fn is_finished(&self) -> bool {
        match self {
            FixState::Done { .. } | FixState::Problem => true,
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
            (FixState::Done { .. }, FixEvent::ProblemDeclared { .. }) => FixState::Problem,
            (FixState::Pending, FixEvent::Done { .. } | FixEvent::ProblemDeclared { .. }) => {
                return Err(Refusal::OutOfOrder {
                    item,
                    got: event.step(),
                    expected: Step::ItemStarted,
                });
            }
            (FixState::Started, FixEvent::Started { .. } | FixEvent::ProblemDeclared { .. }) => {
                return Err(Refusal::OutOfOrder {
                    item,
                    got: event.step(),
                    expected: Step::ItemDone,
                });
            }
            (FixState::Done { .. }, FixEvent::Started { .. } | FixEvent::Done { .. })
            | (
                FixState::Problem,
                FixEvent::Started { .. } | FixEvent::Done { .. } | FixEvent::ProblemDeclared { .. },
            ) => return Err(Refusal::AlreadyRecorded { item }),
        };
        Ok(Self {
            item: self.item.clone(),
            state,
        })
    }
}

/// What may be declared on a mission's work items. Milestone and fix item steps are
/// the events of those entities; rounds span several fix items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Milestone(MilestoneEvent),
    Fix(FixEvent),
    /// The reviewer refused: the fixer gets these items, in a numbered round.
    RoundOpened {
        round: u8,
        items: Vec<FixItem>,
    },
    RoundClosed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Round {
    number: u8,
    closed: bool,
}

impl Round {
    pub const fn number(&self) -> u8 {
        self.number
    }

    pub const fn is_closed(&self) -> bool {
        self.closed
    }
}

/// The snapshots of a mission's milestones and fix items, and the rules that span
/// several of them: one open milestone at a time, in the order of the plan, one fix
/// item in progress at a time, and rounds that close only when every item is treated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    /// In the order of the plan.
    milestones: Vec<MilestoneSnapshot>,
    rounds: Vec<Round>,
    fixes: Vec<FixSnapshot>,
}

impl Progress {
    /// Starts from the mission's milestones, in the order of its plan.
    pub fn new(plan: Vec<Milestone>) -> Self {
        Self {
            milestones: plan.into_iter().map(MilestoneSnapshot::new).collect(),
            rounds: Vec::new(),
            fixes: Vec::new(),
        }
    }

    pub fn milestones(&self) -> &[MilestoneSnapshot] {
        &self.milestones
    }

    pub fn milestone(&self, id: MilestoneId) -> Option<&MilestoneSnapshot> {
        self.milestones.iter().find(|m| m.milestone.id == id)
    }

    pub fn fixes(&self) -> &[FixSnapshot] {
        &self.fixes
    }

    pub fn fix(&self, id: FixId) -> Option<&FixSnapshot> {
        self.fixes.iter().find(|f| f.item.id == id)
    }

    pub fn rounds(&self) -> &[Round] {
        &self.rounds
    }

    /// The milestone that is started and not yet closed, if any.
    pub fn open_milestone(&self) -> Option<&MilestoneSnapshot> {
        self.open_milestone_step().map(|(milestone, _)| milestone)
    }

    fn open_milestone_step(&self) -> Option<(&MilestoneSnapshot, Step)> {
        self.milestones
            .iter()
            .find_map(|m| m.state.open_step().map(|step| (m, step)))
    }

    /// The hash of the test files recorded at "tests written", for the reviewer to
    /// compare with the tests as they are now.
    pub fn tests_hash(&self, milestone: MilestoneId) -> Option<&ContentHash> {
        self.milestone(milestone)?.tests.as_ref()
    }

    /// The hash of the tree recorded at "implementation done".
    pub fn tree_hash(&self, milestone: MilestoneId) -> Option<&ContentHash> {
        self.milestone(milestone)?.tree.as_ref()
    }

    /// Whether the tests now differ from those recorded; `None` when none was recorded.
    pub fn tests_changed(&self, milestone: MilestoneId, current: &ContentHash) -> Option<bool> {
        self.milestone(milestone)?.tests_changed(current)
    }

    pub fn problems(&self) -> impl Iterator<Item = &FixSnapshot> {
        self.fixes.iter().filter(|f| f.state == FixState::Problem)
    }

    pub fn has_problem(&self) -> bool {
        self.problems().next().is_some()
    }

    /// Applies an event, or says why it comes out of order. Nothing is changed on refusal.
    pub fn apply(&self, event: &Event) -> Result<Progress, Refusal> {
        let mut next = self.clone();
        match event {
            Event::Milestone(event) => next.apply_milestone(event)?,
            Event::Fix(FixEvent::ProblemDeclared { item }) => next.declare_problem(*item)?,
            Event::Fix(event @ (FixEvent::Started { .. } | FixEvent::Done { .. })) => {
                next.apply_fix(event)?;
            }
            Event::RoundOpened { round, items } => next.open_round(*round, items)?,
            Event::RoundClosed => next.close_round()?,
        }
        Ok(next)
    }

    fn apply_milestone(&mut self, event: &MilestoneEvent) -> Result<(), Refusal> {
        if !self.rounds.is_empty() {
            return Err(Refusal::MilestonePhaseOver);
        }
        let id = event.milestone();
        if let Some((open, expected)) = self.open_milestone_step() {
            let open = open.milestone.id;
            match event {
                MilestoneEvent::Started { .. } => {
                    return Err(Refusal::MilestoneOpen {
                        open,
                        expected,
                        rejected: id,
                    });
                }
                MilestoneEvent::TestsWritten { .. }
                | MilestoneEvent::ImplementationDone { .. }
                | MilestoneEvent::Done { .. } => {
                    if open != id {
                        return Err(Refusal::WrongItem {
                            open: open.into(),
                            got: id.into(),
                            expected,
                        });
                    }
                }
            }
        }
        let next_planned = self
            .milestones
            .iter()
            .find(|m| !m.state.is_done())
            .map(|m| m.milestone.id);
        let snapshot = self
            .milestones
            .iter_mut()
            .find(|m| m.milestone.id == id)
            .ok_or(Refusal::NotInPlan { milestone: id })?;
        if let MilestoneEvent::Started { .. } = event
            && !snapshot.state.is_done()
            && let Some(expected) = next_planned
            && expected != id
        {
            return Err(Refusal::OutOfPlan { got: id, expected });
        }
        *snapshot = snapshot.apply(event)?;
        Ok(())
    }

    fn open_round_number(&self) -> Result<u8, Refusal> {
        self.rounds
            .iter()
            .find(|r| !r.closed)
            .map(Round::number)
            .ok_or(Refusal::NoRoundOpen)
    }

    fn apply_fix(&mut self, event: &FixEvent) -> Result<(), Refusal> {
        let round = self.open_round_number()?;
        let id = event.item();
        let item = WorkItemId::from(id);
        let in_progress = self
            .fixes
            .iter()
            .find(|f| f.item.round == round && f.state.is_started())
            .map(|f| f.item.id);
        let snapshot = self
            .fixes
            .iter_mut()
            .find(|f| f.item.id == id && f.item.round == round)
            .ok_or(Refusal::UnknownItem { item })?;
        if snapshot.state.is_finished() {
            return Err(Refusal::AlreadyRecorded { item });
        }
        if let Some(open) = in_progress
            && open != id
        {
            return Err(match event {
                FixEvent::Started { .. } => Refusal::OutOfOrder {
                    item: open.into(),
                    got: Step::ItemStarted,
                    expected: Step::ItemDone,
                },
                FixEvent::Done { .. } | FixEvent::ProblemDeclared { .. } => Refusal::WrongItem {
                    open: open.into(),
                    got: item,
                    expected: Step::ItemDone,
                },
            });
        }
        *snapshot = snapshot.apply(event)?;
        Ok(())
    }

    fn open_round(&mut self, number: u8, items: &[FixItem]) -> Result<(), Refusal> {
        if let Some(open) = self.rounds.iter().find(|r| !r.closed) {
            return Err(Refusal::RoundOpen { round: open.number });
        }
        if let Some((open, expected)) = self.open_milestone_step() {
            return Err(Refusal::OutOfOrder {
                item: open.milestone.id.into(),
                got: Step::RoundOpened,
                expected,
            });
        }
        if self.milestones.iter().all(|m| !m.state.is_done()) {
            return Err(Refusal::NothingToReview);
        }
        if self.rounds.len() >= usize::from(MAX_FIX_ROUNDS) {
            return Err(Refusal::FixRoundsExhausted {
                max: MAX_FIX_ROUNDS,
            });
        }
        let expected = u8::try_from(self.rounds.len() + 1).unwrap_or(u8::MAX);
        if number != expected {
            return Err(Refusal::RoundOutOfSequence {
                expected,
                got: number,
            });
        }
        if items.is_empty() {
            return Err(Refusal::EmptyRound);
        }
        for (position, item) in items.iter().enumerate() {
            let repeated = items
                .iter()
                .skip(position + 1)
                .any(|other| other.id == item.id);
            if repeated || self.fix(item.id).is_some() {
                return Err(Refusal::AlreadyRecorded {
                    item: item.id.into(),
                });
            }
            if item.round != number {
                return Err(Refusal::RoundOutOfSequence {
                    expected: number,
                    got: item.round,
                });
            }
        }
        self.rounds.push(Round {
            number,
            closed: false,
        });
        self.fixes
            .extend(items.iter().cloned().map(FixSnapshot::new));
        Ok(())
    }

    fn close_round(&mut self) -> Result<(), Refusal> {
        let number = self.open_round_number()?;
        if let Some(untreated) = self
            .fixes
            .iter()
            .find(|f| f.item.round == number && !f.state.is_finished())
        {
            return Err(Refusal::UntreatedItem {
                item: untreated.item.id.into(),
            });
        }
        if let Some(round) = self.rounds.iter_mut().find(|r| r.number == number) {
            round.closed = true;
        }
        Ok(())
    }

    fn declare_problem(&mut self, id: FixId) -> Result<(), Refusal> {
        if let Some(open) = self.rounds.iter().find(|r| !r.closed) {
            return Err(Refusal::RoundOpen { round: open.number });
        }
        if self.rounds.len() < usize::from(MAX_FIX_ROUNDS) {
            return Err(Refusal::ProblemTooEarly {
                rounds: u8::try_from(self.rounds.len()).unwrap_or(u8::MAX),
                required: MAX_FIX_ROUNDS,
            });
        }
        let last = self.rounds.last().map(Round::number);
        let snapshot = self
            .fixes
            .iter_mut()
            .find(|f| f.item.id == id && Some(f.item.round) == last)
            .ok_or(Refusal::UnknownItem { item: id.into() })?;
        *snapshot = snapshot.apply(&FixEvent::ProblemDeclared { item: id })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
