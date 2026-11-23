//! Progress of a work item (DEC-0002, DEC-0003).
//!
//! A work item is a milestone, handled by the coder, or a review item, handled by the
//! fixer. Agents declare steps as [`Event`]s; [`Progress::apply`] is a pure function
//! that returns the next state or a [`Refusal`] that says which step was expected. The
//! clock and the hashing belong to the caller: events carry the values.

use std::fmt;
use std::str::FromStr;

use thiserror::Error;

use crate::id::{FixId, IdError, MilestoneId, WorkItemId};

/// A reviewer that still refuses after this many rounds of fix sends the mission to a
/// human (DEC-0002).
pub const MAX_FIX_ROUNDS: u8 = 3;

/// A hash of files, as lowercase hex. The model compares hashes and never computes them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContentHash(String);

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    MilestoneStarted {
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
    MilestoneDone {
        milestone: MilestoneId,
        at: Timestamp,
    },
    /// The reviewer refused: the fixer gets these items, in a numbered round.
    RoundOpened {
        round: u8,
        items: Vec<FixId>,
    },
    ItemStarted {
        item: FixId,
    },
    ItemDone {
        item: FixId,
        at: Timestamp,
    },
    RoundClosed,
    /// The reviewer still refuses an item after the last round.
    ProblemDeclared {
        item: FixId,
    },
}

impl Event {
    pub const fn step(&self) -> Step {
        match self {
            Event::MilestoneStarted { .. } => Step::MilestoneStarted,
            Event::TestsWritten { .. } => Step::TestsWritten,
            Event::ImplementationDone { .. } => Step::ImplementationDone,
            Event::MilestoneDone { .. } => Step::MilestoneDone,
            Event::RoundOpened { .. } => Step::RoundOpened,
            Event::ItemStarted { .. } => Step::ItemStarted,
            Event::ItemDone { .. } => Step::ItemDone,
            Event::RoundClosed => Step::RoundClosed,
            Event::ProblemDeclared { .. } => Step::ProblemDeclared,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkKind {
    Milestone,
    ReviewItem,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkState {
    /// Listed but not begun: review items of a round.
    Pending,
    Started,
    TestsWritten,
    ImplementationDone,
    Done {
        at: Timestamp,
    },
    /// Refused again after the last round: a human decides.
    Problem,
}

impl WorkState {
    /// The step a milestone in this state expects next.
    const fn next_milestone_step(&self) -> Option<Step> {
        match self {
            WorkState::Started => Some(Step::TestsWritten),
            WorkState::TestsWritten => Some(Step::ImplementationDone),
            WorkState::ImplementationDone => Some(Step::MilestoneDone),
            WorkState::Pending | WorkState::Done { .. } | WorkState::Problem => None,
        }
    }

    const fn is_started(&self) -> bool {
        match self {
            WorkState::Started => true,
            WorkState::Pending
            | WorkState::TestsWritten
            | WorkState::ImplementationDone
            | WorkState::Done { .. }
            | WorkState::Problem => false,
        }
    }

    const fn is_finished(&self) -> bool {
        match self {
            WorkState::Done { .. } | WorkState::Problem => true,
            WorkState::Pending
            | WorkState::Started
            | WorkState::TestsWritten
            | WorkState::ImplementationDone => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkItem {
    pub id: WorkItemId,
    pub kind: WorkKind,
    pub state: WorkState,
    /// Recorded at "tests written" and kept after the milestone closes, so a test
    /// changed afterwards can be seen by comparison.
    pub tests: Option<ContentHash>,
    /// Recorded at "implementation done".
    pub tree: Option<ContentHash>,
}

impl WorkItem {
    fn new(id: WorkItemId, kind: WorkKind, state: WorkState) -> Self {
        Self {
            id,
            kind,
            state,
            tests: None,
            tree: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    number: u8,
    items: Vec<WorkItem>,
    closed: bool,
}

impl Round {
    pub const fn number(&self) -> u8 {
        self.number
    }

    pub fn items(&self) -> &[WorkItem] {
        &self.items
    }

    pub const fn is_closed(&self) -> bool {
        self.closed
    }
}

/// Everything recorded about a mission's work items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    /// The mission's milestones, in the order they must run.
    plan: Vec<MilestoneId>,
    milestones: Vec<WorkItem>,
    rounds: Vec<Round>,
}

impl Progress {
    pub fn new(plan: Vec<MilestoneId>) -> Self {
        Self {
            plan,
            milestones: Vec::new(),
            rounds: Vec::new(),
        }
    }

    pub fn milestones(&self) -> &[WorkItem] {
        &self.milestones
    }

    pub fn rounds(&self) -> &[Round] {
        &self.rounds
    }

    /// The milestone that is started and not yet closed, if any.
    pub fn open_milestone(&self) -> Option<&WorkItem> {
        self.milestones
            .iter()
            .find(|m| m.state.next_milestone_step().is_some())
    }

    pub fn work_item(&self, id: &WorkItemId) -> Option<&WorkItem> {
        self.milestones
            .iter()
            .chain(self.rounds.iter().flat_map(|r| r.items.iter()))
            .find(|item| &item.id == id)
    }

    /// The hash of the test files recorded at "tests written", for the reviewer to
    /// compare with the tests as they are now.
    pub fn tests_hash(&self, milestone: &WorkItemId) -> Option<&ContentHash> {
        self.work_item(milestone)?.tests.as_ref()
    }

    /// The hash of the tree recorded at "implementation done".
    pub fn tree_hash(&self, milestone: &WorkItemId) -> Option<&ContentHash> {
        self.work_item(milestone)?.tree.as_ref()
    }

    /// Whether the tests now differ from those recorded; `None` when none was recorded.
    pub fn tests_changed(&self, milestone: &WorkItemId, current: &ContentHash) -> Option<bool> {
        self.tests_hash(milestone)
            .map(|recorded| recorded != current)
    }

    pub fn problems(&self) -> impl Iterator<Item = &WorkItem> {
        self.rounds
            .iter()
            .flat_map(|r| r.items.iter())
            .filter(|item| item.state == WorkState::Problem)
    }

    pub fn has_problem(&self) -> bool {
        self.problems().next().is_some()
    }

    /// Applies an event, or says why it comes out of order. Nothing is changed on refusal.
    pub fn apply(&self, event: &Event) -> Result<Progress, Refusal> {
        let mut next = self.clone();
        match event {
            Event::MilestoneStarted { milestone } => next.start_milestone(*milestone)?,
            Event::TestsWritten { milestone, tests } => {
                let item = next.advance_milestone(&(*milestone).into(), Step::TestsWritten)?;
                item.state = WorkState::TestsWritten;
                item.tests = Some(tests.clone());
            }
            Event::ImplementationDone { milestone, tree } => {
                let item =
                    next.advance_milestone(&(*milestone).into(), Step::ImplementationDone)?;
                item.state = WorkState::ImplementationDone;
                item.tree = Some(tree.clone());
            }
            Event::MilestoneDone { milestone, at } => {
                next.advance_milestone(&(*milestone).into(), Step::MilestoneDone)?
                    .state = WorkState::Done { at: *at };
            }
            Event::RoundOpened { round, items } => {
                let items: Vec<WorkItemId> = items.iter().copied().map(WorkItemId::from).collect();
                next.open_round(*round, &items)?
            }
            Event::ItemStarted { item } => next.start_item(&(*item).into())?,
            Event::ItemDone { item, at } => next.finish_item(&(*item).into(), *at)?,
            Event::RoundClosed => next.close_round()?,
            Event::ProblemDeclared { item } => next.declare_problem(&(*item).into())?,
        }
        Ok(next)
    }

    fn check_milestone_phase(&self) -> Result<(), Refusal> {
        if self.rounds.is_empty() {
            Ok(())
        } else {
            Err(Refusal::MilestonePhaseOver)
        }
    }

    fn start_milestone(&mut self, id: MilestoneId) -> Result<(), Refusal> {
        self.check_milestone_phase()?;
        if let Some((open, expected)) = self
            .open_milestone()
            .and_then(|m| Some((m.id, m.state.next_milestone_step()?)))
            && let WorkItemId::Milestone(open) = open
        {
            return Err(Refusal::MilestoneOpen {
                open,
                expected,
                rejected: id,
            });
        }
        let item = WorkItemId::from(id);
        if self.work_item(&item).is_some() {
            return Err(Refusal::AlreadyRecorded { item });
        }
        if !self.plan.contains(&id) {
            return Err(Refusal::NotInPlan { milestone: id });
        }
        if let Some(expected) = self
            .plan
            .iter()
            .copied()
            .find(|planned| self.work_item(&WorkItemId::from(*planned)).is_none())
            && expected != id
        {
            return Err(Refusal::OutOfPlan { got: id, expected });
        }
        self.milestones
            .push(WorkItem::new(item, WorkKind::Milestone, WorkState::Started));
        Ok(())
    }

    /// Checks that `got` is what the open milestone expects, and hands it back to be
    /// moved to its next state.
    fn advance_milestone(&mut self, id: &WorkItemId, got: Step) -> Result<&mut WorkItem, Refusal> {
        self.check_milestone_phase()?;
        let Some(open) = self
            .milestones
            .iter_mut()
            .find(|m| m.state.next_milestone_step().is_some())
        else {
            return Err(Refusal::OutOfOrder {
                item: *id,
                got,
                expected: Step::MilestoneStarted,
            });
        };
        let Some(expected) = open.state.next_milestone_step() else {
            return Err(Refusal::NothingToReview);
        };
        if &open.id != id {
            return Err(Refusal::WrongItem {
                open: open.id,
                got: *id,
                expected,
            });
        }
        if expected != got {
            return Err(Refusal::OutOfOrder {
                item: *id,
                got,
                expected,
            });
        }
        Ok(open)
    }

    fn open_round(&mut self, number: u8, items: &[WorkItemId]) -> Result<(), Refusal> {
        if let Some(open) = self.rounds.iter().find(|r| !r.closed) {
            return Err(Refusal::RoundOpen { round: open.number });
        }
        if let Some(open) = self.open_milestone()
            && let Some(expected) = open.state.next_milestone_step()
        {
            return Err(Refusal::OutOfOrder {
                item: open.id,
                got: Step::RoundOpened,
                expected,
            });
        }
        if self.milestones.is_empty() {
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
        for (position, id) in items.iter().enumerate() {
            let repeated = items.iter().skip(position + 1).any(|other| other == id);
            if repeated || self.work_item(id).is_some() {
                return Err(Refusal::AlreadyRecorded { item: *id });
            }
        }
        self.rounds.push(Round {
            number,
            items: items
                .iter()
                .map(|id| WorkItem::new(*id, WorkKind::ReviewItem, WorkState::Pending))
                .collect(),
            closed: false,
        });
        Ok(())
    }

    fn open_round_mut(&mut self) -> Result<&mut Round, Refusal> {
        self.rounds
            .iter_mut()
            .find(|r| !r.closed)
            .ok_or(Refusal::NoRoundOpen)
    }

    fn start_item(&mut self, id: &WorkItemId) -> Result<(), Refusal> {
        let round = self.open_round_mut()?;
        let state = round
            .items
            .iter()
            .find(|i| &i.id == id)
            .map(|i| &i.state)
            .ok_or(Refusal::UnknownItem { item: *id })?;
        if state.is_finished() {
            return Err(Refusal::AlreadyRecorded { item: *id });
        }
        if let Some(open) = round.items.iter().find(|i| i.state.is_started()) {
            return Err(Refusal::OutOfOrder {
                item: open.id,
                got: Step::ItemStarted,
                expected: Step::ItemDone,
            });
        }
        if let Some(item) = round.items.iter_mut().find(|i| &i.id == id) {
            item.state = WorkState::Started;
        }
        Ok(())
    }

    fn finish_item(&mut self, id: &WorkItemId, at: Timestamp) -> Result<(), Refusal> {
        let round = self.open_round_mut()?;
        let state = round
            .items
            .iter()
            .find(|i| &i.id == id)
            .map(|i| &i.state)
            .ok_or(Refusal::UnknownItem { item: *id })?;
        if state.is_finished() {
            return Err(Refusal::AlreadyRecorded { item: *id });
        }
        if !state.is_started() {
            if let Some(open) = round.items.iter().find(|i| i.state.is_started()) {
                return Err(Refusal::WrongItem {
                    open: open.id,
                    got: *id,
                    expected: Step::ItemDone,
                });
            }
            return Err(Refusal::OutOfOrder {
                item: *id,
                got: Step::ItemDone,
                expected: Step::ItemStarted,
            });
        }
        if let Some(item) = round.items.iter_mut().find(|i| &i.id == id) {
            item.state = WorkState::Done { at };
        }
        Ok(())
    }

    fn close_round(&mut self) -> Result<(), Refusal> {
        let round = self.open_round_mut()?;
        if let Some(untreated) = round.items.iter().find(|i| !i.state.is_finished()) {
            return Err(Refusal::UntreatedItem { item: untreated.id });
        }
        round.closed = true;
        Ok(())
    }

    fn declare_problem(&mut self, id: &WorkItemId) -> Result<(), Refusal> {
        if let Some(open) = self.rounds.iter().find(|r| !r.closed) {
            return Err(Refusal::RoundOpen { round: open.number });
        }
        if self.rounds.len() < usize::from(MAX_FIX_ROUNDS) {
            return Err(Refusal::ProblemTooEarly {
                rounds: u8::try_from(self.rounds.len()).unwrap_or(u8::MAX),
                required: MAX_FIX_ROUNDS,
            });
        }
        let item = self
            .rounds
            .last_mut()
            .and_then(|r| r.items.iter_mut().find(|i| &i.id == id))
            .ok_or(Refusal::UnknownItem { item: *id })?;
        if item.state == WorkState::Problem {
            return Err(Refusal::AlreadyRecorded { item: *id });
        }
        item.state = WorkState::Problem;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
