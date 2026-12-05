//! A mission's change (DEC-0064, DEC-0107): the thing a code host reviews and merges for
//! one mission, named without the host's own words, so the model, the protocol and the
//! server's flow never learn what a pull request is.
//!
//! Everything here is pure: the text of a change is a function of the mission, its
//! milestones, the coder's report and the rounds so far.

use std::fmt;
use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::entity::{FixItem, Milestone, Mission};
use crate::flow::{Finding, MissionEvent};
use crate::id::{FixId, MissionId};

/// The label the factory puts on every change it opens.
pub const CHANGE_LABEL: &str = "minifactory";

/// The longest title a change gets: hosts cut longer ones, and one line must stay one.
const TITLE_LIMIT: usize = 120;

/// The name the code host gave a change, kept as written and compared as text.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ChangeId(String);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid change identifier {input:?}: expected 1 to 64 characters without spaces")]
pub struct ChangeIdError {
    input: String,
}

impl ChangeId {
    pub fn new(text: impl Into<String>) -> Result<Self, ChangeIdError> {
        let input = text.into();
        let valid = !input.is_empty()
            && input.len() <= 64
            && input.chars().all(|c| !c.is_whitespace() && !c.is_control());
        if valid {
            Ok(Self(input))
        } else {
            Err(ChangeIdError { input })
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ChangeId {
    type Error = ChangeIdError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::new(text)
    }
}

impl From<ChangeId> for String {
    fn from(id: ChangeId) -> Self {
        id.0
    }
}

impl fmt::Display for ChangeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The branch a mission's work is on (DEC-0022).
pub fn mission_branch(mission: MissionId) -> String {
    format!("minifactory/{mission}")
}

/// A commit of the change's branch, as the host names it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Head(pub String);

/// What the host's checks say at one head. A run for another head says nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChecksOutcome {
    /// No run finished at this head yet.
    Pending,
    Passed,
    /// Every failed job, with the end of its log.
    Failed(Vec<FailedJob>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailedJob {
    pub name: String,
    pub log_tail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checks {
    pub head: Head,
    pub outcome: ChecksOutcome,
}

/// How one job, or a whole run, stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Pending,
    Passed,
    Failed,
}

impl RunState {
    pub const fn as_str(self) -> &'static str {
        match self {
            RunState::Pending => "pending",
            RunState::Passed => "passed",
            RunState::Failed => "failed",
        }
    }
}

impl fmt::Display for RunState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckJob {
    pub name: String,
    pub state: RunState,
}

/// One run of the host's checks at a head, by the host's number for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckRun {
    pub run: u64,
    pub head: Head,
    pub jobs: Vec<CheckJob>,
}

impl CheckRun {
    /// A failed job fails the run even while others run; a run with no job has not
    /// started, so it cannot pass.
    pub fn state(&self) -> RunState {
        if self.jobs.iter().any(|job| job.state == RunState::Failed) {
            RunState::Failed
        } else if self.jobs.is_empty() || self.jobs.iter().any(|job| job.state == RunState::Pending)
        {
            RunState::Pending
        } else {
            RunState::Passed
        }
    }
}

/// The runs at a change's head now. A run at an older head is not among them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeRuns {
    pub head: Head,
    pub runs: Vec<CheckRun>,
}

/// Whether the change merges into its base as it stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mergeability {
    Clean,
    Conflicting,
    /// The host has not worked it out yet: ask again.
    Unknown,
}

/// What the coder reported, as far as the change's text needs it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeReport {
    /// The tickets the mission closes, one line each.
    pub tickets_closed: Vec<String>,
    /// What the product does now that it did not, in a few lines.
    pub product_delta: String,
    /// Why each fix round was opened, oldest first, one line each: see [`round_causes`].
    pub round_causes: Vec<String>,
}

/// The rounds a mission went through before this text was written.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rounds {
    pub fix: u8,
    pub merge: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeText {
    pub title: String,
    pub body: String,
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn cut(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let kept: String = text.chars().take(limit.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

/// The text of a mission's change: its title is the mission's id and title, its body
/// the milestones, the tickets closed, the product delta and the rounds. The body lists
/// every round, so rewriting it at a later round loses none.
pub fn change_text(
    mission: &Mission,
    milestones: &[Milestone],
    report: &ChangeReport,
    rounds: Rounds,
) -> ChangeText {
    let title = cut(
        &format!("{}: {}", mission.id, one_line(&mission.title)),
        TITLE_LIMIT,
    );
    let mut ordered: Vec<&Milestone> = milestones.iter().collect();
    ordered.sort_by_key(|m| m.position);
    let mut body = String::new();
    body.push_str("## Milestones\n\n");
    if ordered.is_empty() {
        body.push_str("None.\n");
    }
    for milestone in ordered {
        let position: NonZeroU32 = milestone.position;
        body.push_str(&format!("{position}. {}\n", one_line(&milestone.title)));
    }
    body.push_str("\n## Tickets closed\n\n");
    if report.tickets_closed.is_empty() {
        body.push_str("None.\n");
    }
    for ticket in &report.tickets_closed {
        body.push_str(&format!("- {}\n", one_line(ticket)));
    }
    body.push_str("\n## Product delta\n\n");
    let delta = report.product_delta.trim();
    body.push_str(if delta.is_empty() { "None." } else { delta });
    body.push_str("\n\n## Rounds\n\n");
    body.push_str(&format!(
        "- fix rounds: {}\n- merge rounds: {}\n",
        rounds.fix, rounds.merge
    ));
    for cause in &report.round_causes {
        body.push_str(&format!("- {}\n", one_line(cause)));
    }
    ChangeText { title, body }
}

/// The findings of a failed run: one per failed job, naming the head and carrying the end
/// of the job's log, for the fix item that job becomes.
pub fn failure_findings(head: &Head, jobs: &[FailedJob]) -> Vec<Finding> {
    jobs.iter()
        .map(|job| {
            let tail = job.log_tail.trim_end();
            let log = if tail.is_empty() {
                "The host kept no log for it.".to_owned()
            } else {
                // A fence longer than any run of backticks in the log keeps the log inside it.
                let longest = tail
                    .split(|c| c != '`')
                    .map(str::len)
                    .max()
                    .unwrap_or(0)
                    .max(2);
                let fence = "`".repeat(longest.saturating_add(1));
                format!("The end of its log:\n\n{fence}text\n{tail}\n{fence}")
            };
            Finding {
                title: cut(
                    &format!("Check failed: {}", one_line(&job.name)),
                    TITLE_LIMIT,
                ),
                body: format!(
                    "The job `{}` failed at head `{}`.\n\n{log}\n",
                    one_line(&job.name),
                    head.0
                ),
            }
        })
        .collect()
}

/// Why each fix round was opened, from the mission's events in order and its fix items:
/// a `not valid` verdict or a failed run that opened a round, with the titles of the
/// items it made. A merge round is no fix round and is not listed.
pub fn round_causes(events: &[MissionEvent], fixes: &[FixItem]) -> Vec<String> {
    let mut causes = Vec::new();
    let mut round: u8 = 0;
    for event in events {
        let (origin, listed): (&str, &[FixId]) = match event {
            MissionEvent::Verdict { fixes, .. } if !fixes.is_empty() => ("the review", fixes),
            MissionEvent::ChecksFailed { fixes, .. } if !fixes.is_empty() => ("the checks", fixes),
            MissionEvent::Contradicted { fix, .. } => {
                ("a contradicted assumption", std::slice::from_ref(fix))
            }
            MissionEvent::Validated { .. }
            | MissionEvent::Started { .. }
            | MissionEvent::ReviewRequested { .. }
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
            | MissionEvent::Conflicted { .. } => continue,
        };
        round = round.saturating_add(1);
        let titles: Vec<String> = listed
            .iter()
            .filter_map(|id| fixes.iter().find(|item| item.id == *id))
            .map(|item| one_line(&item.title))
            .collect();
        causes.push(format!(
            "fix round {round}, from {origin}: {}",
            titles.join("; ")
        ));
    }
    causes
}

pub mod logs;
pub mod runs;

#[cfg(test)]
mod tests;
