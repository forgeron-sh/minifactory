//! The Checks page and a run opened over it (DEC-0078) as data: the rows, the tabs, what
//! each tab holds and what it still has to ask the server for. No terminal here, so it is
//! tested without one. The view never calls the code host: logs and the workflow file
//! come through the server, by the loop, when a tab asks for them.

use std::collections::BTreeMap;

use crate::state::Store;
use minifactory_model::workflow::{self, Graph};
use minifactory_model::{
    LogWindow, MissionId, MissionSnapshot, RunRecord, RunState, first_failing_line, runs_of,
};
use minifactory_protocol::RunWorkflow;
use minifactory_store::Record;

use super::model::{Snapshot, span};
use crate::read::mission_events;

/// The runs of every mission that has a change, newest first. A mission whose log cannot
/// be read has no runs here: `log` reports the ref.
pub fn read(store: &Store, missions: &BTreeMap<String, MissionSnapshot>) -> Vec<RunRecord> {
    let mut all: Vec<RunRecord> = Vec::new();
    for snapshot in missions.values().filter(|snapshot| snapshot.change_open) {
        let Ok(lines) = mission_events(store, snapshot.mission.id) else {
            continue;
        };
        let events: Vec<_> = lines
            .iter()
            .filter_map(|line| match &line.record {
                Record::Event(event) => Some((line.at, event)),
                Record::Created(_) => None,
            })
            .collect();
        all.extend(runs_of(snapshot.mission.id, events));
    }
    all.sort_by_key(|record| std::cmp::Reverse((record.at, record.run.run)));
    all
}

/// The page's number: the runs running or failed.
pub fn count(snapshot: &Snapshot) -> usize {
    snapshot.runs.iter().filter(|run| run.counts()).count()
}

/// A row of the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRow {
    /// `#214`.
    pub id: String,
    pub state: RunState,
    pub mission: String,
    pub title: String,
    /// The pull request, `#7`, when the server recorded the change.
    pub change: String,
    /// One state per job, in the run's order.
    pub strip: Vec<RunState>,
    /// What it led to, in words.
    pub led: String,
    pub age: String,
}

pub fn led_text(record: &RunRecord) -> String {
    use minifactory_model::Led;
    match &record.led {
        Led::Nothing => match record.state() {
            RunState::Pending => "running".to_owned(),
            RunState::Passed => "waiting for the others".to_owned(),
            RunState::Failed => "not judged yet".to_owned(),
        },
        Led::Review => "review started".to_owned(),
        Led::SentBack(fixes) => {
            let names: Vec<String> = fixes.iter().map(ToString::to_string).collect();
            format!("fix round: {}", names.join(", "))
        }
        Led::Stopped => "nothing went back: needs you".to_owned(),
    }
}

pub fn rows(snapshot: &Snapshot) -> Vec<RunRow> {
    let now = snapshot.read_at.as_unix_seconds();
    snapshot
        .runs
        .iter()
        .map(|record| RunRow {
            id: format!("#{}", record.run.run),
            state: record.state(),
            mission: record.mission.to_string(),
            title: snapshot
                .missions
                .get(&record.mission.to_string())
                .map(|mission| mission.mission.title.clone())
                .unwrap_or_default(),
            change: record
                .change
                .as_ref()
                .map_or_else(String::new, |change| format!("#{change}")),
            strip: record.run.jobs.iter().map(|job| job.state).collect(),
            led: led_text(record),
            age: span(now.saturating_sub(record.at.as_unix_seconds())),
        })
        .collect()
}

/// The tabs of a run: Sent back only when the run sent work back.
pub fn tabs_of(record: &RunRecord) -> Vec<&'static str> {
    let mut tabs = vec!["Graph", "Logs"];
    if matches!(record.led, minifactory_model::Led::SentBack(_)) {
        tabs.push("Sent back");
    }
    tabs.push("ci.yml");
    tabs
}

/// What a tab has asked of the server and has not been given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wanted {
    /// A window of a job's log from `start`, or its end.
    Log {
        job: String,
        start: Option<usize>,
    },
    Workflow,
}

/// What the server gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fetched {
    Log(LogWindow),
    Workflow(RunWorkflow),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loaded<T> {
    Waiting,
    Ready(T),
    /// The server could not give it, in one line.
    Failed(String),
}

/// How many lines a window asks for.
pub const WINDOW: usize = 200;

/// A run opened over the Checks page.
#[derive(Debug, Clone)]
pub struct RunView {
    pub record: RunRecord,
    pub title: String,
    pub tab: usize,
    /// The job selected on the Logs tab.
    pub job: usize,
    /// Lines of the window hidden below the last one shown: 0 follows the end.
    pub from_end: usize,
    pub logs: BTreeMap<String, Loaded<LogWindow>>,
    pub workflow: Loaded<RunWorkflow>,
    wanted: Vec<Wanted>,
}

impl RunView {
    pub fn open(record: RunRecord, title: String) -> Self {
        let mut view = Self {
            record,
            title,
            tab: 0,
            job: 0,
            from_end: 0,
            logs: BTreeMap::new(),
            workflow: Loaded::Waiting,
            wanted: vec![Wanted::Workflow],
        };
        // The graph shows the first failing line of a failed job.
        for name in view.failed_jobs() {
            view.want_log(&name, None);
        }
        view
    }

    fn failed_jobs(&self) -> Vec<String> {
        self.record
            .run
            .jobs
            .iter()
            .filter(|job| job.state == RunState::Failed)
            .map(|job| job.name.clone())
            .collect()
    }

    fn want_log(&mut self, job: &str, start: Option<usize>) {
        let wanted = Wanted::Log {
            job: job.to_owned(),
            start,
        };
        if !self.wanted.contains(&wanted) {
            self.wanted.push(wanted);
        }
    }

    pub fn tabs(&self) -> Vec<&'static str> {
        tabs_of(&self.record)
    }

    pub fn tab_name(&self) -> &'static str {
        self.tabs().get(self.tab).copied().unwrap_or("Graph")
    }

    pub fn next_tab(&mut self, forward: bool) {
        let count = self.tabs().len().max(1);
        self.tab = if forward {
            (self.tab + 1) % count
        } else {
            (self.tab + count - 1) % count
        };
        self.from_end = 0;
        self.ask_for_tab();
    }

    /// The job the Logs tab shows.
    pub fn job_name(&self) -> Option<&str> {
        self.record
            .run
            .jobs
            .get(self.job)
            .map(|job| job.name.as_str())
    }

    fn ask_for_tab(&mut self) {
        if self.tab_name() == "Logs"
            && let Some(name) = self.job_name().map(str::to_owned)
            && !self.logs.contains_key(&name)
        {
            self.want_log(&name, None);
        }
    }

    pub fn select_job(&mut self, down: bool) {
        let last = self.record.run.jobs.len().saturating_sub(1);
        self.job = if down {
            (self.job + 1).min(last)
        } else {
            self.job.saturating_sub(1)
        };
        self.from_end = 0;
        self.ask_for_tab();
    }

    /// Scrolls the log by a line; at the first line of a window that has earlier lines,
    /// the window before it is asked for, and at the last line of one that has later
    /// lines, the window after it.
    pub fn scroll(&mut self, up: bool) {
        let Some(name) = self.job_name().map(str::to_owned) else {
            return;
        };
        let Some(Loaded::Ready(window)) = self.logs.get(&name) else {
            return;
        };
        let held = window.lines.len();
        let (start, next) = (window.start, window.next_start());
        if up {
            if self.from_end + 1 < held {
                self.from_end += 1;
            } else if start > 0 {
                self.want_log(&name, Some(start.saturating_sub(WINDOW)));
            }
        } else if self.from_end > 0 {
            self.from_end -= 1;
        } else if let Some(next) = next {
            self.want_log(&name, Some(next));
        }
    }

    /// A new reading of the project: the run as the server last recorded it. A job that is
    /// still running has its log read again, so its output grows.
    pub fn reread(&mut self, snapshot: &Snapshot) {
        let Some(found) = snapshot
            .runs
            .iter()
            .find(|run| run.mission == self.record.mission && run.run.run == self.record.run.run)
        else {
            return;
        };
        self.record = found.clone();
        let running: Vec<String> = self
            .record
            .run
            .jobs
            .iter()
            .filter(|job| job.state == RunState::Pending)
            .map(|job| job.name.clone())
            .collect();
        if self.tab_name() == "Logs"
            && let Some(name) = self.job_name().map(str::to_owned)
            && running.contains(&name)
            && self.from_end == 0
        {
            self.want_log(&name, None);
        }
        let tabs = self.tabs();
        self.tab = self.tab.min(tabs.len().saturating_sub(1));
    }

    pub fn take_wanted(&mut self) -> Option<Wanted> {
        if self.wanted.is_empty() {
            None
        } else {
            Some(self.wanted.remove(0))
        }
    }

    pub fn loaded(&mut self, wanted: &Wanted, answer: Result<Fetched, String>) {
        match (wanted, answer) {
            (Wanted::Log { job, .. }, Ok(Fetched::Log(window))) => {
                self.logs.insert(job.clone(), Loaded::Ready(window));
                self.from_end = 0;
            }
            (Wanted::Log { job, .. }, Err(why)) => {
                self.logs.insert(job.clone(), Loaded::Failed(why));
            }
            (Wanted::Workflow, Ok(Fetched::Workflow(file))) => {
                self.workflow = Loaded::Ready(file);
            }
            (Wanted::Workflow, Err(why)) => self.workflow = Loaded::Failed(why),
            (Wanted::Log { job, .. }, Ok(Fetched::Workflow(_))) => {
                self.logs.insert(
                    job.clone(),
                    Loaded::Failed("an answer of the wrong kind".into()),
                );
            }
            (Wanted::Workflow, Ok(Fetched::Log(_))) => {
                self.workflow = Loaded::Failed("an answer of the wrong kind".to_owned());
            }
        }
    }

    /// The first failing line of a job's log, for the graph.
    pub fn failing_line(&self, job: &str) -> Option<String> {
        match self.logs.get(job) {
            Some(Loaded::Ready(window)) => first_failing_line(&window.lines.join("\n")),
            Some(Loaded::Waiting | Loaded::Failed(_)) | None => None,
        }
    }

    /// The workflow laid out, or why it cannot be.
    pub fn graph(&self) -> Result<Graph, String> {
        match &self.workflow {
            Loaded::Ready(file) => workflow::parse(&file.text)
                .and_then(|parsed| parsed.layout())
                .map_err(|err| err.to_string()),
            Loaded::Waiting => Err("reading the workflow".to_owned()),
            Loaded::Failed(why) => Err(why.clone()),
        }
    }

    /// The state of the job a node is, by the label the host gives its check.
    pub fn state_of(&self, label: &str) -> Option<RunState> {
        self.record
            .run
            .jobs
            .iter()
            .find(|job| job.name == label)
            .map(|job| job.state)
    }

    pub fn mission_id(&self) -> MissionId {
        self.record.mission
    }
}
