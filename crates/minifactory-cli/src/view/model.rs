//! The screen as data: a reading of the store into four sections, the selection among
//! their items, and the text to draw. No terminal here, so it is tested without one.

use minifactory_model::{
    Ending, MissionId, MissionSnapshot, MissionState, Question, QuestionId, Session, SessionEnd,
    SessionState, Timestamp,
};
use minifactory_store::Store;

use crate::failure::Failure;
use crate::run::{Turn, turn};
use crate::status::Waiting;
use crate::time::utc;

/// How many finished missions the last section lists (DEC-0027).
const DONE_SHOWN: usize = 10;

/// The four sections, in the order they are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Running,
    Waiting,
    Queued,
    Done,
}

impl Section {
    pub const ALL: [Self; 4] = [Self::Waiting, Self::Running, Self::Queued, Self::Done];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Running => "RUNNING",
            Self::Waiting => "NEEDS YOU",
            Self::Queued => "QUEUED",
            Self::Done => "DONE",
        }
    }
}

/// A mission that is `done` or `abandoned`, and when its last event was written.
#[derive(Debug, Clone)]
pub struct Finished {
    pub snapshot: MissionSnapshot,
    pub at: Timestamp,
    /// The first seven characters of the hash of its last event.
    pub head: String,
}

/// One reading of the store.
pub struct Snapshot {
    /// Where the store was opened from, so a detail is read from the same repository.
    pub repository: std::path::PathBuf,
    pub repo: String,
    pub base: String,
    pub read_at: Timestamp,
    /// Sessions in state `running` or `stale`, in identifier order.
    pub running: Vec<Session>,
    pub waiting: Vec<Waiting>,
    /// What the agent proposed for each open question waiting, by question identifier.
    pub proposals: std::collections::BTreeMap<String, Vec<String>>,
    /// The entities `status` could not read, as it prints them after its items.
    pub strays: Vec<String>,
    /// The missions of the queue of `orchestrate`, in its order.
    pub queued: Vec<MissionSnapshot>,
    pub done: Vec<Finished>,
    /// The missions in state `running` that no session runs and no open question waits
    /// on: their agent ended mid-way, and what they wait for is a `run` (NB-0185).
    pub orphans: Vec<MissionSnapshot>,
    /// The missions `running` or in `review` that no session runs at this moment, yet
    /// wait on neither the human nor a question: between two sessions of a `run`. They are
    /// shown under RUNNING and never queued (NB-0194, NB-0202).
    pub unattended: Vec<MissionSnapshot>,
    /// Every mission, by identifier, for the titles of the rows of sessions.
    pub missions: std::collections::BTreeMap<String, MissionSnapshot>,
}

/// One row of a section: the entity its detail is about, and the text drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub text: String,
    /// The identifier the left panel shows: the mission for a session.
    pub label: String,
    pub title: String,
    /// The state word the mark is taken from.
    pub state: &'static str,
    /// The right column: an age, the turn, or a short hash.
    pub right: String,
    /// The mission the right panel is about, when the item has one.
    pub mission: Option<String>,
}

/// Reads the four sections from `store` at the clock `now`. Each one is read as the
/// command it mirrors reads it, so the view never disagrees with `status`, with the queue
/// of `orchestrate` or with `list sessions`.
pub fn read(store: &Store, now: Timestamp) -> Result<Snapshot, Failure> {
    let sessions = crate::run::sessions(store)
        .map_err(|err| Failure::store("cannot read the sessions", &err))?;
    let running: Vec<Session> = sessions
        .into_iter()
        .filter(|session| match session.state(now) {
            SessionState::Running | SessionState::Stale => true,
            SessionState::Ended | SessionState::Lost => false,
        })
        .collect();
    let gathered = crate::status::gather(store)?;
    let (waiting, strays) = (gathered.found, gathered.strays);
    let proposals = proposals_of(store, &waiting)?;
    let questions = crate::orchestrate::questions_of(store);
    let queue =
        crate::orchestrate::queue_of(store, &questions).map_err(|err| Failure::from_error(&err))?;
    let mut queued = Vec::new();
    for id in queue {
        if let Some(entry) = store
            .read::<MissionSnapshot>(id)
            .map_err(|err| Failure::store("cannot read the queued missions", &err))?
        {
            queued.push(entry.snapshot);
        }
    }
    // What stays queued as a done mission is not listed again under DONE.
    let queued_ids: Vec<MissionId> = queued
        .iter()
        .filter(|queued| {
            !running
                .iter()
                .any(|session| session.mission == queued.mission.id)
        })
        .map(|queued| queued.mission.id)
        .collect();
    let (missions, done) = missions_and_finished(store, &queued_ids)?;
    let orphans = orphans_of(&missions, &running, &waiting);
    let unattended = unattended_of(&missions, &running, &waiting, &orphans);
    // What waits for a `run` is not queued, and neither is what runs: the queue is what
    // `orchestrate` carries next. Each mission is in one section (NB-0194, NB-0202).
    queued.retain(|queued| {
        let id = queued.mission.id;
        !is_running_state(queued.state)
            && !orphans.iter().any(|orphan| orphan.mission.id == id)
            && !running.iter().any(|session| session.mission == id)
    });
    Ok(Snapshot {
        repository: store
            .workdir()
            .unwrap_or_else(|| store.common_dir())
            .to_path_buf(),
        repo: repo_name(store),
        base: base_branch(store),
        read_at: now,
        running,
        waiting,
        proposals,
        strays,
        queued,
        done,
        orphans,
        unattended,
        missions,
    })
}

/// Whether a mission in `state` is at work: the one answer that puts a mission under
/// RUNNING and counts it as running, in `view`, `view --all` and `status`.
const fn is_running_state(state: MissionState) -> bool {
    match state {
        MissionState::Running | MissionState::Review => true,
        MissionState::Draft
        | MissionState::Ready
        | MissionState::Done
        | MissionState::Abandoned
        | MissionState::Problem
        | MissionState::Held => false,
    }
}

/// The missions at work that have no live session, are not an orphan and are not waiting
/// on a question, in identifier order.
fn unattended_of(
    missions: &std::collections::BTreeMap<String, MissionSnapshot>,
    running: &[Session],
    waiting: &[Waiting],
    orphans: &[MissionSnapshot],
) -> Vec<MissionSnapshot> {
    missions
        .iter()
        .filter(|(id, mission)| {
            is_running_state(mission.state)
                && !running
                    .iter()
                    .any(|session| session.mission.to_string() == **id)
                && !waiting
                    .iter()
                    .any(|item| item.mission.is_some_and(|asked| asked.to_string() == **id))
                && !orphans
                    .iter()
                    .any(|orphan| orphan.mission.id.to_string() == **id)
        })
        .map(|(_, mission)| mission.clone())
        .collect()
}

impl Snapshot {
    /// How many missions are at work: those with a live session and those `unattended`,
    /// each once. What `status` and `view --all` count as running.
    pub fn running_count(&self) -> usize {
        self.running
            .iter()
            .map(|session| session.mission)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            + self
                .unattended
                .iter()
                .filter(|mission| {
                    !self
                        .running
                        .iter()
                        .any(|session| session.mission == mission.mission.id)
                })
                .count()
    }
}

/// The missions `running` with no live session, in identifier order. A session that is
/// stale still counts as a session: it is listed under RUNNING with its silence. A mission
/// with an open question is waiting on that question, which is listed.
fn orphans_of(
    missions: &std::collections::BTreeMap<String, MissionSnapshot>,
    running: &[Session],
    waiting: &[Waiting],
) -> Vec<MissionSnapshot> {
    missions
        .iter()
        .filter(|(id, mission)| {
            // Any other state has its own place: only `running` says an agent is at work.
            matches!(mission.state, MissionState::Running)
                && !running
                    .iter()
                    .any(|session| session.mission.to_string() == **id)
                && !waiting
                    .iter()
                    .any(|item| item.mission.is_some_and(|asked| asked.to_string() == **id))
        })
        .map(|(_, mission)| mission.clone())
        .collect()
}

/// What an orphan says in place of a title: the role whose session ended.
fn orphan_note(mission: &MissionSnapshot) -> String {
    let role = match turn(mission) {
        Turn::Agent(role) => role.to_string(),
        Turn::Milestones => "coder".to_owned(),
        // A running mission has an agent's turn; any other answer is the general word.
        Turn::Human | Turn::Held | Turn::Closed => "agent".to_owned(),
    };
    format!("{role} ended mid-way")
}

/// The answers proposed for the open questions in `waiting`.
fn proposals_of(
    store: &Store,
    waiting: &[Waiting],
) -> Result<std::collections::BTreeMap<String, Vec<String>>, Failure> {
    let mut proposals = std::collections::BTreeMap::new();
    for item in waiting {
        let Ok(id) = item.row.id.parse::<QuestionId>() else {
            continue;
        };
        if let Some(entry) = store
            .read::<Question>(id)
            .map_err(|err| Failure::store("cannot read the questions", &err))?
        {
            proposals.insert(item.row.id.clone(), entry.snapshot.options);
        }
    }
    Ok(proposals)
}

/// Every mission by identifier, and the last [`DONE_SHOWN`] of them `done` or `abandoned`,
/// by the time of their last event, newest first; on equal times the higher number is the
/// newer.
fn missions_and_finished(
    store: &Store,
    queued: &[MissionId],
) -> Result<
    (
        std::collections::BTreeMap<String, MissionSnapshot>,
        Vec<Finished>,
    ),
    Failure,
> {
    let what = "cannot read the missions";
    let listing = store
        .list::<MissionId>()
        .map_err(|err| Failure::store(what, &err))?;
    let mut missions = std::collections::BTreeMap::new();
    let mut done = Vec::new();
    for id in listing.ids {
        let Some(entry) = store
            .read::<MissionSnapshot>(id)
            .map_err(|err| Failure::store(what, &err))?
        else {
            continue;
        };
        missions.insert(id.to_string(), entry.snapshot.clone());
        match entry.snapshot.state {
            // A done mission whose merge is still to do is queued, and only there.
            MissionState::Done if queued.contains(&id) => {}
            MissionState::Done | MissionState::Abandoned => {
                let at = store
                    .written_at(entry.head)
                    .map_err(|err| Failure::store(what, &err))?;
                done.push(Finished {
                    snapshot: entry.snapshot,
                    at,
                    head: entry.head.to_string().chars().take(7).collect(),
                });
            }
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Running
            | MissionState::Review
            | MissionState::Problem
            | MissionState::Held => {}
        }
    }
    done.sort_by_key(|finished| std::cmp::Reverse((finished.at, finished.snapshot.mission.id)));
    done.truncate(DONE_SHOWN);
    Ok((missions, done))
}

/// The directory name of the repository, for the header.
fn repo_name(store: &Store) -> String {
    store
        .workdir()
        .and_then(|path| path.file_name())
        .map_or_else(
            || "-".to_owned(),
            |name| name.to_string_lossy().into_owned(),
        )
}

/// The branch checked out where the store was opened, which is the base of the merges.
fn base_branch(store: &Store) -> String {
    let Some(dir) = store.workdir() else {
        return "-".to_owned();
    };
    std::process::Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(dir)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map_or_else(
            || "-".to_owned(),
            |output| String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        )
}

/// A duration as a few characters: `45s`, `3m05s`, `2h00m`.
fn span(seconds: u64) -> String {
    let (hours, minutes, rest) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    if hours > 0 {
        format!("{hours}h{minutes:02}m")
    } else if minutes > 0 {
        format!("{minutes}m{rest:02}s")
    } else {
        format!("{rest}s")
    }
}

fn running_text(session: &Session, now: Timestamp) -> String {
    let at = now.as_unix_seconds();
    format!(
        "{}  {}  {:<9} {:<12} {:<7} age {}  heartbeat {} ago",
        session.id,
        session.mission,
        session.role,
        session.host,
        session.state(now),
        span(at.saturating_sub(session.started_at.as_unix_seconds())),
        span(at.saturating_sub(session.last_heartbeat.as_unix_seconds())),
    )
}

/// Whose turn it is, in a few words.
fn turn_text(snapshot: &MissionSnapshot) -> String {
    match turn(snapshot) {
        Turn::Agent(role) => format!("turn {role}"),
        Turn::Milestones => "turn coder (milestones)".to_owned(),
        Turn::Human => "turn you".to_owned(),
        Turn::Held => "turn you (held)".to_owned(),
        Turn::Closed => "closed".to_owned(),
    }
}

/// Whose turn it is, for the right column: the role, `you` or `closed`.
fn turn_short(snapshot: &MissionSnapshot) -> String {
    match turn(snapshot) {
        Turn::Agent(role) => role.to_string(),
        Turn::Milestones => "coder".to_owned(),
        Turn::Human | Turn::Held => "you".to_owned(),
        Turn::Closed => "closed".to_owned(),
    }
}

fn mission_text(snapshot: &MissionSnapshot) -> String {
    // A mission that had a merge round says so where its round is shown.
    let round = if snapshot.merge_rounds > 0 {
        format!(
            "round {} merge round {}",
            snapshot.round, snapshot.merge_rounds
        )
    } else {
        format!("round {}", snapshot.round)
    };
    format!(
        "{}  {:<9} {round}  {:<22} {}",
        snapshot.mission.id,
        snapshot.state,
        turn_text(snapshot),
        snapshot.mission.title
    )
}

/// The rows of `section` at the clock `now`.
pub fn items(snapshot: &Snapshot, section: Section, now: Timestamp) -> Vec<Item> {
    let at = now.as_unix_seconds();
    match section {
        Section::Running => snapshot
            .running
            .iter()
            .map(|session| {
                let mission = session.mission.to_string();
                Item {
                    id: session.id.to_string(),
                    text: running_text(session, now),
                    label: mission.clone(),
                    title: snapshot
                        .missions
                        .get(&mission)
                        .map_or_else(String::new, |found| found.mission.title.clone()),
                    state: session.state(now).as_str(),
                    right: span(at.saturating_sub(session.started_at.as_unix_seconds())),
                    mission: Some(mission),
                }
            })
            .chain(snapshot.unattended.iter().map(|mission| Item {
                id: mission.mission.id.to_string(),
                text: mission_text(mission),
                label: mission.mission.id.to_string(),
                title: mission.mission.title.clone(),
                state: mission.state.as_str(),
                right: turn_short(mission),
                mission: Some(mission.mission.id.to_string()),
            }))
            .collect(),
        Section::Waiting => snapshot
            .waiting
            .iter()
            .map(|waiting| Item {
                id: waiting.row.id.clone(),
                text: waiting.line(),
                label: waiting.row.id.clone(),
                title: waiting.row.title.clone(),
                state: waiting.row.state_text(),
                right: span(at.saturating_sub(waiting.since.as_unix_seconds())),
                mission: waiting
                    .mission
                    .map(|mission| mission.to_string())
                    .or_else(|| {
                        waiting
                            .row
                            .id
                            .starts_with("MIS-")
                            .then(|| waiting.row.id.clone())
                    }),
            })
            .chain(snapshot.orphans.iter().map(|mission| Item {
                id: mission.mission.id.to_string(),
                text: format!(
                    "{}  {:<9} {}  {}  minifactory run {}",
                    mission.mission.id,
                    mission.state,
                    orphan_note(mission),
                    mission.mission.title,
                    mission.mission.id
                ),
                label: mission.mission.id.to_string(),
                title: orphan_note(mission),
                state: mission.state.as_str(),
                right: String::new(),
                mission: Some(mission.mission.id.to_string()),
            }))
            .collect(),
        Section::Queued => snapshot
            .queued
            .iter()
            .map(|mission| Item {
                id: mission.mission.id.to_string(),
                text: mission_text(mission),
                label: mission.mission.id.to_string(),
                title: mission.mission.title.clone(),
                state: mission.state.as_str(),
                right: turn_short(mission),
                mission: Some(mission.mission.id.to_string()),
            })
            .collect(),
        Section::Done => snapshot
            .done
            .iter()
            .map(|finished| Item {
                id: finished.snapshot.mission.id.to_string(),
                text: format!("{}  {}", utc(finished.at), mission_text(&finished.snapshot)),
                label: finished.snapshot.mission.id.to_string(),
                title: finished.snapshot.mission.title.clone(),
                state: finished.snapshot.state.as_str(),
                right: finished.head.clone(),
                mission: Some(finished.snapshot.mission.id.to_string()),
            })
            .collect(),
    }
}

/// The number a section's title and the top line show: missions, not rows. A mission
/// with two sessions has two rows under RUNNING and counts once.
pub fn count(snapshot: &Snapshot, section: Section) -> usize {
    match section {
        Section::Running => snapshot.running_count(),
        Section::Waiting | Section::Queued | Section::Done => length(snapshot, section),
    }
}

fn length(snapshot: &Snapshot, section: Section) -> usize {
    match section {
        Section::Running => snapshot.running.len() + snapshot.unattended.len(),
        Section::Waiting => snapshot.waiting.len() + snapshot.orphans.len(),
        Section::Queued => snapshot.queued.len(),
        Section::Done => snapshot.done.len(),
    }
}

/// The selected item: a section and a row in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub section: Section,
    pub row: usize,
}

impl Selection {
    pub const fn first() -> Self {
        Self {
            section: Section::Waiting,
            row: 0,
        }
    }

    /// Where the view opens: the first row of the first section that has one, and the
    /// first section when none has (NB-0204).
    pub fn opening(snapshot: &Snapshot) -> Self {
        Section::ALL
            .iter()
            .find(|section| length(snapshot, **section) > 0)
            .map_or_else(Self::first, |section| Self {
                section: *section,
                row: 0,
            })
    }

    /// One row up in the section, from the first to the last.
    pub fn up(self, snapshot: &Snapshot) -> Self {
        let len = length(snapshot, self.section);
        Self {
            row: if len == 0 {
                0
            } else {
                (self.row + len - 1) % len
            },
            ..self
        }
    }

    /// One row down in the section, from the last to the first.
    pub fn down(self, snapshot: &Snapshot) -> Self {
        let len = length(snapshot, self.section);
        Self {
            row: if len == 0 { 0 } else { (self.row + 1) % len },
            ..self
        }
    }

    /// The first row of the next section that has one, after the last back to the first.
    /// With every section empty the selection stays where it is.
    pub fn tab(self, snapshot: &Snapshot) -> Self {
        let all = Section::ALL;
        let start = all
            .iter()
            .position(|section| *section == self.section)
            .unwrap_or(0);
        (1..=all.len())
            .filter_map(|step| all.get((start + step) % all.len()).copied())
            .find(|section| length(snapshot, *section) > 0)
            .map_or(self, |section| Self { section, row: 0 })
    }

    /// The same place after a new reading: the row is kept when it still exists, the
    /// last one when it does not, and the next section with a row when its own is empty.
    pub fn settle(self, snapshot: &Snapshot) -> Self {
        let len = length(snapshot, self.section);
        if len > 0 {
            return Self {
                row: self.row.min(len - 1),
                ..self
            };
        }
        self.tab(snapshot)
    }
}

/// How many lines of a running session's log a detail holds at most (DEC-0038).
pub const LOG_LINES: usize = 10;

/// What starts the block of a detail that holds the log of a running session.
const LOG_TITLE: &str = "Last lines of the log of ";

/// The block that ends the detail of `id` when a session of it runs and has a log: the
/// session a mission stands for is its latest running one. Nothing when there is no log.
fn log_block(snapshot: &Snapshot, store: &Store, id: &str) -> String {
    let session = snapshot
        .running
        .iter()
        .filter(|session| session.id.to_string() == id || session.mission.to_string() == id)
        .max_by_key(|session| (session.started_at, session.id));
    let Some(session) = session else {
        return String::new();
    };
    let lines = crate::logs::last_lines(store, session.id, LOG_LINES);
    if lines.is_empty() {
        return String::new();
    }
    let mut block = format!("\n{LOG_TITLE}{}:\n", session.id);
    for line in lines {
        block.push_str(&format!("  {line}\n"));
    }
    block
}

/// A detail cut into what `show` prints and the block of log lines that ends
/// it: its title line and its lines.
pub fn split_log(text: &str) -> (&str, Option<(&str, Vec<&str>)>) {
    let Some(at) = text.rfind(&format!("\n{LOG_TITLE}")) else {
        return (text, None);
    };
    let (main, block) = text.split_at(at);
    let mut lines = block.trim_start_matches('\n').lines();
    let title = lines.next().unwrap_or_default();
    (main, Some((title, lines.collect())))
}

/// What Enter opens: the text of the board part of `show` for a mission (`board_in`), of `show` for anything else, read
/// from the repository `snapshot` was read from, never from the process directory. Both
/// are the commands' own output, so the detail is what they print. A failure is shown as
/// the line the command would print.
pub fn detail(snapshot: &Snapshot, id: &str) -> String {
    let output = Store::discover(&snapshot.repository)
        .map_err(|err| Failure::store("cannot open the git repository", &err).into())
        .and_then(|store| {
            if id.starts_with("MIS-") {
                crate::read::board_in(&store, id)
            } else {
                crate::read::show_in(&store, id)
            }
        });
    match output {
        // Read again with every new reading, as the rest of the detail is.
        Ok(output) => {
            let block = Store::discover(&snapshot.repository)
                .map(|store| log_block(snapshot, &store, id))
                .unwrap_or_default();
            format!("{}{block}", output.text())
        }
        Err(err) => format!("{}\n", Failure::from_error(&err)),
    }
}

/// How many lines of a running session's log the right panel reads at most; the drawing
/// keeps as many as it has rows for.
const LIVE_READ: usize = 100;

/// One milestone of the right panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelMilestone {
    pub id: String,
    pub title: String,
    pub state: &'static str,
}

/// One session of the right panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelSession {
    pub id: String,
    pub role: String,
    pub state: &'static str,
    /// `running`, `stale`, `lost`, or how it ended.
    pub how: String,
    pub span: String,
}

/// The newest lines of the log of the running session of the mission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Live {
    pub session: String,
    pub role: String,
    pub lines: Vec<String>,
}

/// What the right panel shows about the selected item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    pub id: String,
    pub title: String,
    pub state: &'static str,
    /// What follows the state on its line: the round, the lane, the difficulty, the model.
    pub facts: Vec<String>,
    /// What is wrong, for a mission whose agent ended mid-way.
    pub note: Option<String>,
    /// The command that settles what waits.
    pub command: Option<String>,
    pub milestones: Vec<PanelMilestone>,
    pub sessions: Vec<PanelSession>,
    pub live: Option<Live>,
}

/// How a session ended, in a few words.
fn how_text(session: &Session, state: SessionState) -> String {
    match session.end {
        None => state.as_str().to_owned(),
        Some(SessionEnd::Lost { .. }) => "lost".to_owned(),
        Some(SessionEnd::Ended { how, .. }) => match how {
            Ending::Exited { code } => format!("exit {code}"),
            Ending::TimedOut => "timed out".to_owned(),
            Ending::Interrupted => "interrupted".to_owned(),
            Ending::Waiting => "waiting".to_owned(),
            Ending::Failed => "failed".to_owned(),
        },
    }
}

/// A log line on one row: control characters become spaces.
fn flat_line(line: &str) -> String {
    line.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// What the right panel shows for `item`: its mission, read from the repository the
/// snapshot was read from; the item itself when it has none. Nothing when the repository
/// cannot be read, as the detail does.
pub fn panel(snapshot: &Snapshot, item: &Item, now: Timestamp) -> Option<Panel> {
    let command = snapshot
        .waiting
        .iter()
        .find(|waiting| waiting.row.id == item.id)
        .map(Waiting::command);
    let orphan = snapshot
        .orphans
        .iter()
        .find(|orphan| orphan.mission.id.to_string() == item.id);
    let command =
        command.or_else(|| orphan.map(|mission| format!("minifactory run {}", mission.mission.id)));
    let note = orphan.map(orphan_note);
    let Some(mission) = item.mission.as_deref() else {
        return Some(Panel {
            id: item.label.clone(),
            title: item.title.clone(),
            state: item.state,
            facts: Vec::new(),
            note,
            command,
            milestones: Vec::new(),
            sessions: Vec::new(),
            live: None,
        });
    };
    let store = Store::discover(&snapshot.repository).ok()?;
    let id: MissionId = mission.parse().ok()?;
    let read = store.read_board(id).ok()?;
    let board = read.board();
    let head = board.mission();
    let mut facts = vec![format!("round {}", head.round)];
    if head.merge_rounds > 0 {
        facts.push(format!("merge round {}", head.merge_rounds));
    }
    facts.extend(head.mission.lane.map(|lane| lane.to_string()));
    facts.extend(
        head.mission
            .difficulty
            .map(|difficulty| difficulty.to_string()),
    );
    facts.extend(head.mission.model.as_ref().map(ToString::to_string));
    let at = now.as_unix_seconds();
    let sessions = crate::run::sessions(&store).unwrap_or_default();
    let rows = sessions
        .iter()
        .filter(|session| session.mission == id)
        .map(|session| {
            let state = session.state(now);
            let ended = session.end.map_or(at, |end| end.at().as_unix_seconds());
            PanelSession {
                id: session.id.to_string(),
                role: session.role.to_string(),
                state: state.as_str(),
                how: how_text(session, state),
                span: span(ended.saturating_sub(session.started_at.as_unix_seconds())),
            }
        })
        .collect();
    let live = snapshot
        .running
        .iter()
        .filter(|session| session.mission == id)
        .max_by_key(|session| (session.started_at, session.id))
        .map(|session| Live {
            session: session.id.to_string(),
            role: session.role.to_string(),
            lines: crate::logs::last_lines(&store, session.id, LIVE_READ)
                .iter()
                .map(|line| flat_line(line))
                .collect(),
        });
    Some(Panel {
        id: mission.to_owned(),
        title: head.mission.title.clone(),
        state: head.state.as_str(),
        facts,
        note,
        command,
        milestones: board
            .milestones()
            .iter()
            .map(|milestone| PanelMilestone {
                id: milestone.milestone.id.to_string(),
                title: milestone.milestone.title.clone(),
                state: milestone.state.name(),
            })
            .collect(),
        sessions: rows,
        live,
    })
}

#[cfg(test)]
mod merge_round_tests {
    use minifactory_model::{Mission, MissionId, MissionSnapshot};

    use super::mission_text;

    fn snapshot(merge_rounds: u8) -> MissionSnapshot {
        MissionSnapshot {
            merge_rounds,
            ..MissionSnapshot::new(Mission::new(MissionId::new(1), "Title"))
        }
    }

    /// MIS-0064: the view's row says `merge round n` where the round is shown, only when
    /// the mission had one.
    #[test]
    fn a_row_says_merge_round_only_when_the_mission_had_one() {
        assert!(!mission_text(&snapshot(0)).contains("merge round"));
        let text = mission_text(&snapshot(2));
        assert!(text.contains("round 0 merge round 2"), "{text}");
    }
}
