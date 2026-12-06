//! The runs of a mission's change as the Checks page lists them (DEC-0078): each run the
//! server recorded, with what it led to. A pure reading of the mission's events, so the
//! page works offline on what was last recorded.

use crate::change::{ChangeId, CheckRun, RunState};
use crate::flow::MissionEvent;
use crate::id::{FixId, MissionId};
use crate::progress::Timestamp;

/// What a run led to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Led {
    /// Still running, or nothing followed it yet.
    Nothing,
    /// The review was started: the run passed and the mission moved on.
    Review,
    /// The run failed and the work went back to a coder, as these fix items.
    SentBack(Vec<FixId>),
    /// The run failed and no round was left: nothing went back, a human must look.
    Stopped,
}

/// One run of a mission's change, as of the last time the server recorded it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRecord {
    pub mission: MissionId,
    pub change: Option<ChangeId>,
    pub run: CheckRun,
    /// When the server last recorded it.
    pub at: Timestamp,
    pub led: Led,
}

impl RunRecord {
    pub fn state(&self) -> RunState {
        self.run.state()
    }

    /// Whether it counts in the page's number: running or failed.
    pub fn counts(&self) -> bool {
        match self.state() {
            RunState::Pending | RunState::Failed => true,
            RunState::Passed => false,
        }
    }

    /// A failed run that did not go back to a coder: the Inbox lists it (DEC-0078).
    pub fn needs_the_human(&self) -> bool {
        self.state() == RunState::Failed && self.led == Led::Stopped
    }
}

/// The runs a mission's events record, oldest first. A run recorded twice is one run, as
/// its last record says. The server writes a run's failure in the group that records it,
/// so a failed run is sent back by the failure event that follows it.
pub fn runs_of<'a>(
    mission: MissionId,
    events: impl IntoIterator<Item = (Timestamp, &'a MissionEvent)>,
) -> Vec<RunRecord> {
    let mut change: Option<ChangeId> = None;
    let mut records: Vec<RunRecord> = Vec::new();
    // The runs recorded since the last verdict of the checks.
    let mut open: Vec<u64> = Vec::new();
    for (at, event) in events {
        match event {
            MissionEvent::ChangeOpened { change: opened, .. } => change = Some(opened.clone()),
            MissionEvent::ChecksRecorded { run, .. } => {
                match records.iter_mut().find(|known| known.run.run == run.run) {
                    Some(known) => {
                        known.run = run.clone();
                        known.at = at;
                        known.led = Led::Nothing;
                    }
                    None => records.push(RunRecord {
                        mission,
                        change: change.clone(),
                        run: run.clone(),
                        at,
                        led: Led::Nothing,
                    }),
                }
                if !open.contains(&run.run) {
                    open.push(run.run);
                }
            }
            MissionEvent::ChecksPassed { .. } => {
                for record in records
                    .iter_mut()
                    .filter(|record| open.contains(&record.run.run))
                {
                    if record.state() == RunState::Passed {
                        record.led = Led::Review;
                    }
                }
                open.clear();
            }
            MissionEvent::ChecksFailed { fixes, .. } => {
                for record in records
                    .iter_mut()
                    .filter(|record| open.contains(&record.run.run))
                {
                    if record.state() == RunState::Failed {
                        record.led = if fixes.is_empty() {
                            Led::Stopped
                        } else {
                            Led::SentBack(fixes.clone())
                        };
                    }
                }
                open.clear();
            }
            MissionEvent::Validated { .. }
            | MissionEvent::Started { .. }
            | MissionEvent::ReviewRequested { .. }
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
    }
    records
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::change::{CheckJob, Head};

    fn mission() -> MissionId {
        MissionId::new(1)
    }

    fn at(n: u64) -> Timestamp {
        Timestamp::from_unix_seconds(n)
    }

    fn run(number: u64, state: RunState) -> MissionEvent {
        MissionEvent::ChecksRecorded {
            mission: mission(),
            run: CheckRun {
                run: number,
                head: Head("h".to_owned()),
                jobs: vec![CheckJob {
                    name: "check".to_owned(),
                    state,
                }],
            },
        }
    }

    fn failed(fixes: &[u32]) -> MissionEvent {
        MissionEvent::ChecksFailed {
            mission: mission(),
            fixes: fixes.iter().map(|n| FixId::new(*n)).collect(),
            findings: Vec::new(),
        }
    }

    fn read(events: &[MissionEvent]) -> Vec<RunRecord> {
        runs_of(
            mission(),
            events.iter().enumerate().map(|(n, e)| (at(n as u64), e)),
        )
    }

    #[test]
    fn a_failure_with_a_round_sends_the_run_back_and_one_without_stops() {
        let records = read(&[
            run(1, RunState::Failed),
            failed(&[7]),
            run(2, RunState::Failed),
            failed(&[]),
        ]);
        assert_eq!(records[0].led, Led::SentBack(vec![FixId::new(7)]));
        assert!(!records[0].needs_the_human());
        assert_eq!(records[1].led, Led::Stopped);
        assert!(records[1].needs_the_human());
    }

    #[test]
    fn a_passing_run_led_to_the_review_and_a_pending_one_to_nothing() {
        let records = read(&[
            run(1, RunState::Pending),
            run(1, RunState::Passed),
            MissionEvent::ChecksPassed {
                mission: mission(),
                route: None,
            },
            run(2, RunState::Pending),
        ]);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].led, Led::Review);
        assert_eq!(records[1].led, Led::Nothing);
        assert!(records[1].counts());
        assert!(!records[0].counts());
    }
}
