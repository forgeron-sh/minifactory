//! The screen as data: a reading of the store into the sections a mission is placed in,
//! the selection among their items, and the text to draw. No terminal here, so it is
//! tested without one.

use crate::state::Store;
use minifactory_model::{
    Ending, MissionId, MissionSnapshot, MissionState, Question, QuestionId, Session, SessionEnd,
    SessionState, Timestamp,
};

use crate::failure::Failure;
use crate::run::{Turn, turn};
use crate::status::Waiting;
#[cfg(test)]
use crate::time::utc;

/// How many finished missions the last section lists (DEC-0027).
const DONE_SHOWN: usize = 10;

/// The sections a mission is placed in (`place`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Running,
    Waiting,
    Queued,
    Done,
}

impl Section {
    #[cfg(test)]
    pub const ALL: [Self; 4] = [Self::Waiting, Self::Running, Self::Queued, Self::Done];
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
    pub read_at: Timestamp,
    /// Every session, in identifier order.
    pub sessions: Vec<Session>,
    /// Sessions in state `running` or `stale`, in identifier order.
    pub running: Vec<Session>,
    pub waiting: Vec<Waiting>,
    /// What the agent proposed for each open question waiting, by question identifier.
    pub proposals: std::collections::BTreeMap<String, Vec<String>>,
    /// The open question each session asked, by session identifier: what a session that
    /// ended `waiting` waits on. The oldest when it asked several.
    pub asked_by: std::collections::BTreeMap<String, String>,
    /// How many milestones are done and how many a mission has, by mission identifier, for
    /// the missions that are not closed.
    pub milestones: std::collections::BTreeMap<String, (usize, usize)>,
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
    /// The section [`place`] gives each mission, by identifier: the one answer the rows and
    /// the counts of the three screens are taken from.
    pub places: std::collections::BTreeMap<String, Section>,
    /// How many missions are `done` or `abandoned` and placed under DONE, whatever the
    /// section lists of them.
    pub done_total: usize,
    /// How many of them are `abandoned`: `done_total` less these are the `done` ones.
    pub abandoned_total: usize,
    /// The runs of the changes of the missions, newest first, as the server recorded them.
    pub runs: Vec<minifactory_model::RunRecord>,
    /// The records the ledger pages list.
    pub ledger: super::ledger::Ledger,
    /// How the project is set up, for the Project page and the warning line. Read apart
    /// from the rest, with the place of `agent.toml` that only the view knows: `status` and
    /// `view --all` read the snapshot without it.
    pub project: Option<super::project::Project>,
    /// The factory's Settings, none when the server could not be asked.
    pub settings: Option<minifactory_model::Settings>,
    /// The pools runners have offered the project, with their busy slots; none when the
    /// server could not be asked.
    pub pools: Vec<minifactory_protocol::PoolBusy>,
}

/// What decides the section of a mission.
#[derive(Debug, Clone, Copy)]
pub struct Facts {
    pub state: MissionState,
    /// A session of the mission is `running` or `stale`.
    pub live_session: bool,
    /// An open question is asked on the mission.
    pub open_question: bool,
    /// The queue of `orchestrate` takes it: a ready mission, or a done one whose merge is
    /// still to do.
    pub queue_takes: bool,
}

/// The one section of a mission, the first that applies (NB-0214): Needs you for a mission
/// that waits on the human, on a question, or whose agent ended mid-way; RUNNING for one at
/// work or with a live session; QUEUED for what the queue takes; DONE for the rest. A live
/// session does not make a `done` or `abandoned` mission run.
pub const fn place(facts: Facts) -> Section {
    let Facts {
        state,
        live_session,
        open_question,
        queue_takes,
    } = facts;
    if open_question {
        return Section::Waiting;
    }
    match state {
        MissionState::Draft | MissionState::Problem | MissionState::Held => Section::Waiting,
        // `running` says an agent is at work: with no session it ended mid-way.
        MissionState::Running if !live_session => Section::Waiting,
        MissionState::Running
        | MissionState::Checks
        | MissionState::Review
        | MissionState::Human => Section::Running,
        MissionState::Ready if live_session => Section::Running,
        MissionState::Ready => Section::Queued,
        MissionState::Done | MissionState::Abandoned if queue_takes => Section::Queued,
        MissionState::Done | MissionState::Abandoned => Section::Done,
    }
}

#[cfg(test)]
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

/// Reads the sections a mission is placed in from `store` at the clock `now`. Each one is
/// read as the command it mirrors reads it, so the view never disagrees with `status`, with
/// the queue of `orchestrate` or with `list sessions`.
pub fn read(store: &Store, now: Timestamp) -> Result<Snapshot, Failure> {
    let sessions = crate::run::sessions(store)
        .map_err(|err| Failure::store("cannot read the sessions", &err))?;
    let running: Vec<Session> = sessions
        .iter()
        .filter(|session| match session.state(now) {
            SessionState::Running | SessionState::Stale => true,
            SessionState::Ended | SessionState::Lost => false,
        })
        .cloned()
        .collect();
    let gathered = crate::status::gather(store)?;
    let (waiting, strays) = (gathered.found, gathered.strays);
    let (proposals, asked_by) = proposals_of(store, &waiting)?;
    let questions = crate::orchestrate::questions_of(store);
    let queue =
        crate::orchestrate::queue_of(store, &questions).map_err(|err| Failure::from_error(&err))?;
    let (missions, finished) = missions_and_finished(store)?;
    let asked: std::collections::BTreeSet<String> = waiting
        .iter()
        .filter(|item| !item.non_blocking)
        .filter_map(|item| item.mission.map(|mission| mission.to_string()))
        .collect();
    let places: std::collections::BTreeMap<String, Section> = missions
        .iter()
        .map(|(id, mission)| {
            let section = place(Facts {
                state: mission.state,
                live_session: running.iter().any(|session| {
                    session
                        .mission
                        .is_some_and(|mission| mission.to_string() == *id)
                }),
                open_question: asked.contains(id),
                queue_takes: queue.contains(&mission.mission.id),
            });
            (id.clone(), section)
        })
        .collect();
    let placed = |id: MissionId, section: Section| places.get(&id.to_string()) == Some(&section);
    let mut queued = Vec::new();
    for id in queue {
        if placed(id, Section::Queued)
            && let Some(entry) = store
                .read::<MissionSnapshot>(id)
                .map_err(|err| Failure::store("cannot read the queued missions", &err))?
        {
            queued.push(entry.snapshot);
        }
    }
    let milestones = milestone_counts(store, &missions)?;
    let orphans = orphans_of(&missions, &running, &waiting);
    let unattended = unattended_of(&missions, &running, &places);
    let mut done: Vec<Finished> = finished
        .into_iter()
        .filter(|finished| placed(finished.snapshot.mission.id, Section::Done))
        .collect();
    done.sort_by_key(|finished| std::cmp::Reverse((finished.at, finished.snapshot.mission.id)));
    let done_total = done.len();
    let abandoned_total = done
        .iter()
        .filter(|finished| finished.snapshot.state == MissionState::Abandoned)
        .count();
    done.truncate(DONE_SHOWN);
    let runs = super::checks::read(store, &missions);
    Ok(Snapshot {
        repository: store
            .workdir()
            .unwrap_or_else(|| store.common_dir())
            .to_path_buf(),
        repo: repo_name(store),
        read_at: now,
        sessions,
        running,
        waiting,
        proposals,
        asked_by,
        milestones,
        strays,
        queued,
        done,
        orphans,
        unattended,
        missions,
        places,
        done_total,
        abandoned_total,
        runs,
        ledger: super::ledger::read(store)?,
        project: None,
        settings: store
            .client()
            .and_then(|client| client.settings().map_err(Into::into))
            .ok()
            .map(|read| read.settings),
        pools: store
            .client()
            .and_then(|client| client.machines().map_err(Into::into))
            .unwrap_or_default(),
    })
}

/// The missions placed under RUNNING that have no live session: between two sessions of a
/// `run`. They are shown under RUNNING and never queued (NB-0194, NB-0202).
fn unattended_of(
    missions: &std::collections::BTreeMap<String, MissionSnapshot>,
    running: &[Session],
    places: &std::collections::BTreeMap<String, Section>,
) -> Vec<MissionSnapshot> {
    missions
        .iter()
        .filter(|(id, _)| {
            places.get(*id) == Some(&Section::Running)
                && !running.iter().any(|session| {
                    session
                        .mission
                        .is_some_and(|mission| mission.to_string() == **id)
                })
        })
        .map(|(_, mission)| mission.clone())
        .collect()
}

impl Snapshot {
    /// How many missions [`place`] puts under RUNNING. What `status`, `view` and
    /// `view --all` count as running.
    pub fn running_count(&self) -> usize {
        self.places
            .values()
            .filter(|section| **section == Section::Running)
            .count()
    }

    /// The command that settles the record `id`, when `status` prints a `next` line for it.
    pub fn next_command(&self, id: &str) -> Option<String> {
        crate::status::next_command(&self.waiting, &self.orphans, id)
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
                && !running.iter().any(|session| {
                    session
                        .mission
                        .is_some_and(|mission| mission.to_string() == **id)
                })
                && !waiting.iter().any(|item| {
                    !item.non_blocking
                        && item.mission.is_some_and(|asked| asked.to_string() == **id)
                })
        })
        .map(|(_, mission)| mission.clone())
        .collect()
}

/// What an orphan says in place of a title: the role whose session ended.
pub(crate) fn orphan_note(mission: &MissionSnapshot) -> String {
    let role = match turn(mission) {
        Turn::Agent(role) => role.to_string(),
        Turn::Milestones => "coder".to_owned(),
        // A running mission has an agent's turn; any other answer is the general word.
        Turn::Human | Turn::Held | Turn::Closed => "agent".to_owned(),
    };
    format!("{role} ended mid-way")
}

/// What the open questions in `waiting` give: the answers each proposed, by question, and
/// the question each session asked, by session.
type Asked = (
    std::collections::BTreeMap<String, Vec<String>>,
    std::collections::BTreeMap<String, String>,
);

/// The answers proposed for the open questions in `waiting`, and the question each
/// session asked.
fn proposals_of(store: &Store, waiting: &[Waiting]) -> Result<Asked, Failure> {
    let mut proposals = std::collections::BTreeMap::new();
    let mut asked_by = std::collections::BTreeMap::new();
    for item in waiting {
        let Ok(id) = item.row.id.parse::<QuestionId>() else {
            continue;
        };
        if let Some(entry) = store
            .read::<Question>(id)
            .map_err(|err| Failure::store("cannot read the questions", &err))?
        {
            if let Some(session) = entry.snapshot.session {
                asked_by
                    .entry(session.to_string())
                    .or_insert_with(|| item.row.id.clone());
            }
            proposals.insert(item.row.id.clone(), entry.snapshot.options);
        }
    }
    Ok((proposals, asked_by))
}

/// The milestones done and the milestones of each mission that is not `done` or
/// `abandoned`: the card of a closed mission does not show them.
fn milestone_counts(
    store: &Store,
    missions: &std::collections::BTreeMap<String, MissionSnapshot>,
) -> Result<std::collections::BTreeMap<String, (usize, usize)>, Failure> {
    let mut counts = std::collections::BTreeMap::new();
    for (id, mission) in missions {
        match mission.state {
            MissionState::Done | MissionState::Abandoned => continue,
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Problem
            | MissionState::Held => {}
        }
        let mut done = 0;
        for milestone in &mission.mission.milestones {
            if let Some(entry) = store
                .read::<minifactory_model::MilestoneSnapshot>(*milestone)
                .map_err(|err| Failure::store("cannot read the milestones", &err))?
                && matches!(
                    entry.snapshot.state,
                    minifactory_model::MilestoneState::Done { .. }
                )
            {
                done += 1;
            }
        }
        counts.insert(id.clone(), (done, mission.mission.milestones.len()));
    }
    Ok(counts)
}

/// Every mission by identifier, and every one `done` or `abandoned` with the time of its
/// last event.
fn missions_and_finished(
    store: &Store,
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
            MissionState::Done | MissionState::Abandoned => {
                let at = store
                    .written_at::<MissionSnapshot>(id, entry.head)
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
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human
            | MissionState::Problem
            | MissionState::Held => {}
        }
    }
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

/// A duration as a few characters: `45s`, `3m05s`, `2h00m`.
pub(crate) fn span(seconds: u64) -> String {
    let (hours, minutes, rest) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    if hours > 0 {
        format!("{hours}h{minutes:02}m")
    } else if minutes > 0 {
        format!("{minutes}m{rest:02}s")
    } else {
        format!("{rest}s")
    }
}

#[cfg(test)]
fn running_text(session: &Session, now: Timestamp) -> String {
    let at = now.as_unix_seconds();
    format!(
        "{}  {}  {:<9} {:<12} {:<7} age {}  heartbeat {} ago",
        session.id,
        crate::shown::mission_word(session.mission),
        session.role,
        session.host,
        session.state(now),
        span(at.saturating_sub(session.started_at.as_unix_seconds())),
        span(at.saturating_sub(session.last_heartbeat.as_unix_seconds())),
    )
}

#[cfg(test)]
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

#[cfg(test)]
/// Whose turn it is, for the right column: the role, `you` or `closed`.
fn turn_short(snapshot: &MissionSnapshot) -> String {
    match turn(snapshot) {
        Turn::Agent(role) => role.to_string(),
        Turn::Milestones => "coder".to_owned(),
        Turn::Human | Turn::Held => "you".to_owned(),
        Turn::Closed => "closed".to_owned(),
    }
}

#[cfg(test)]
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

#[cfg(test)]
/// The rows of `section` at the clock `now`.
pub fn items(snapshot: &Snapshot, section: Section, now: Timestamp) -> Vec<Item> {
    let at = now.as_unix_seconds();
    match section {
        Section::Running => snapshot
            .running
            .iter()
            // A session of a mission placed elsewhere (a leftover of a done mission, or a
            // mission that waits on a question) is not a row here.
            .filter(|session| {
                session
                    .mission
                    .and_then(|mission| snapshot.places.get(&mission.to_string()))
                    == Some(&Section::Running)
            })
            .map(|session| {
                let mission = session
                    .mission
                    .map(|mission| mission.to_string())
                    .unwrap_or_default();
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
                    "{}  {:<9} {}  {}  {}",
                    mission.mission.id,
                    mission.state,
                    orphan_note(mission),
                    mission.mission.title,
                    snapshot
                        .next_command(&mission.mission.id.to_string())
                        .unwrap_or_default()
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
        Section::Done => snapshot.done_total,
        Section::Waiting => waiting_count(snapshot),
        Section::Queued => length(snapshot, section),
    }
}

/// How many missions Needs you holds, each once however many rows it has (a question, a
/// held row, an orphan row), plus each item that waits on the human and belongs to no
/// mission: a proposed decision counts as one. The one answer of `status`, `view` and
/// `view --all` (NB-0214).
pub(crate) fn waiting_missions(waiting: &[Waiting], orphans: &[MissionSnapshot]) -> usize {
    let mut missions = std::collections::BTreeSet::new();
    let mut without = 0;
    for item in waiting {
        // The mission a blocking question is asked on, or the mission the item is. A
        // question that blocks nothing counts once on its own, as a proposed decision.
        let mission = item
            .mission
            .filter(|_| !item.non_blocking)
            .map(|mission| mission.to_string())
            .or_else(|| item.row.id.starts_with("MIS-").then(|| item.row.id.clone()));
        match mission {
            Some(mission) => {
                missions.insert(mission);
            }
            None => without += 1,
        }
    }
    missions.extend(orphans.iter().map(|orphan| orphan.mission.id.to_string()));
    missions.len() + without
}

fn waiting_count(snapshot: &Snapshot) -> usize {
    waiting_missions(&snapshot.waiting, &snapshot.orphans)
}

fn length(snapshot: &Snapshot, section: Section) -> usize {
    match section {
        Section::Running => {
            snapshot
                .running
                .iter()
                .filter(|session| {
                    session
                        .mission
                        .and_then(|mission| snapshot.places.get(&mission.to_string()))
                        == Some(&Section::Running)
                })
                .count()
                + snapshot.unattended.len()
        }
        Section::Waiting => snapshot.waiting.len() + snapshot.orphans.len(),
        Section::Queued => snapshot.queued.len(),
        Section::Done => snapshot.done.len(),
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
        .filter(|session| {
            session.id.to_string() == id
                || session
                    .mission
                    .is_some_and(|mission| mission.to_string() == id)
        })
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
            format!(
                "{}{}{block}",
                output.text(),
                recommendation_line(snapshot, id)
            )
        }
        Err(err) => format!("{}\n", Failure::from_error(&err)),
    }
}

/// The line a ticket's page adds when the triage agent recommended on it: what, by whom,
/// and what the policy of the gate does with it. Empty for any other record.
fn recommendation_line(snapshot: &Snapshot, id: &str) -> String {
    let Some(recommendation) = snapshot
        .ledger
        .tickets
        .iter()
        .find(|ticket| ticket.id.to_string() == id)
        .and_then(|ticket| ticket.recommendation.as_ref())
    else {
        return String::new();
    };
    let gate = minifactory_model::Gate::TriageTicket;
    let policy = snapshot
        .settings
        .as_ref()
        .map_or_else(|| gate.default_policy(), |settings| settings.policy(gate));
    format!(
        "recommended {}\n",
        crate::ticket::recommendation_line(recommendation, policy, snapshot.read_at)
    )
}

/// How a session ended, in a few words.
pub(crate) fn how_text(session: &Session, state: SessionState) -> String {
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
