//! The flow of a mission (DEC-0002, DEC-0009).
//!
//! A mission has its own events and a [`MissionSnapshot`] folded from them: draft,
//! ready, running, review, then done or problem. A [`Board`] holds the snapshots of one
//! mission, its milestones and its fix items, and applies the rules that span several
//! of them. What an agent or a human declares becomes a [`Group`] of changes, one per
//! entity touched, meant to be pushed together. Nothing here reads or writes a ref.

use std::fmt;
use std::slice;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::change::{ChangeId, CheckRun};
use crate::entity::{FixItem, Milestone, Mission, PlanIssue};
use crate::gate::ReviewRoute;
use crate::id::{EntityId, EntityKind, FixId, MilestoneId, MissionId, QuestionId, WorkItemId};
use crate::progress::{
    ContentHash, FixEvent, FixSnapshot, MAX_FIX_ROUNDS, MAX_MERGE_ROUNDS, MilestoneEvent,
    MilestoneSnapshot, MilestoneState, Refusal, Snapshot, SnapshotIssue, Step, one_line,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissionState {
    /// Written, not yet validated by a human.
    Draft,
    /// Validated: the coder may start.
    Ready,
    /// The coder works on milestones or on a merge round, or the fixer on a round of fix
    /// items.
    Running,
    /// The change is open and the host's checks run on its head (DEC-0064).
    Checks,
    /// Waiting for the reviewer's verdict.
    Review,
    /// The review is valid and a human's approval merges the change (DEC-0064).
    Human,
    /// The reviewer found it valid.
    Done,
    /// Refused after the last round of fix: a human decides.
    Problem,
    /// A human gave up a mission in problem; a new mission takes the work up.
    Abandoned,
    /// Stopped for a reason only a human can clear (DEC-0025): the snapshot's hold says
    /// why and where it goes back to.
    Held,
}

impl MissionState {
    pub const fn as_str(self) -> &'static str {
        match self {
            MissionState::Draft => "draft",
            MissionState::Ready => "ready",
            MissionState::Running => "running",
            MissionState::Checks => "checks",
            MissionState::Review => "review",
            MissionState::Human => "human",
            MissionState::Done => "done",
            MissionState::Problem => "problem",
            MissionState::Abandoned => "abandoned",
            MissionState::Held => "held",
        }
    }
}

impl MissionState {
    pub const ALL: [MissionState; 10] = [
        MissionState::Draft,
        MissionState::Ready,
        MissionState::Running,
        MissionState::Checks,
        MissionState::Review,
        MissionState::Human,
        MissionState::Done,
        MissionState::Problem,
        MissionState::Abandoned,
        MissionState::Held,
    ];
}

/// A state name that the entity type does not have.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{kind} has no state {input:?}: expected one of {}", if .expected.is_empty() { "none".to_owned() } else { .expected.join(", ") })]
pub struct StateError {
    pub kind: EntityKind,
    pub input: String,
    pub expected: &'static [&'static str],
}

/// The names of a type's states, as its snapshot writes them.
pub const fn state_names(kind: EntityKind) -> &'static [&'static str] {
    match kind {
        EntityKind::Mission => &[
            "draft",
            "ready",
            "running",
            "checks",
            "review",
            "human",
            "done",
            "problem",
            "abandoned",
            "held",
        ],
        EntityKind::Milestone => &[
            "planned",
            "started",
            "tests_written",
            "implementation_done",
            "done",
        ],
        EntityKind::Fix => &["pending", "started", "done"],
        EntityKind::Decision => &["proposed", "draft", "accepted", "rejected", "superseded"],
        // A drive has no state: it is created and stays as it is.
        EntityKind::Drive => &[],
        // Computed by the reader from the time, not written (DEC-0016).
        EntityKind::Session => &["running", "stale", "ended", "lost"],
        EntityKind::Question => &["open", "answered", "assumed"],
        EntityKind::Trap => &["active", "obsolete"],
        EntityKind::Delivery => &["draft", "planned", "active", "review", "done", "abandoned"],
        EntityKind::Initiative => &[
            "draft", "planned", "active", "review", "achieved", "dropped",
        ],
        EntityKind::Ticket => &[
            "triage",
            "backlog",
            "shaping",
            "planned",
            "in_progress",
            "done",
            "wont_do",
        ],
        // The Product and the Architecture have no state: their entries carry their own.
        EntityKind::Product | EntityKind::Architecture => &[],
        EntityKind::Research => &["current", "stale"],
        EntityKind::Bench => &[
            "asked",
            "researching",
            "trying",
            "workshop",
            "recommended",
            "decided",
            "dropped",
        ],
        EntityKind::Pitch => &["idea", "exploring", "shaped", "bet", "dropped"],
    }
}

/// The state name `input` of a type, checked against the names it has.
pub fn parse_state(kind: EntityKind, input: &str) -> Result<&'static str, StateError> {
    let expected = state_names(kind);
    expected
        .iter()
        .copied()
        .find(|name| *name == input)
        .ok_or_else(|| StateError {
            kind,
            input: input.to_owned(),
            expected,
        })
}

impl fmt::Display for MissionState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Valid,
    NotValid,
}

impl Verdict {
    pub const fn as_str(self) -> &'static str {
        match self {
            Verdict::Valid => "valid",
            Verdict::NotValid => "not valid",
        }
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What a human decides for a mission in problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Resolution {
    /// The work stands as it is, despite the reviewer.
    Done,
    /// The work is given up.
    Abandoned,
}

impl Resolution {
    pub const fn as_str(self) -> &'static str {
        match self {
            Resolution::Done => "done",
            Resolution::Abandoned => "abandoned",
        }
    }
}

impl fmt::Display for Resolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One finding of the reviewer: the title is its first line, the body the whole text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub title: String,
    pub body: String,
}

/// An event on a mission's own ref.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissionEvent {
    /// A human validated the mission.
    Validated { mission: MissionId },
    /// The first milestone started.
    Started { mission: MissionId },
    /// The last milestone, or the last fix item of a round, is done.
    ReviewRequested { mission: MissionId },
    /// The server opened the mission's change on the code host: its checks run at the
    /// change's head (DEC-0064, DEC-0107).
    ChangeOpened {
        mission: MissionId,
        change: ChangeId,
    },
    /// A run of the host's checks, at the change's head, as the server saw it. The mission
    /// stays in `checks`: only the runs' sum moves it.
    ChecksRecorded { mission: MissionId, run: CheckRun },
    /// The host's checks passed at the change's head: the reviewer may start. `route` is
    /// where a valid review will send the mission under the policies of that moment
    /// (DEC-0074); a record that has none follows the mission's own `human_gate`.
    ChecksPassed {
        mission: MissionId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        route: Option<ReviewRoute>,
    },
    /// A run of the host's checks failed at the change's head. It opens a round of fix like
    /// a `not valid` verdict does, with one item per failure, listed in `fixes`; after the
    /// last round it opens none, and the mission goes to problem with the failures kept in
    /// `findings` (DEC-0021, DEC-0032). No agent read the failure first.
    ChecksFailed {
        mission: MissionId,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fixes: Vec<FixId>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        findings: Vec<Finding>,
    },
    /// The review is valid and the mission goes through a human before it merges.
    HumanRequested { mission: MissionId },
    /// A human approved the change, which merges it.
    HumanApproved { mission: MissionId },
    /// The server merged the change by squash: the mission is done and nothing is left to
    /// merge. Without it, a done mission with a change still waits for its merge.
    Merged { mission: MissionId },
    /// The reviewer's verdict. A `not valid` one that opens a round lists the fix items
    /// of that round in the order of the findings (DEC-0031); the one after the last
    /// round keeps the findings (DEC-0032). Both lists are empty otherwise, and a verdict
    /// stored before them reads back with none.
    Verdict {
        mission: MissionId,
        verdict: Verdict,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fixes: Vec<FixId>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        findings: Vec<Finding>,
    },
    /// A human decided what becomes of a mission in problem.
    Resolved {
        mission: MissionId,
        resolution: Resolution,
    },
    /// A mission stopped for a reason only a human can clear. The reason and the next
    /// command are one line each.
    Held {
        mission: MissionId,
        reason: String,
        next: String,
    },
    /// A human returned a held mission to the state it was held in.
    Released { mission: MissionId },
    /// A human gave up a mission that is not closed.
    Abandoned { mission: MissionId },
    /// The merge of a done mission conflicted: it goes back to running for a merge round
    /// whose only item is `fix` (DEC-0042). `base` is the commit the merge was tried on
    /// and `paths` the conflicting files.
    Conflicted {
        mission: MissionId,
        base: String,
        paths: Vec<String>,
        fix: FixId,
    },
    /// The human contradicted an assumption the mission relied on (DEC-0066): it goes back
    /// to running in a new round of fix whose only item is `fix`.
    Contradicted {
        mission: MissionId,
        question: QuestionId,
        fix: FixId,
    },
}

/// What a mission event does, for refusals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissionStep {
    Validated,
    Started,
    ReviewRequested,
    ChangeOpened,
    ChecksRecorded,
    ChecksPassed,
    ChecksFailed,
    HumanRequested,
    HumanApproved,
    Merged,
    Verdict,
    Resolved,
    Held,
    Released,
    Abandoned,
    Conflicted,
    Contradiction,
}

impl MissionStep {
    pub const fn as_str(self) -> &'static str {
        match self {
            MissionStep::Validated => "validation",
            MissionStep::Started => "start",
            MissionStep::ReviewRequested => "review request",
            MissionStep::ChangeOpened => "change opening",
            MissionStep::ChecksRecorded => "checks recording",
            MissionStep::ChecksPassed => "checks passing",
            MissionStep::ChecksFailed => "checks failure",
            MissionStep::HumanRequested => "human request",
            MissionStep::HumanApproved => "human approval",
            MissionStep::Merged => "merge",
            MissionStep::Verdict => "verdict",
            MissionStep::Resolved => "resolution",
            MissionStep::Held => "hold",
            MissionStep::Released => "release",
            MissionStep::Abandoned => "abandonment",
            MissionStep::Conflicted => "conflict",
            MissionStep::Contradiction => "contradiction",
        }
    }
}

impl fmt::Display for MissionStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl MissionEvent {
    pub const fn mission(&self) -> MissionId {
        match self {
            MissionEvent::Validated { mission }
            | MissionEvent::Started { mission }
            | MissionEvent::ReviewRequested { mission }
            | MissionEvent::ChangeOpened { mission, .. }
            | MissionEvent::ChecksRecorded { mission, .. }
            | MissionEvent::ChecksPassed { mission, .. }
            | MissionEvent::ChecksFailed { mission, .. }
            | MissionEvent::HumanRequested { mission }
            | MissionEvent::HumanApproved { mission }
            | MissionEvent::Merged { mission }
            | MissionEvent::Verdict { mission, .. }
            | MissionEvent::Resolved { mission, .. }
            | MissionEvent::Held { mission, .. }
            | MissionEvent::Released { mission }
            | MissionEvent::Abandoned { mission }
            | MissionEvent::Conflicted { mission, .. }
            | MissionEvent::Contradicted { mission, .. } => *mission,
        }
    }

    pub const fn step(&self) -> MissionStep {
        match self {
            MissionEvent::Validated { .. } => MissionStep::Validated,
            MissionEvent::Started { .. } => MissionStep::Started,
            MissionEvent::ReviewRequested { .. } => MissionStep::ReviewRequested,
            MissionEvent::ChangeOpened { .. } => MissionStep::ChangeOpened,
            MissionEvent::ChecksRecorded { .. } => MissionStep::ChecksRecorded,
            MissionEvent::ChecksPassed { .. } => MissionStep::ChecksPassed,
            MissionEvent::ChecksFailed { .. } => MissionStep::ChecksFailed,
            MissionEvent::HumanRequested { .. } => MissionStep::HumanRequested,
            MissionEvent::HumanApproved { .. } => MissionStep::HumanApproved,
            MissionEvent::Merged { .. } => MissionStep::Merged,
            MissionEvent::Verdict { .. } => MissionStep::Verdict,
            MissionEvent::Resolved { .. } => MissionStep::Resolved,
            MissionEvent::Held { .. } => MissionStep::Held,
            MissionEvent::Released { .. } => MissionStep::Released,
            MissionEvent::Abandoned { .. } => MissionStep::Abandoned,
            MissionEvent::Conflicted { .. } => MissionStep::Conflicted,
            MissionEvent::Contradicted { .. } => MissionStep::Contradiction,
        }
    }
}

/// What a hold records: where the mission goes back to on release, and what the human
/// reads in the inbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hold {
    /// The state the mission was held in.
    pub from: MissionState,
    /// Its fix round then.
    pub round: u8,
    pub reason: String,
    /// The command the human runs next.
    pub next: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionSnapshot {
    pub mission: Mission,
    pub state: MissionState,
    /// The number of fix rounds opened so far; 0 while milestones run.
    pub round: u8,
    /// Set exactly while the mission is held. A snapshot written before holds existed
    /// does not write the field, so it reads back with none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Hold>,
    /// The fix items the verdict that opened the current round listed (DEC-0031). Empty
    /// for a mission with no round, and for a round opened before verdicts listed them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub round_fixes: Vec<FixId>,
    /// The number of merge rounds opened so far (DEC-0042), apart from `round`. A
    /// snapshot stored before merge rounds reads back with 0.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub merge_rounds: u8,
    /// The item of the merge round that is open, until its review is requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merge_fix: Option<FixId>,
    /// Whether a change was opened for the mission. Past it, finishing a round puts the new
    /// head back to the checks rather than to the reviewer (DEC-0064). A snapshot stored
    /// before changes reads back with false.
    #[serde(default, skip_serializing_if = "is_false")]
    pub change_open: bool,
    /// Where a valid review sends the mission, as the last passing checks settled it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<ReviewRoute>,
}

const fn is_false(value: &bool) -> bool {
    !*value
}

const fn is_zero(value: &u8) -> bool {
    *value == 0
}

impl MissionSnapshot {
    pub const fn new(mission: Mission) -> Self {
        Self {
            mission,
            state: MissionState::Draft,
            round: 0,
            held: None,
            round_fixes: Vec::new(),
            merge_rounds: 0,
            merge_fix: None,
            change_open: false,
            route: None,
        }
    }
}

impl Snapshot for MissionSnapshot {
    type Event = MissionEvent;

    fn apply(&self, event: &MissionEvent) -> Result<Self, Refusal> {
        if event.mission() != self.mission.id {
            return Err(Refusal::OtherMission {
                expected: self.mission.id,
                got: event.mission(),
            });
        }
        let refused = || Refusal::MissionOutOfOrder {
            mission: self.mission.id,
            got: event.step(),
            state: self.state,
        };
        let mut round_fixes = self.round_fixes.clone();
        let mut merge_rounds = self.merge_rounds;
        let mut merge_fix = self.merge_fix;
        let mut change_open = self.change_open;
        let mut route = self.route;
        let (state, round, held) = match (self.state, event) {
            (MissionState::Draft, MissionEvent::Validated { .. }) => {
                (MissionState::Ready, self.round, None)
            }
            (MissionState::Ready, MissionEvent::Started { .. }) => {
                (MissionState::Running, self.round, None)
            }
            (MissionState::Running, MissionEvent::ReviewRequested { .. }) => {
                merge_fix = None;
                // A route settled by an earlier round's checks says nothing of this one.
                route = None;
                // A round's new head is checked before anyone reviews it.
                let next = if self.change_open {
                    MissionState::Checks
                } else {
                    MissionState::Review
                };
                (next, self.round, None)
            }
            (MissionState::Review, MissionEvent::ChangeOpened { .. }) => {
                change_open = true;
                (MissionState::Checks, self.round, None)
            }
            (MissionState::Checks, MissionEvent::ChecksFailed { fixes, .. }) => {
                if self.round < MAX_FIX_ROUNDS {
                    round_fixes.clone_from(fixes);
                    (MissionState::Running, self.round.saturating_add(1), None)
                } else {
                    (MissionState::Problem, self.round, None)
                }
            }
            (MissionState::Checks, MissionEvent::ChecksRecorded { .. }) => {
                (MissionState::Checks, self.round, None)
            }
            (MissionState::Checks, MissionEvent::ChecksPassed { route: settled, .. }) => {
                route = *settled;
                (MissionState::Review, self.round, None)
            }
            (MissionState::Review, MissionEvent::HumanRequested { .. }) => {
                (MissionState::Human, self.round, None)
            }
            (MissionState::Human, MissionEvent::HumanApproved { .. }) => {
                (MissionState::Done, self.round, None)
            }
            (MissionState::Done, MissionEvent::Merged { .. }) => {
                (MissionState::Done, self.round, None)
            }
            // The only way back from done: a merge that conflicted. The verdict that
            // follows the round is the reviewer's, so no path leads from here to done
            // without one.
            (MissionState::Done, MissionEvent::Conflicted { fix, .. })
                if self.merge_rounds < MAX_MERGE_ROUNDS =>
            {
                merge_rounds = merge_rounds.saturating_add(1);
                merge_fix = Some(*fix);
                (MissionState::Running, self.round, None)
            }
            (MissionState::Done, MissionEvent::Conflicted { .. }) => {
                return Err(Refusal::MergeRoundsExhausted {
                    mission: self.mission.id,
                    max: MAX_MERGE_ROUNDS,
                });
            }
            // A contradicted assumption is a finding the reviewer could not have made: a
            // round of fix, counted with the others.
            (
                MissionState::Checks
                | MissionState::Review
                | MissionState::Human
                | MissionState::Done,
                MissionEvent::Contradicted { fix, .. },
            ) if self.round < MAX_FIX_ROUNDS => {
                round_fixes = vec![*fix];
                (MissionState::Running, self.round.saturating_add(1), None)
            }
            (
                MissionState::Checks
                | MissionState::Review
                | MissionState::Human
                | MissionState::Done,
                MissionEvent::Contradicted { .. },
            ) => {
                return Err(Refusal::FixRoundsExhausted {
                    max: MAX_FIX_ROUNDS,
                });
            }
            // A mission that asks for a human waits for one after a valid review (DEC-0064).
            (MissionState::Review, MissionEvent::Verdict { verdict, fixes, .. }) => match verdict {
                Verdict::Valid
                    if self
                        .route
                        .map_or(self.mission.human_gate, |route| route != ReviewRoute::Merge) =>
                {
                    (MissionState::Human, self.round, None)
                }
                Verdict::Valid => (MissionState::Done, self.round, None),
                Verdict::NotValid if self.round < MAX_FIX_ROUNDS => {
                    round_fixes.clone_from(fixes);
                    (MissionState::Running, self.round.saturating_add(1), None)
                }
                Verdict::NotValid => (MissionState::Problem, self.round, None),
            },
            // The human's request for changes is a verdict that is not valid: it sends the
            // mission back to the coder like the reviewer's does (DEC-0064). Approval is
            // `HumanApproved`, so a valid verdict at this gate says nothing new.
            (
                MissionState::Human,
                MissionEvent::Verdict {
                    verdict: Verdict::NotValid,
                    fixes,
                    ..
                },
            ) => {
                if self.round < MAX_FIX_ROUNDS {
                    round_fixes.clone_from(fixes);
                    (MissionState::Running, self.round.saturating_add(1), None)
                } else {
                    (MissionState::Problem, self.round, None)
                }
            }
            (MissionState::Problem, MissionEvent::Resolved { resolution, .. }) => {
                match resolution {
                    Resolution::Done => (MissionState::Done, self.round, None),
                    Resolution::Abandoned => (MissionState::Abandoned, self.round, None),
                }
            }
            (
                MissionState::Ready
                | MissionState::Running
                | MissionState::Checks
                | MissionState::Review
                | MissionState::Human
                | MissionState::Done,
                MissionEvent::Held { reason, next, .. },
            ) => {
                let hold = Hold {
                    from: self.state,
                    round: self.round,
                    reason: reason.clone(),
                    next: next.clone(),
                };
                (MissionState::Held, self.round, Some(hold))
            }
            // A human gives up any mission that is not closed; what it had reached stays.
            (
                MissionState::Draft
                | MissionState::Ready
                | MissionState::Running
                | MissionState::Checks
                | MissionState::Review
                | MissionState::Human
                | MissionState::Held
                | MissionState::Problem,
                MissionEvent::Abandoned { .. },
            ) => (MissionState::Abandoned, self.round, None),
            // A hold always records where it came from; a snapshot without one cannot be
            // released, since nothing says where to.
            (MissionState::Held, MissionEvent::Released { .. }) => match &self.held {
                Some(hold) => (hold.from, hold.round, None),
                None => return Err(refused()),
            },
            (
                MissionState::Draft
                | MissionState::Ready
                | MissionState::Running
                | MissionState::Review
                | MissionState::Done
                | MissionState::Abandoned,
                MissionEvent::Resolved { .. },
            )
            | (
                MissionState::Abandoned,
                MissionEvent::Validated { .. }
                | MissionEvent::Started { .. }
                | MissionEvent::ReviewRequested { .. }
                | MissionEvent::Verdict { .. },
            )
            | (
                MissionState::Draft,
                MissionEvent::Started { .. }
                | MissionEvent::ReviewRequested { .. }
                | MissionEvent::Verdict { .. },
            )
            | (
                MissionState::Ready,
                MissionEvent::Validated { .. }
                | MissionEvent::ReviewRequested { .. }
                | MissionEvent::Verdict { .. },
            )
            | (
                MissionState::Running,
                MissionEvent::Validated { .. }
                | MissionEvent::Started { .. }
                | MissionEvent::Verdict { .. },
            )
            | (
                MissionState::Review,
                MissionEvent::Validated { .. }
                | MissionEvent::Started { .. }
                | MissionEvent::ReviewRequested { .. },
            )
            | (
                MissionState::Done | MissionState::Problem,
                MissionEvent::Validated { .. }
                | MissionEvent::Started { .. }
                | MissionEvent::ReviewRequested { .. }
                | MissionEvent::Verdict { .. },
            )
            | (
                MissionState::Held,
                MissionEvent::Validated { .. }
                | MissionEvent::Started { .. }
                | MissionEvent::ReviewRequested { .. }
                | MissionEvent::Verdict { .. }
                | MissionEvent::Resolved { .. }
                | MissionEvent::Held { .. },
            )
            | (
                MissionState::Draft
                | MissionState::Ready
                | MissionState::Running
                | MissionState::Review
                | MissionState::Done
                | MissionState::Problem
                | MissionState::Abandoned,
                MissionEvent::Released { .. },
            )
            | (
                MissionState::Draft | MissionState::Problem | MissionState::Abandoned,
                MissionEvent::Held { .. },
            )
            | (MissionState::Done | MissionState::Abandoned, MissionEvent::Abandoned { .. })
            | (
                MissionState::Draft
                | MissionState::Ready
                | MissionState::Running
                | MissionState::Checks
                | MissionState::Review
                | MissionState::Human
                | MissionState::Problem
                | MissionState::Abandoned
                | MissionState::Held,
                MissionEvent::Merged { .. },
            )
            | (
                MissionState::Draft
                | MissionState::Ready
                | MissionState::Running
                | MissionState::Review
                | MissionState::Problem
                | MissionState::Abandoned
                | MissionState::Held,
                MissionEvent::Conflicted { .. },
            )
            | (
                MissionState::Draft
                | MissionState::Ready
                | MissionState::Running
                | MissionState::Problem
                | MissionState::Abandoned
                | MissionState::Held,
                MissionEvent::Contradicted { .. },
            )
            | (
                MissionState::Checks,
                MissionEvent::Validated { .. }
                | MissionEvent::Started { .. }
                | MissionEvent::ReviewRequested { .. }
                | MissionEvent::ChangeOpened { .. }
                | MissionEvent::HumanRequested { .. }
                | MissionEvent::HumanApproved { .. }
                | MissionEvent::Verdict { .. }
                | MissionEvent::Resolved { .. }
                | MissionEvent::Released { .. }
                | MissionEvent::Conflicted { .. },
            )
            | (
                MissionState::Human,
                MissionEvent::Validated { .. }
                | MissionEvent::Started { .. }
                | MissionEvent::ReviewRequested { .. }
                | MissionEvent::ChangeOpened { .. }
                | MissionEvent::ChecksPassed { .. }
                | MissionEvent::HumanRequested { .. }
                | MissionEvent::Verdict { .. }
                | MissionEvent::Resolved { .. }
                | MissionEvent::Released { .. }
                | MissionEvent::Conflicted { .. },
            )
            | (
                MissionState::Draft
                | MissionState::Ready
                | MissionState::Running
                | MissionState::Done
                | MissionState::Problem
                | MissionState::Abandoned
                | MissionState::Held,
                MissionEvent::ChangeOpened { .. } | MissionEvent::HumanRequested { .. },
            )
            | (
                MissionState::Draft
                | MissionState::Ready
                | MissionState::Running
                | MissionState::Review
                | MissionState::Done
                | MissionState::Problem
                | MissionState::Abandoned
                | MissionState::Held,
                MissionEvent::ChecksPassed { .. } | MissionEvent::HumanApproved { .. },
            )
            | (
                MissionState::Draft
                | MissionState::Ready
                | MissionState::Running
                | MissionState::Review
                | MissionState::Human
                | MissionState::Done
                | MissionState::Problem
                | MissionState::Abandoned
                | MissionState::Held,
                MissionEvent::ChecksRecorded { .. },
            )
            | (
                MissionState::Draft
                | MissionState::Ready
                | MissionState::Running
                | MissionState::Review
                | MissionState::Human
                | MissionState::Done
                | MissionState::Problem
                | MissionState::Abandoned
                | MissionState::Held,
                MissionEvent::ChecksFailed { .. },
            ) => {
                return Err(refused());
            }
        };
        Ok(Self {
            mission: self.mission.clone(),
            state,
            round,
            held,
            round_fixes,
            merge_rounds,
            merge_fix,
            change_open,
            route,
        })
    }

    fn validate(&self) -> Result<(), SnapshotIssue> {
        one_line(
            EntityId::Mission(self.mission.id),
            "title",
            &self.mission.title,
        )?;
        // A hold goes with the held state, and a hold made while held records nothing to
        // return to.
        let mismatch = match (&self.state, &self.held) {
            (MissionState::Held, Some(hold)) => hold.from == MissionState::Held,
            (MissionState::Held, None) => true,
            (
                MissionState::Draft
                | MissionState::Ready
                | MissionState::Running
                | MissionState::Checks
                | MissionState::Review
                | MissionState::Human
                | MissionState::Done
                | MissionState::Problem
                | MissionState::Abandoned,
                held,
            ) => held.is_some(),
        };
        if mismatch {
            return Err(SnapshotIssue::HoldMismatch {
                mission: self.mission.id,
            });
        }
        if self.round > MAX_FIX_ROUNDS {
            return Err(SnapshotIssue::RoundOutOfRange {
                mission: self.mission.id,
                round: self.round,
            });
        }
        if self.merge_rounds > MAX_MERGE_ROUNDS {
            return Err(SnapshotIssue::MergeRoundsOutOfRange {
                mission: self.mission.id,
                merge_rounds: self.merge_rounds,
            });
        }
        // A merge round is open only on a running mission, or on one held while running.
        let running = match (&self.state, &self.held) {
            (MissionState::Held, Some(hold)) => hold.from == MissionState::Running,
            (state, _) => *state == MissionState::Running,
        };
        if self.merge_fix.is_some() && (!running || self.merge_rounds == 0) {
            return Err(SnapshotIssue::MergeMismatch {
                mission: self.mission.id,
            });
        }
        Ok(())
    }
}

/// One change to one entity: an event on its ref, or the creation of a fix item.
/// Serialized so a group travels to the server as the model's own type (DEC-0105).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    Mission(MissionEvent),
    Milestone(MilestoneEvent),
    Fix(FixEvent),
    /// A fix item of the round a `not valid` verdict opens.
    NewFix(FixItem),
}

impl Change {
    /// The entity whose ref this change is written to.
    pub const fn entity(&self) -> EntityId {
        match self {
            Change::Mission(event) => EntityId::Mission(event.mission()),
            Change::Milestone(event) => EntityId::Milestone(event.milestone()),
            Change::Fix(event) => EntityId::Fix(event.item()),
            Change::NewFix(item) => EntityId::Fix(item.id),
        }
    }
}

/// Changes to several entities that stand or fall together: the store pushes them in
/// one atomic push of several refs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Group(Vec<Change>);

impl Group {
    pub const fn new(changes: Vec<Change>) -> Self {
        Self(changes)
    }

    pub fn changes(&self) -> &[Change] {
        &self.0
    }

    /// The entities touched, each once, in the order of the changes.
    pub fn entities(&self) -> Vec<EntityId> {
        let mut entities: Vec<EntityId> = Vec::new();
        for entity in self.0.iter().map(Change::entity) {
            if !entities.contains(&entity) {
                entities.push(entity);
            }
        }
        entities
    }
}

/// What an agent or a human declares. [`Board::decide`] turns it into a [`Group`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declaration {
    /// A human validates the mission.
    Validate,
    /// The coder declares a step of a milestone.
    Milestone(MilestoneEvent),
    /// The fixer declares a step of a fix item.
    Fix(FixEvent),
    /// The reviewer finds the mission valid.
    Valid,
    /// The reviewer refuses, with findings that become the fix items of the next round.
    /// After the last round they open no round: the mission goes to problem.
    /// `fixes` gives the identifier of each finding's item, in order, when a round opens
    /// and is empty otherwise.
    NotValid {
        findings: Vec<Finding>,
        fixes: Vec<FixId>,
    },
    /// A run of the host's checks failed at the change's head: each failure becomes a fix
    /// item of the next round, like a finding, and after the last round they open none
    /// and the mission goes to problem. `fixes` is empty then.
    ChecksFailed {
        failures: Vec<Finding>,
        fixes: Vec<FixId>,
    },
    /// A human decides what becomes of a mission in problem.
    Resolve { resolution: Resolution },
    /// A human stops the mission for a reason only a human can clear.
    Hold { reason: String, next: String },
    /// A human returns a held mission to the state it was held in.
    Release,
    /// A human gives up a mission that is not closed.
    Abandon,
    /// The merge of a done mission conflicted (DEC-0042): `fix` is the item of the merge
    /// round, with its title and body.
    Conflict {
        base: String,
        paths: Vec<String>,
        fix: FixId,
        title: String,
        body: String,
    },
    /// The human contradicted an assumption this mission relied on: `fix` is the only item
    /// of the new round of fix, with its title and body.
    Contradict {
        question: QuestionId,
        fix: FixId,
        title: String,
        body: String,
    },
}

/// Why snapshots read from storage do not make a board.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BoardError {
    #[error("the plan has {} issues, the first: {}", .0.len(), .0.first().map(ToString::to_string).unwrap_or_default())]
    Plan(Vec<PlanIssue>),
    #[error(transparent)]
    Snapshot(SnapshotIssue),
    #[error(transparent)]
    Flow(FlowIssue),
}

/// A board that no sequence of whole groups produces: one change of a transition was
/// written without the others, so the flow cannot go on from it.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FlowIssue {
    #[error("{mission} is {state} but {milestone} has moved")]
    MovedBeforeStart {
        mission: MissionId,
        state: MissionState,
        milestone: MilestoneId,
    },
    #[error("{mission} is running with every item done and no review requested")]
    ReviewNotRequested { mission: MissionId },
    #[error("{mission} is running round {round} without any item of it")]
    EmptyRound { mission: MissionId, round: u8 },
    #[error("{mission} is at round {round} but {item} of that round is missing")]
    MissingFix {
        mission: MissionId,
        round: u8,
        item: FixId,
    },
    #[error("{mission} is {state} at round {round} while {item} is not done")]
    Unfinished {
        mission: MissionId,
        state: MissionState,
        round: u8,
        item: WorkItemId,
    },
}

/// The snapshots of one mission, its milestones and its fix items: everything a
/// decision about the mission's flow needs, and nothing read from elsewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    mission: MissionSnapshot,
    /// In the order of the plan.
    milestones: Vec<MilestoneSnapshot>,
    fixes: Vec<FixSnapshot>,
}

impl Board {
    /// A new mission, in draft, with its planned milestones.
    pub fn new(mission: Mission, milestones: Vec<Milestone>) -> Result<Self, Vec<PlanIssue>> {
        Self::planned(
            MissionSnapshot::new(mission),
            milestones.into_iter().map(MilestoneSnapshot::new).collect(),
            Vec::new(),
        )
    }

    /// A board rebuilt from the latest snapshot of each entity, as read from its ref.
    /// Deserialization does not check the rules between fields that the fold of events
    /// guarantees, so each snapshot is validated, then every fix item against the
    /// mission, then the plan, since every rule of order depends on it. Last, the board
    /// must be one that whole groups make: each entity can be valid on its own while
    /// one change of a transition is missing from another.
    pub fn from_snapshots(
        mission: MissionSnapshot,
        milestones: Vec<MilestoneSnapshot>,
        fixes: Vec<FixSnapshot>,
    ) -> Result<Self, BoardError> {
        Self::from_read(mission, milestones, fixes, &[])
    }

    /// [`Board::from_snapshots`] for a reader that also knows which fix items it could
    /// not read: a listed item of the open round that is in `unreadable` is not missing,
    /// it is left to the store's own refusal (NB-0023).
    pub fn from_read(
        mission: MissionSnapshot,
        milestones: Vec<MilestoneSnapshot>,
        fixes: Vec<FixSnapshot>,
        unreadable: &[FixId],
    ) -> Result<Self, BoardError> {
        mission.validate().map_err(BoardError::Snapshot)?;
        for milestone in &milestones {
            milestone.validate().map_err(BoardError::Snapshot)?;
        }
        let expected = mission.mission.id;
        for (index, fix) in fixes.iter().enumerate() {
            fix.validate().map_err(BoardError::Snapshot)?;
            let item = fix.item.id;
            if fix.item.mission != expected {
                return Err(BoardError::Snapshot(SnapshotIssue::FixOfOtherMission {
                    item,
                    mission: fix.item.mission,
                    expected,
                }));
            }
            if fix.item.merge_round > mission.merge_rounds {
                return Err(BoardError::Snapshot(SnapshotIssue::MergeRoundNotOpened {
                    item,
                    merge_round: fix.item.merge_round,
                    opened: mission.merge_rounds,
                }));
            }
            if fix.item.round > mission.round {
                return Err(BoardError::Snapshot(SnapshotIssue::FixRoundNotOpened {
                    item,
                    round: fix.item.round,
                    opened: mission.round,
                }));
            }
            if fixes
                .iter()
                .take(index)
                .any(|earlier| earlier.item.id == item)
            {
                return Err(BoardError::Snapshot(SnapshotIssue::DuplicateFix { item }));
            }
        }
        let board = Self::planned(mission, milestones, fixes).map_err(BoardError::Plan)?;
        match board.flow_issue(unreadable) {
            Some(issue) => Err(BoardError::Flow(issue)),
            None => Ok(board),
        }
    }

    /// What makes this board one no sequence of whole groups produces, if anything. Each
    /// case is a rule [`Board::apply`] enforces on a group, seen from its result.
    fn flow_issue(&self, unreadable: &[FixId]) -> Option<FlowIssue> {
        let mission = self.mission.mission.id;
        // A held board is read as it was when held: a hold changes none of its items.
        let state = match (&self.mission.state, &self.mission.held) {
            (MissionState::Held, Some(hold)) => hold.from,
            (state, _) => *state,
        };
        let round = self.mission.round;
        let unfinished_milestone = || {
            self.milestones
                .iter()
                .find(|m| !m.state.is_done())
                .map(|m| WorkItemId::from(m.milestone.id))
        };
        // Past the work, every item of a merge round and of the last fix round is done.
        let unfinished_item = || {
            self.fixes
                .iter()
                .find(|f| {
                    (f.item.merge_round > 0 || (round > 0 && f.item.round == round))
                        && !f.state.is_done()
                })
                .map(|f| WorkItemId::from(f.item.id))
        };
        let unfinished = |item| FlowIssue::Unfinished {
            mission,
            state,
            round,
            item,
        };
        // Checked first, so a deleted item is named rather than read as a round that is
        // complete or empty.
        let missing = match state {
            MissionState::Running if round == 0 => None,
            MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Done
            | MissionState::Problem
            | MissionState::Abandoned => self.mission.round_fixes.iter().find(|id| {
                !unreadable.contains(id)
                    && !self
                        .fixes
                        .iter()
                        .any(|f| f.item.id == **id && f.item.round == round)
            }),
            MissionState::Draft | MissionState::Ready | MissionState::Held => None,
        };
        if let Some(item) = missing {
            return Some(FlowIssue::MissingFix {
                mission,
                round,
                item: *item,
            });
        }
        if let Some(item) = self.mission.merge_fix
            && !unreadable.contains(&item)
            && !self.fixes.iter().any(|f| f.item.id == item)
        {
            return Some(FlowIssue::MissingFix {
                mission,
                round: 0,
                item,
            });
        }
        match state {
            // Held without a hold: nothing says what to check.
            MissionState::Held => None,
            // The first milestone starts in the group that starts the mission.
            MissionState::Draft | MissionState::Ready => self
                .milestones
                .iter()
                .find(|m| m.state != MilestoneState::Planned)
                .map(|m| FlowIssue::MovedBeforeStart {
                    mission,
                    state,
                    milestone: m.milestone.id,
                }),
            MissionState::Running => {
                if self.awaits_review() {
                    Some(FlowIssue::ReviewNotRequested { mission })
                } else if self.round_open() && self.open_items().next().is_none() {
                    Some(FlowIssue::EmptyRound { mission, round })
                } else if self.round_open() {
                    // A round opens only after a review, which needs every milestone.
                    unfinished_milestone().map(unfinished)
                } else {
                    None
                }
            }
            // An abandoned mission stopped wherever it was: nothing says what is done.
            MissionState::Abandoned => None,
            // The review is requested once every milestone, and every item of the round,
            // is done; a verdict changes neither.
            MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Done
            | MissionState::Problem => unfinished_milestone()
                .or_else(unfinished_item)
                .map(unfinished),
        }
    }

    fn planned(
        mission: MissionSnapshot,
        mut milestones: Vec<MilestoneSnapshot>,
        fixes: Vec<FixSnapshot>,
    ) -> Result<Self, Vec<PlanIssue>> {
        let definitions: Vec<Milestone> = milestones.iter().map(|m| m.milestone.clone()).collect();
        let issues = mission.mission.plan_issues(&definitions);
        if !issues.is_empty() {
            return Err(issues);
        }
        milestones.sort_by_key(|m| m.milestone.position);
        Ok(Self {
            mission,
            milestones,
            fixes,
        })
    }

    pub const fn mission(&self) -> &MissionSnapshot {
        &self.mission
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

    /// The round a `not valid` verdict would open; `None` after the last round, when it
    /// sends the mission to problem instead. A caller knows from it whether findings
    /// need identifiers before it allocates any.
    pub fn next_round(&self) -> Option<u8> {
        (self.mission.round < MAX_FIX_ROUNDS).then(|| self.mission.round.saturating_add(1))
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

    /// The group of changes a declaration makes, or why it is refused.
    pub fn decide(&self, declaration: &Declaration) -> Result<Group, Refusal> {
        self.declare(declaration).map(|(group, _)| group)
    }

    /// The group of changes a declaration makes, with the board after them. A start on
    /// a ready mission also starts the mission; the last milestone or fix item done also
    /// requests the review.
    pub fn declare(&self, declaration: &Declaration) -> Result<(Group, Board), Refusal> {
        let mission = self.mission.mission.id;
        let mut changes = match declaration {
            Declaration::Validate => vec![Change::Mission(MissionEvent::Validated { mission })],
            Declaration::Milestone(event) => {
                let mut changes = Vec::new();
                if let MilestoneEvent::Started { .. } = event
                    && self.mission.state == MissionState::Ready
                {
                    changes.push(Change::Mission(MissionEvent::Started { mission }));
                }
                changes.push(Change::Milestone(event.clone()));
                changes
            }
            Declaration::Fix(event) => vec![Change::Fix(event.clone())],
            Declaration::Valid => vec![Change::Mission(MissionEvent::Verdict {
                mission,
                verdict: Verdict::Valid,
                fixes: Vec::new(),
                findings: Vec::new(),
            })],
            Declaration::NotValid { findings, fixes } => {
                if self.mission.round < MAX_FIX_ROUNDS {
                    if fixes.len() != findings.len() {
                        return Err(Refusal::FixesForFindings {
                            findings: findings.len(),
                            fixes: fixes.len(),
                        });
                    }
                    let round = self.mission.round.saturating_add(1);
                    let mut changes = vec![Change::Mission(MissionEvent::Verdict {
                        mission,
                        verdict: Verdict::NotValid,
                        fixes: fixes.clone(),
                        findings: Vec::new(),
                    })];
                    changes.extend(fixes.iter().zip(findings).map(|(id, finding)| {
                        Change::NewFix(
                            FixItem::new(*id, mission, round, &finding.title)
                                .with_body(&finding.body),
                        )
                    }));
                    changes
                } else {
                    if !fixes.is_empty() {
                        return Err(Refusal::FixesForFindings {
                            findings: findings.len(),
                            fixes: fixes.len(),
                        });
                    }
                    vec![Change::Mission(MissionEvent::Verdict {
                        mission,
                        verdict: Verdict::NotValid,
                        fixes: Vec::new(),
                        findings: findings.clone(),
                    })]
                }
            }
            Declaration::ChecksFailed { failures, fixes } => {
                if self.mission.state != MissionState::Checks {
                    return Err(Refusal::MissionOutOfOrder {
                        mission,
                        got: MissionStep::ChecksFailed,
                        state: self.mission.state,
                    });
                }
                if self.mission.round < MAX_FIX_ROUNDS {
                    if fixes.len() != failures.len() {
                        return Err(Refusal::FixesForFindings {
                            findings: failures.len(),
                            fixes: fixes.len(),
                        });
                    }
                    let round = self.mission.round.saturating_add(1);
                    let mut changes = vec![Change::Mission(MissionEvent::ChecksFailed {
                        mission,
                        fixes: fixes.clone(),
                        findings: Vec::new(),
                    })];
                    changes.extend(fixes.iter().zip(failures).map(|(id, failure)| {
                        Change::NewFix(
                            FixItem::new(*id, mission, round, &failure.title)
                                .with_body(&failure.body),
                        )
                    }));
                    changes
                } else {
                    if !fixes.is_empty() {
                        return Err(Refusal::FixesForFindings {
                            findings: failures.len(),
                            fixes: fixes.len(),
                        });
                    }
                    vec![Change::Mission(MissionEvent::ChecksFailed {
                        mission,
                        fixes: Vec::new(),
                        findings: failures.clone(),
                    })]
                }
            }
            Declaration::Resolve { resolution } => {
                vec![Change::Mission(MissionEvent::Resolved {
                    mission,
                    resolution: *resolution,
                })]
            }
            Declaration::Hold { reason, next } => vec![Change::Mission(MissionEvent::Held {
                mission,
                reason: reason.clone(),
                next: next.clone(),
            })],
            Declaration::Release => vec![Change::Mission(MissionEvent::Released { mission })],
            Declaration::Abandon => vec![Change::Mission(MissionEvent::Abandoned { mission })],
            Declaration::Contradict {
                question,
                fix,
                title,
                body,
            } => {
                // The round the event opens: the item is created in it.
                let round = self.mission.round.saturating_add(1);
                vec![
                    Change::Mission(MissionEvent::Contradicted {
                        mission,
                        question: *question,
                        fix: *fix,
                    }),
                    Change::NewFix(FixItem::new(*fix, mission, round, title).with_body(body)),
                ]
            }
            Declaration::Conflict {
                base,
                paths,
                fix,
                title,
                body,
            } => {
                let merge_round = self.mission.merge_rounds.saturating_add(1);
                vec![
                    Change::Mission(MissionEvent::Conflicted {
                        mission,
                        base: base.clone(),
                        paths: paths.clone(),
                        fix: *fix,
                    }),
                    Change::NewFix(
                        FixItem::merge(*fix, mission, merge_round, title).with_body(body),
                    ),
                ]
            }
        };
        let mut after = self.apply_changes(&changes)?;
        if after.awaits_review() {
            let review = Change::Mission(MissionEvent::ReviewRequested { mission });
            after = after.apply_changes(slice::from_ref(&review))?;
            changes.push(review);
        }
        Ok((Group(changes), after))
    }

    /// Applies a group as a whole, as read back from the refs or built by
    /// [`Board::decide`]. Nothing is changed on refusal. A group that leaves every item
    /// done without requesting the review is refused: no later declaration could
    /// request it, so a store that wrote half of a transition would leave the flow stuck.
    pub fn apply(&self, group: &Group) -> Result<Board, Refusal> {
        let next = self.apply_changes(&group.0)?;
        if next.awaits_review() {
            return Err(Refusal::ReviewNotRequested {
                mission: next.mission.mission.id,
            });
        }
        Ok(next)
    }

    fn apply_changes(&self, changes: &[Change]) -> Result<Board, Refusal> {
        let mut next = self.clone();
        for change in changes {
            // A fix item comes with the verdict that opens its round, never later, so
            // the reviewer's findings are the whole round.
            let opened_here = next.mission.round > self.mission.round
                || next.mission.merge_rounds > self.mission.merge_rounds;
            next.apply_change(change, opened_here)?;
            if let Change::Mission(
                MissionEvent::Verdict { findings, .. }
                | MissionEvent::ChecksFailed { findings, .. },
            ) = change
                && !findings.is_empty()
                && next.mission.state != MissionState::Problem
            {
                return Err(Refusal::FindingsOutsideProblem);
            }
        }
        Self::check_verdict_lists(changes)?;
        // A verdict that opens a round must bring its items in the same group.
        if next.mission.state == MissionState::Running
            && next.round_open()
            && next.open_items().next().is_none()
        {
            return Err(Refusal::EmptyRound);
        }
        Ok(next)
    }

    /// The items a verdict lists, or a conflict opens a merge round with, are the items
    /// the group creates, each once (DEC-0031, DEC-0042). Checked here, not in `declare`,
    /// so a group built by hand or read back is held to it.
    fn check_verdict_lists(changes: &[Change]) -> Result<(), Refusal> {
        let created: Vec<FixId> = changes
            .iter()
            .filter_map(|change| match change {
                Change::NewFix(item) => Some(item.id),
                Change::Mission(_) | Change::Milestone(_) | Change::Fix(_) => None,
            })
            .collect();
        let mut listed: Vec<FixId> = Vec::new();
        for change in changes {
            if let Change::Mission(
                MissionEvent::Conflicted { fix, .. } | MissionEvent::Contradicted { fix, .. },
            ) = change
            {
                if listed.contains(fix) {
                    return Err(Refusal::FixListedTwice { item: *fix });
                }
                if !created.contains(fix) {
                    return Err(Refusal::FixNotCreated { item: *fix });
                }
                listed.push(*fix);
            }
            if let Change::Mission(
                MissionEvent::Verdict { fixes, .. } | MissionEvent::ChecksFailed { fixes, .. },
            ) = change
            {
                for id in fixes {
                    if listed.contains(id) {
                        return Err(Refusal::FixListedTwice { item: *id });
                    }
                    if !created.contains(id) {
                        return Err(Refusal::FixNotCreated { item: *id });
                    }
                    listed.push(*id);
                }
            }
        }
        match created.iter().find(|id| !listed.contains(id)) {
            Some(id) => Err(Refusal::FixNotListed { item: *id }),
            None => Ok(()),
        }
    }

    /// Running, with nothing left to do before the reviewer looks.
    fn awaits_review(&self) -> bool {
        if self.mission.state != MissionState::Running {
            return false;
        }
        if self.round_open() {
            let mut round = self.open_items().peekable();
            round.peek().is_some() && round.all(|f| f.state.is_done())
        } else {
            !self.milestones.is_empty() && self.milestones.iter().all(|m| m.state.is_done())
        }
    }

    /// Whether a round of fix or a merge round is open, as opposed to the milestones.
    fn round_open(&self) -> bool {
        self.mission.round > 0 || self.mission.merge_fix.is_some()
    }

    /// The items of the open round: the item of the open merge round, else those of the
    /// current round of fix. None while the milestones run.
    fn open_items(&self) -> impl Iterator<Item = &FixSnapshot> {
        let merge_fix = self.mission.merge_fix;
        let round = self.mission.round;
        self.fixes.iter().filter(move |f| match merge_fix {
            Some(id) => f.item.id == id,
            None => f.item.merge_round == 0 && f.item.round == round,
        })
    }

    fn apply_change(&mut self, change: &Change, round_opened_here: bool) -> Result<(), Refusal> {
        match change {
            Change::Mission(event) => self.apply_mission(event),
            Change::Milestone(event) => self.apply_milestone(event),
            Change::Fix(event) => self.apply_fix(event),
            Change::NewFix(item) => self.add_fix(item, round_opened_here),
        }
    }

    fn apply_mission(&mut self, event: &MissionEvent) -> Result<(), Refusal> {
        let next = self.mission.apply(event)?;
        match event {
            MissionEvent::ReviewRequested { .. } => self.check_ready_for_review()?,
            MissionEvent::Validated { .. }
            | MissionEvent::Started { .. }
            | MissionEvent::ChangeOpened { .. }
            | MissionEvent::ChecksRecorded { .. }
            | MissionEvent::ChecksPassed { .. }
            | MissionEvent::ChecksFailed { .. }
            | MissionEvent::HumanRequested { .. }
            | MissionEvent::HumanApproved { .. }
            | MissionEvent::Merged { .. }
            | MissionEvent::Verdict { .. }
            | MissionEvent::Resolved { .. }
            | MissionEvent::Held { .. }
            | MissionEvent::Released { .. }
            | MissionEvent::Abandoned { .. }
            | MissionEvent::Conflicted { .. }
            | MissionEvent::Contradicted { .. } => {}
        }
        self.mission = next;
        Ok(())
    }

    fn check_ready_for_review(&self) -> Result<(), Refusal> {
        if !self.round_open() {
            if self.milestones.is_empty() {
                return Err(Refusal::NothingToReview);
            }
            if let Some(unfinished) = self.milestones.iter().find(|m| !m.state.is_done()) {
                return Err(Refusal::UnfinishedMilestone {
                    milestone: unfinished.milestone.id,
                });
            }
        } else if let Some(untreated) = self.open_items().find(|f| !f.state.is_done()) {
            return Err(Refusal::UntreatedItem {
                item: untreated.item.id.into(),
            });
        }
        Ok(())
    }

    fn check_running(&self) -> Result<(), Refusal> {
        match self.mission.state {
            MissionState::Running => Ok(()),
            state @ (MissionState::Draft
            | MissionState::Ready
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Done
            | MissionState::Problem
            | MissionState::Abandoned
            | MissionState::Held) => Err(Refusal::MissionNotRunning {
                mission: self.mission.mission.id,
                state,
            }),
        }
    }

    fn apply_milestone(&mut self, event: &MilestoneEvent) -> Result<(), Refusal> {
        if self.round_open() {
            return Err(Refusal::MilestonePhaseOver);
        }
        // Checked last, so a step out of order on the milestone itself is named first:
        // on a ready mission, "tests written" expects "milestone started".
        let running = self.check_running();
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
        let next = snapshot.apply(event)?;
        running?;
        *snapshot = next;
        Ok(())
    }

    fn check_round_open(&self) -> Result<(), Refusal> {
        if self.mission.state == MissionState::Running && self.round_open() {
            Ok(())
        } else {
            Err(Refusal::NoRoundOpen)
        }
    }

    fn apply_fix(&mut self, event: &FixEvent) -> Result<(), Refusal> {
        self.check_round_open()?;
        let id = event.item();
        let item = WorkItemId::from(id);
        let in_progress = self
            .open_items()
            .find(|f| f.state.is_started())
            .map(|f| f.item.id);
        let merge_fix = self.mission.merge_fix;
        let round = self.mission.round;
        let snapshot = self
            .fixes
            .iter_mut()
            .find(|f| {
                f.item.id == id
                    && match merge_fix {
                        Some(open) => f.item.id == open,
                        None => f.item.merge_round == 0 && f.item.round == round,
                    }
            })
            .ok_or(Refusal::UnknownItem { item })?;
        if snapshot.state.is_done() {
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
                FixEvent::Done { .. } => Refusal::WrongItem {
                    open: open.into(),
                    got: item,
                    expected: Step::ItemDone,
                },
            });
        }
        *snapshot = snapshot.apply(event)?;
        Ok(())
    }

    fn add_fix(&mut self, item: &FixItem, round_opened_here: bool) -> Result<(), Refusal> {
        let mission = self.mission.mission.id;
        if item.mission != mission {
            return Err(Refusal::OtherMission {
                expected: mission,
                got: item.mission,
            });
        }
        if item.merge_round > 0 {
            return self.add_merge_fix(item, round_opened_here);
        }
        if item.round > MAX_FIX_ROUNDS {
            return Err(Refusal::FixRoundsExhausted {
                max: MAX_FIX_ROUNDS,
            });
        }
        // A finding joins a round of fix, never a merge round.
        let round = match self.mission.merge_fix {
            None if self.mission.state == MissionState::Running && self.mission.round > 0 => {
                self.mission.round
            }
            _ => return Err(Refusal::NoRoundOpen),
        };
        if item.round != round {
            return Err(Refusal::RoundOutOfSequence {
                expected: round,
                got: item.round,
            });
        }
        if self.fix(item.id).is_some() {
            return Err(Refusal::AlreadyRecorded {
                item: item.id.into(),
            });
        }
        if !round_opened_here {
            return Err(Refusal::FixOutsideVerdict { item: item.id });
        }
        self.fixes.push(FixSnapshot::new(item.clone()));
        Ok(())
    }

    /// The item of a merge round comes with the conflict that opens the round (DEC-0042),
    /// and is the round's only item.
    fn add_merge_fix(&mut self, item: &FixItem, round_opened_here: bool) -> Result<(), Refusal> {
        if self.mission.state != MissionState::Running || item.round != 0 {
            return Err(Refusal::NoRoundOpen);
        }
        if self.mission.merge_fix != Some(item.id) || item.merge_round != self.mission.merge_rounds
        {
            return Err(Refusal::NotMergeItem { item: item.id });
        }
        if self.fix(item.id).is_some() {
            return Err(Refusal::AlreadyRecorded {
                item: item.id.into(),
            });
        }
        if !round_opened_here {
            return Err(Refusal::FixOutsideVerdict { item: item.id });
        }
        self.fixes.push(FixSnapshot::new(item.clone()));
        Ok(())
    }
}

#[cfg(test)]
mod tests;
