//! MIS-0038 milestone 1: the screen model, on a store made in a temporary repository.

use std::num::NonZeroU32;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;

use crate::state::Store;
use minifactory_model::{
    Declaration, Ending, Milestone, MilestoneEvent, MilestoneId, MilestoneSnapshot, Mission,
    MissionId, MissionSnapshot, Question, QuestionId, Role, Session, SessionEvent, SessionId,
    Timestamp,
};
use minifactory_store::Record;
use serde_json::Value;

use super::look::Look;
use super::model::{Section, Snapshot, count, detail, items, read};
use super::ticket::{Body, Ticket};

/// `status`, `board` and `show` open the repository of the current directory: tests that
/// use them take turns, each in its own repository.
static CWD: Mutex<()> = Mutex::new(());

/// Puts the process directory back when dropped, so a panic in a closure does too (NB-0138).
struct Back(std::path::PathBuf);

impl Drop for Back {
    fn drop(&mut self) {
        // A directory that is gone cannot be put back; the next `here` says so.
        std::env::set_current_dir(&self.0).ok();
    }
}

pub struct Fixture {
    _dir: tempfile::TempDir,
    pub(crate) served: crate::support::Served,
    pub store: Store,
    pub now: Timestamp,
}

fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

impl Fixture {
    pub fn empty() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        git(dir.path(), &["init", "-q"]);
        let served = crate::support::Served::start("demo");
        let store = served.connect(dir.path(), "demo");
        Self {
            _dir: dir,
            served,
            store,
            now: crate::write::now(),
        }
    }

    pub fn path(&self) -> &Path {
        self._dir.path()
    }

    /// A draft mission with `milestones` milestones.
    pub fn mission(&self, title: &str, milestones: u32) -> (MissionId, Vec<MilestoneId>) {
        let id = self
            .store
            .allocate::<MissionId>(crate::drive::role_of(crate::actor::Actor::Human))
            .expect("id");
        let ids: Vec<MilestoneId> = (0..milestones)
            .map(|_| {
                self.store
                    .allocate::<MilestoneId>(crate::drive::role_of(crate::actor::Actor::Human))
                    .expect("id")
            })
            .collect();
        let mut definition = Mission::new(id, title).with_body("## Objective\n\nShow it.\n");
        definition.milestones.clone_from(&ids);
        self.store
            .append::<MissionSnapshot>(
                id,
                None,
                &Record::Created(definition),
                crate::drive::role_of(crate::actor::Actor::Human),
            )
            .expect("mission");
        for (index, milestone) in ids.iter().enumerate() {
            let position = NonZeroU32::new(u32::try_from(index).expect("small") + 1).expect("one");
            self.store
                .append::<MilestoneSnapshot>(
                    *milestone,
                    None,
                    &Record::Created(
                        Milestone::new(*milestone, id, position, "a milestone")
                            .with_body("## Objective\n\nDo it.\n"),
                    ),
                    crate::drive::role_of(crate::actor::Actor::Human),
                )
                .expect("milestone");
        }
        (id, ids)
    }

    /// A draft mission with the globs `touches` and the decisions `decided`, which the
    /// ledger may not hold.
    pub fn mission_scoped(&self, title: &str, touches: &[&str], decided: &[&str]) -> MissionId {
        let human = crate::drive::role_of(crate::actor::Actor::Human);
        let id = self.store.allocate::<MissionId>(human).expect("id");
        let mut definition = Mission::new(id, title).with_body("Scoped.\n");
        definition.touches = touches.iter().map(|glob| (*glob).to_owned()).collect();
        definition.decided = decided
            .iter()
            .map(|decision| decision.parse().expect("a decision id"))
            .collect();
        self.store
            .append::<MissionSnapshot>(id, None, &Record::Created(definition), human)
            .expect("mission");
        id
    }

    /// A session of `role` on `mission` that recorded a fix `round`, an `agent` session and
    /// the agent session it `resumed`.
    pub fn session_detailed(
        &self,
        mission: MissionId,
        role: Role,
        started: u64,
        (agent, resumed, round): (Option<&str>, Option<&str>, Option<u8>),
    ) -> SessionId {
        let human = crate::drive::role_of(crate::actor::Actor::Human);
        let id = self.store.allocate::<SessionId>(human).expect("id");
        let mut definition =
            Session::start(id, mission, role, "laptop", at(started), 300).expect("start");
        definition.agent_session = agent.map(|text| text.parse().expect("a UUID"));
        definition.resumed = resumed.map(|text| text.parse().expect("a UUID"));
        definition.round = round;
        self.store
            .append::<Session>(id, None, &Record::Created(definition), human)
            .expect("session");
        id
    }

    /// The drive of `session`, written by its role, holding `files` (path, text) in one save.
    pub fn session_drive(
        &self,
        session: SessionId,
        files: &[(&str, &str)],
    ) -> minifactory_model::DriveId {
        let human = crate::drive::role_of(crate::actor::Actor::Human);
        let id = self
            .store
            .allocate::<minifactory_model::DriveId>(human)
            .expect("id");
        self.store
            .append::<minifactory_model::Drive>(
                id,
                None,
                &Record::Created(minifactory_model::Drive::for_session(
                    id,
                    "a session drive",
                    session,
                    Role::Coder,
                )),
                human,
            )
            .expect("drive");
        if !files.is_empty() {
            let folder = tempfile::tempdir().expect("folder");
            for (path, text) in files {
                std::fs::write(folder.path().join(path), text).expect("file");
            }
            self.store
                .save_drive(id, folder.path(), Role::Coder, None, "a save")
                .expect("saved");
        }
        id
    }

    /// A draft initiative gathering the records `links` name, in that order; the store need
    /// not hold them.
    pub fn initiative_gathering(
        &self,
        title: &str,
        links: &[&str],
    ) -> minifactory_model::InitiativeId {
        use minifactory_model::{Initiative, InitiativeId};
        let human = crate::drive::role_of(crate::actor::Actor::Human);
        let id = self.store.allocate::<InitiativeId>(human).expect("id");
        let definition = Initiative::new(id, title, "A goal.")
            .expect("initiative")
            .with_links(
                links
                    .iter()
                    .map(|link| link.parse().expect("an entity id"))
                    .collect(),
            )
            .expect("links");
        self.store
            .append::<Initiative>(id, None, &Record::Created(definition), human)
            .expect("created");
        id
    }

    /// A question asked on `mission` by `session` that holds `links`, written by the rule
    /// `rule` when there is one.
    pub fn question_linked(
        &self,
        mission: MissionId,
        session: SessionId,
        text: &str,
        links: Vec<minifactory_model::note::NoteLink>,
        rule: Option<&str>,
    ) -> QuestionId {
        let human = crate::drive::role_of(crate::actor::Actor::Human);
        let id = self.store.allocate::<QuestionId>(human).expect("id");
        let mut question = Question::write(
            id,
            minifactory_model::note::NoteAuthor {
                role: Role::Coder,
                session: Some(session),
            },
            Some(minifactory_model::note::SessionPlace {
                mission,
                initiative: None,
            }),
            minifactory_model::note::NoteScope::Mission(mission),
            false,
            links,
            text,
            Vec::new(),
            at(self.now.as_unix_seconds() - 5),
        )
        .expect("question");
        question.rule = rule.map(|name| {
            minifactory_model::rule::RuleName::try_from(name.to_owned()).expect("a rule name")
        });
        self.store
            .append::<Question>(id, None, &Record::Created(question), human)
            .expect("asked");
        self.declined(id);
        id
    }

    /// A branch for `mission` with nothing the base lacks: its merge is done.
    pub fn merge_branch(&self, mission: MissionId) {
        git(
            self.path(),
            &[
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.com",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "base",
            ],
        );
        git(self.path(), &["branch", &format!("minifactory/{mission}")]);
    }

    /// The opposite of [`Self::merge_branch`]: the merge is to do again.
    pub fn unmerge(&self, mission: MissionId) {
        git(
            self.path(),
            &["branch", "-q", "-D", &format!("minifactory/{mission}")],
        );
    }

    pub fn declare(&self, mission: MissionId, declarations: Vec<Declaration>) {
        for declaration in declarations {
            let read = self.store.read_board(mission).expect("board");
            let group = read.board().decide(&declaration).expect("decided");
            self.store
                .write_group(
                    &read,
                    &group,
                    crate::drive::role_of(crate::actor::Actor::Human),
                )
                .expect("written");
        }
    }

    /// Validated, then every milestone carried to review.
    pub fn to_review(&self, mission: MissionId, milestones: &[MilestoneId]) {
        let mut declarations = vec![Declaration::Validate];
        for milestone in milestones {
            let milestone = *milestone;
            declarations.extend([
                Declaration::Milestone(MilestoneEvent::Started { milestone }),
                Declaration::Milestone(MilestoneEvent::TestsWritten {
                    milestone,
                    tests: "aa".parse().expect("hash"),
                }),
                Declaration::Milestone(MilestoneEvent::ImplementationDone {
                    milestone,
                    tree: "bb".parse().expect("hash"),
                }),
                Declaration::Milestone(MilestoneEvent::Done {
                    milestone,
                    at: at(10),
                }),
            ]);
        }
        self.declare(mission, declarations);
    }

    pub fn done_mission(&self, title: &str) -> MissionId {
        let (id, milestones) = self.mission(title, 1);
        self.to_review(id, &milestones);
        self.declare(id, vec![Declaration::Valid]);
        id
    }

    /// A session of `role` on `mission` started at `started`, then `events`.
    pub fn session(
        &self,
        mission: MissionId,
        role: Role,
        host: &str,
        started: u64,
        events: &[SessionEvent],
    ) -> SessionId {
        let id = self
            .store
            .allocate::<SessionId>(crate::drive::role_of(crate::actor::Actor::Human))
            .expect("id");
        let definition = Session::start(id, mission, role, host, at(started), 300).expect("start");
        let mut head = self
            .store
            .append::<Session>(
                id,
                None,
                &Record::Created(definition),
                crate::drive::role_of(crate::actor::Actor::Human),
            )
            .expect("session");
        for event in events {
            head = self
                .store
                .append::<Session>(
                    id,
                    Some(head),
                    &Record::Event(event.clone()),
                    crate::drive::role_of(crate::actor::Actor::Human),
                )
                .expect("event");
        }
        id
    }

    /// The steward's session, bound to the project, started at `started`, then `events`.
    pub fn steward_session(&self, started: u64, events: &[SessionEvent]) -> SessionId {
        let human = crate::drive::role_of(crate::actor::Actor::Human);
        let id = self.store.allocate::<SessionId>(human).expect("id");
        let definition = Session::for_steward(id, "laptop", at(started), 300).expect("start");
        let mut head = self
            .store
            .append::<Session>(id, None, &Record::Created(definition), human)
            .expect("session");
        for event in events {
            head = self
                .store
                .append::<Session>(id, Some(head), &Record::Event(event.clone()), human)
                .expect("event");
        }
        id
    }

    /// An initiative, created draft, then moved by `events`.
    pub fn initiative(
        &self,
        title: &str,
        events: Vec<minifactory_model::InitiativeEvent>,
    ) -> minifactory_model::InitiativeId {
        use minifactory_model::{Initiative, InitiativeId};
        let human = crate::drive::role_of(crate::actor::Actor::Human);
        let id = self.store.allocate::<InitiativeId>(human).expect("id");
        let mut head = self
            .store
            .append::<Initiative>(
                id,
                None,
                &Record::Created(Initiative::new(id, title, "A goal.").expect("initiative")),
                human,
            )
            .expect("created");
        for event in events {
            head = self
                .store
                .append::<Initiative>(id, Some(head), &Record::Event(event), human)
                .expect("event");
        }
        id
    }

    /// The author passed the question on, so it reaches the Inbox (DEC-0066).
    fn declined(&self, id: QuestionId) {
        let entry = self
            .store
            .read::<Question>(id)
            .expect("read")
            .expect("the question");
        self.store
            .append::<Question>(
                id,
                Some(entry.head),
                &Record::Event(minifactory_model::QuestionEvent::Declined {
                    at: at(self.now.as_unix_seconds() - 4),
                    reason: "no record covers it".to_owned(),
                }),
                Role::Author,
            )
            .expect("declined");
    }

    pub fn ask(&self, mission: MissionId, session: SessionId, text: &str) -> QuestionId {
        let id = self
            .store
            .allocate::<QuestionId>(crate::drive::role_of(crate::actor::Actor::Human))
            .expect("id");
        let question = Question::ask(
            id,
            mission,
            session,
            Role::Coder,
            text,
            vec!["yes".to_owned(), "no".to_owned()],
            at(self.now.as_unix_seconds() - 5),
        )
        .expect("question");
        self.store
            .append::<Question>(
                id,
                None,
                &Record::Created(question),
                crate::drive::role_of(crate::actor::Actor::Human),
            )
            .expect("asked");
        self.declined(id);
        id
    }

    /// A question that blocks nothing, asked by `session` at its coder's mission.
    pub fn ask_free(&self, mission: MissionId, session: SessionId, text: &str) -> QuestionId {
        let id = self
            .store
            .allocate::<QuestionId>(crate::drive::role_of(crate::actor::Actor::Human))
            .expect("id");
        let question = Question::write(
            id,
            minifactory_model::note::NoteAuthor {
                role: Role::Coder,
                session: Some(session),
            },
            Some(minifactory_model::note::SessionPlace {
                mission,
                initiative: None,
            }),
            minifactory_model::note::NoteScope::Mission(mission),
            false,
            Vec::new(),
            text,
            Vec::new(),
            at(self.now.as_unix_seconds() - 5),
        )
        .expect("question");
        self.store
            .append::<Question>(
                id,
                None,
                &Record::Created(question),
                crate::drive::role_of(crate::actor::Actor::Human),
            )
            .expect("asked");
        self.declined(id);
        id
    }

    /// Runs `f` with the current directory in this repository, as the commands see it.
    pub fn here<T>(&self, f: impl FnOnce() -> T) -> T {
        let _turn = CWD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _back = Back(std::env::current_dir().expect("cwd"));
        std::env::set_current_dir(self.path()).expect("cd");
        f()
    }
}

/// The store of review 1 of MIS-0065: MIS-0001 in review with a live session; MIS-0002
/// ready; MIS-0003 in review with no session; MIS-0004 running with two live sessions;
/// MIS-0005 done with its merge to do; MIS-0006 running with no session and no question.
/// Three missions are at work, two are queued, and nothing is under DONE.
pub fn each_once() -> Fixture {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    let live = [SessionEvent::Heartbeat { at: at(now - 5) }];
    let (first, milestones) = f.mission("Reviewing", 1);
    f.to_review(first, &milestones);
    f.session(first, Role::Reviewer, "laptop", now - 60, &live);
    let (second, _) = f.mission("Next", 1);
    f.declare(second, vec![Declaration::Validate]);
    let (third, milestones) = f.mission("Between sessions", 1);
    f.to_review(third, &milestones);
    let (fourth, milestones) = f.mission("Two sessions", 1);
    f.declare(
        fourth,
        vec![
            Declaration::Validate,
            Declaration::Milestone(MilestoneEvent::Started {
                milestone: milestones[0],
            }),
        ],
    );
    f.session(fourth, Role::Coder, "laptop", now - 60, &live);
    f.session(fourth, Role::Coder, "desk", now - 50, &live);
    f.done_mission("Merge to do");
    let (sixth, milestones) = f.mission("Ended mid-way", 1);
    f.declare(
        sixth,
        vec![
            Declaration::Validate,
            Declaration::Milestone(MilestoneEvent::Started {
                milestone: milestones[0],
            }),
        ],
    );
    f
}

/// MIS-0001 ready with a running coder session; MIS-0002 in review with a stale reviewer;
/// MIS-0003 held, with an open question; MIS-0004 done; MIS-0005 a draft. SES-0003 ended.
///
/// The queue takes MIS-0001 and MIS-0002, which run, and MIS-0006.
pub fn seeded() -> Fixture {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    let (first, _) = f.mission("Running one", 1);
    f.declare(first, vec![Declaration::Validate]);
    let (second, milestones) = f.mission("In review", 1);
    f.to_review(second, &milestones);
    let (third, _) = f.mission("Held one", 1);
    f.declare(
        third,
        vec![
            Declaration::Validate,
            Declaration::Hold {
                reason: "reviewer stopped".to_owned(),
                next: "minifactory show MIS-0003".to_owned(),
            },
        ],
    );
    // Merged, so it is under DONE and not queued for its merge.
    let done = f.done_mission("Done one");
    f.merge_branch(done);
    f.mission("Draft one", 1);
    let (ready, _) = f.mission("Ready one", 1);
    f.declare(ready, vec![Declaration::Validate]);
    let running = f.session(
        first,
        Role::Coder,
        "laptop",
        now - 120,
        &[SessionEvent::Heartbeat { at: at(now - 30) }],
    );
    f.session(second, Role::Reviewer, "ci-runner", now - 7200, &[]);
    f.session(
        second,
        Role::Fixer,
        "desk",
        now - 600,
        &[SessionEvent::Ended {
            at: at(now - 500),
            how: Ending::Exited { code: 0 },
        }],
    );
    // On a held mission, which has no session of its own: a question puts a mission under
    // Needs you whatever else it has (NB-0214).
    f.ask(third, running, "Which parser?");
    f
}

fn ids(items: &[super::model::Item]) -> Vec<&str> {
    items.iter().map(|item| item.id.as_str()).collect()
}

fn read_seeded(f: &Fixture) -> Snapshot {
    read(&f.store, f.now).expect("reads")
}

#[test]
fn running_lists_the_running_and_the_stale_session_and_not_the_ended_one() {
    let f = seeded();
    let snapshot = read_seeded(&f);
    let rows = items(&snapshot, Section::Running, f.now);
    assert_eq!(ids(&rows), ["SES-0001", "SES-0002"]);
    let first = &rows[0].text;
    for word in [
        "MIS-0001",
        "coder",
        "laptop",
        "running",
        "heartbeat 30s ago",
    ] {
        assert!(first.contains(word), "{first}");
    }
    assert!(first.contains("age 2m00s"), "{first}");
    let second = &rows[1].text;
    for word in [
        "MIS-0002",
        "reviewer",
        "ci-runner",
        "stale",
        "heartbeat 2h00m ago",
    ] {
        assert!(second.contains(word), "{second}");
    }
}

#[test]
fn age_and_silence_follow_the_clock_given() {
    let f = seeded();
    let snapshot = read_seeded(&f);
    let later = at(f.now.as_unix_seconds() + 60);
    let rows = items(&snapshot, Section::Running, later);
    assert!(rows[0].text.contains("age 3m00s"), "{}", rows[0].text);
    assert!(
        rows[0].text.contains("heartbeat 1m30s ago"),
        "{}",
        rows[0].text
    );
}

#[test]
fn waiting_is_the_inbox_in_its_order_and_its_words() {
    let f = seeded();
    let snapshot = read_seeded(&f);
    let rows = items(&snapshot, Section::Waiting, f.now);
    let output = crate::status::waiting_output(&f.store, &[]).expect("inbox");
    let json: Value = serde_json::from_str(&output.json_line()).expect("json");
    let expected: Vec<&str> = json["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["id"].as_str().expect("id"))
        .collect();
    // DEC-0083: a draft mission comes before a held one.
    assert_eq!(expected, ["QST-0001", "MIS-0005", "MIS-0003"]);
    assert_eq!(ids(&rows), expected);
    // The inbox of `status` says each item on a `waits` line, in the same order; the
    // view keeps its own words until it takes the human form (next mission).
    let text = output.text();
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("waits "))
        .collect();
    assert_eq!(lines.len(), rows.len());
    for (row, line) in rows.iter().zip(lines) {
        assert!(line.contains(&row.id), "{line}");
    }
}

#[test]
fn queued_is_the_queue_of_orchestrate_in_its_order_with_state_round_and_turn() {
    let f = seeded();
    let snapshot = read_seeded(&f);
    let rows = items(&snapshot, Section::Queued, f.now);
    let questions = crate::orchestrate::questions_of(&f.store);
    let queue = crate::orchestrate::queue_of(&f.store, &questions).expect("queue");
    let expected: Vec<String> = queue.iter().map(ToString::to_string).collect();
    assert_eq!(expected, ["MIS-0001", "MIS-0002", "MIS-0006"]);
    // MIS-0001 and MIS-0002 have a live session: they run, so the view does not queue them
    // although the queue of `orchestrate` holds them (NB-0202).
    assert_eq!(ids(&rows), ["MIS-0006"]);
    assert!(rows[0].text.contains("ready"), "{}", rows[0].text);
}

#[test]
fn a_mission_is_in_one_section_and_counted_once() {
    // MIS-0001 runs with a live session, MIS-0002 is in review with a stale one.
    let f = seeded();
    let snapshot = read_seeded(&f);
    let queued = items(&snapshot, Section::Queued, f.now);
    for row in items(&snapshot, Section::Running, f.now) {
        let mission = row.mission.expect("mission");
        assert!(
            queued.iter().all(|queued| queued.id != mission),
            "{mission} is queued too"
        );
    }
    assert_eq!(snapshot.running_count(), 2);
}

#[test]
fn a_review_mission_with_no_session_is_under_running_not_queued() {
    let f = Fixture::empty();
    let (mission, milestones) = f.mission("Between sessions", 1);
    f.to_review(mission, &milestones);
    let snapshot = read_seeded(&f);
    let running = items(&snapshot, Section::Running, f.now);
    assert_eq!(ids(&running), ["MIS-0001"]);
    assert_eq!(running[0].state, "review");
    assert!(items(&snapshot, Section::Queued, f.now).is_empty());
    assert!(items(&snapshot, Section::Waiting, f.now).is_empty());
    assert_eq!(snapshot.running_count(), 1);
}

#[test]
fn a_ready_mission_is_queued_and_not_running() {
    let f = Fixture::empty();
    let (mission, _) = f.mission("Next", 1);
    f.declare(mission, vec![Declaration::Validate]);
    let snapshot = read_seeded(&f);
    assert_eq!(ids(&items(&snapshot, Section::Queued, f.now)), ["MIS-0001"]);
    assert!(items(&snapshot, Section::Running, f.now).is_empty());
    assert_eq!(snapshot.running_count(), 0);
}

#[test]
fn recently_done_has_the_done_mission_and_at_most_ten_newest_first() {
    let f = seeded();
    let snapshot = read_seeded(&f);
    let rows = items(&snapshot, Section::Done, f.now);
    assert_eq!(ids(&rows), ["MIS-0004"]);
    for n in 0..11 {
        let done = f.done_mission(&format!("Extra {n}"));
        f.merge_branch(done);
    }
    let snapshot = read_seeded(&f);
    let rows = items(&snapshot, Section::Done, f.now);
    assert_eq!(rows.len(), 10);
    // Equal times: the higher number first, so the newest is first.
    assert_eq!(rows[0].id, "MIS-0017");
    let times: Vec<u64> = snapshot
        .done
        .iter()
        .map(|done| done.at.as_unix_seconds())
        .collect();
    assert!(times.windows(2).all(|pair| pair[0] >= pair[1]), "{times:?}");
}

#[test]
fn the_detail_of_a_mission_is_the_text_of_board_and_of_a_question_the_text_of_show() {
    let f = seeded();
    let board = crate::read::board_in(&f.store, "MIS-0001")
        .expect("board")
        .text();
    assert!(board.contains("MIS-0001"), "{board}");
    assert_eq!(f.here(|| detail(&read_seeded(&f), "MIS-0001")), board);
    let show = f.here(|| crate::read::show("QST-0001").expect("show").text());
    assert!(show.contains("Which parser?"), "{show}");
    assert_eq!(f.here(|| detail(&read_seeded(&f), "QST-0001")), show);
}

#[test]
fn here_restores_the_directory_after_a_panic_in_its_closure() {
    let f = Fixture::empty();
    // Read under the turn: a test that is inside `here` has moved the directory.
    let before = {
        let _turn = CWD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        std::env::current_dir().expect("cwd")
    };
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        f.here(|| panic!("boom"));
    }));
    assert!(panicked.is_err());
    assert_eq!(std::env::current_dir().expect("cwd"), before);
    // The turn is given back too: the next use works.
    assert_eq!(f.here(|| 1), 1);
}

/// A repository that is not the fixture's, with its own MIS-0001 and no question.
fn elsewhere() -> Fixture {
    let other = Fixture::empty();
    other.mission("Somebody else's mission", 1);
    other
}

#[test]
fn the_detail_is_read_from_the_repository_of_the_snapshot_not_the_process_directory() {
    let f = seeded();
    let snapshot = read_seeded(&f);
    let board = crate::read::board_in(&f.store, "MIS-0001")
        .expect("board")
        .text();
    let show = f.here(|| crate::read::show("QST-0001").expect("show").text());
    let other = elsewhere();
    let (mission, question) =
        other.here(|| (detail(&snapshot, "MIS-0001"), detail(&snapshot, "QST-0001")));
    assert_eq!(mission, board);
    assert_eq!(question, show);
    assert!(!mission.contains("Somebody else"), "{mission}");
}

#[test]
fn the_screen_opens_and_refreshes_a_detail_from_its_own_repository() {
    use super::app::{Action, App};
    let f = seeded();
    let board = f.here(|| {
        crate::read::board_in(&f.store, "MIS-0006")
            .expect("board")
            .text()
    });
    let other = elsewhere();
    let mut app = App::new(read_seeded(&f)).with_look(Look::still());
    other.here(|| {
        app.handle(Action::Enter);
    });
    let open = app.tickets.last().expect("a ticket is open");
    assert_eq!(open.id.as_str(), "QST-0001");
    // What a ticket of a record with no tab of its own reads is `show`, from the
    // repository of the snapshot, and it is read again with a new reading.
    let milestone = other.here(|| Ticket::open(&read_seeded(&f), "MIL-0001"));
    let milestone = milestone.expect("a milestone has a ticket");
    let shown = f.here(|| crate::read::show("MIL-0001").expect("show").text());
    assert!(matches!(&milestone.body, Body::Text(text) if *text == shown));
    // The ticket of a mission reads its milestones from the same repository.
    // MIS-0006 is the second of the Ready column of the Missions board.
    app.handle(Action::Esc);
    app.press(super::act_tests::k('7'));
    app.handle(Action::Right);
    app.handle(Action::Down);
    other.here(|| {
        app.handle(Action::Enter);
    });
    let ids_of_board: Vec<&str> = board
        .split_whitespace()
        .filter(|word| word.starts_with("MIL-"))
        .collect();
    assert!(!ids_of_board.is_empty(), "{board}");
    let read_ids = |app: &App| -> Vec<String> {
        let open = app.tickets.last().expect("open");
        assert_eq!(open.id, "MIS-0006");
        match &open.body {
            Body::Mission(body) => body.milestones.iter().map(|m| m.id.clone()).collect(),
            other => panic!("a mission body: {other:?}"),
        }
    };
    assert_eq!(read_ids(&app), ids_of_board);
    let again = read_seeded(&f);
    other.here(|| app.refresh(again));
    assert_eq!(read_ids(&app), ids_of_board);
}

#[test]
fn board_in_and_show_in_print_what_board_and_show_print() {
    let f = seeded();
    let (board, show) = f.here(|| {
        (
            crate::read::board_in(&f.store, "MIS-0001")
                .expect("board")
                .text(),
            crate::read::show("QST-0001").expect("show").text(),
        )
    });
    let other = elsewhere();
    other.here(|| {
        assert_eq!(
            crate::read::board_in(&f.store, "MIS-0001")
                .expect("board")
                .text(),
            board
        );
        assert_eq!(
            crate::read::show_in(&f.store, "QST-0001")
                .expect("show")
                .text(),
            show
        );
    });
}

#[test]
fn ctrl_c_ends_the_loop_as_an_interrupt_and_q_as_a_quit() {
    use std::collections::VecDeque;

    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::act_tests::Seen;
    use super::screen_tests::{Script, ctrl_c, key};
    use super::{Exit, Next, event_loop};
    use crate::actor::Actor;
    use crate::session::Raised;

    let f = seeded();
    let run = |next: Next| {
        let mut world = Seen {
            f: &f,
            actor: Actor::Human,
            raised: Raised::NONE,
            after_carry: Raised::NONE,
        };
        let mut terminal = Terminal::new(TestBackend::new(110, 36)).expect("terminal");
        let mut input = Script(VecDeque::from([next]));
        event_loop(&mut terminal, &mut input, &mut world, true).expect("ends")
    };
    assert_eq!(run(Next::Key(ctrl_c())), Exit::Interrupt);
    assert_eq!(
        run(Next::Key(key(crossterm::event::KeyCode::Char('q')))),
        Exit::Quit
    );
}

/// MIS-0001 with a running session SES-0001, started 30 seconds ago, and a log of that
/// session holding `lines` numbered lines (none when `lines` is 0).
fn logged(lines: usize) -> Fixture {
    let f = Fixture::empty();
    let (mission, _) = f.mission("Logged", 1);
    // Ready: a draft waits on the human, and its session would not be under RUNNING.
    f.declare(mission, vec![Declaration::Validate]);
    f.session(
        mission,
        Role::Coder,
        "laptop",
        f.now.as_unix_seconds() - 30,
        &[],
    );
    if lines > 0 {
        write_log(&f, &numbered(lines));
    }
    f
}

fn write_log(f: &Fixture, text: &str) {
    let path = crate::logs::path(f.store.common_dir(), SessionId::new(1));
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
    std::fs::write(path, text).expect("log");
}

fn numbered(lines: usize) -> String {
    (1..=lines).map(|n| format!("log line {n}\n")).collect()
}

#[test]
fn the_detail_of_a_mission_with_a_running_session_ends_with_the_last_ten_lines_of_its_log() {
    let f = logged(15);
    let board = crate::read::board_in(&f.store, "MIS-0001")
        .expect("board")
        .text();
    let text = f.here(|| detail(&read(&f.store, f.now).expect("reads"), "MIS-0001"));
    assert!(text.starts_with(&board), "{text}");
    let below = text.strip_prefix(&board).expect("the board comes first");
    assert!(below.contains("SES-0001"), "{below}");
    let shown: Vec<&str> = below.lines().filter(|l| l.contains("log line")).collect();
    assert_eq!(shown.len(), 10, "{below}");
    assert!(
        shown[0].contains("log line 6") && shown[9].contains("log line 15"),
        "{below}"
    );
    assert!(!below.contains("log line 5\n"), "{below}");
}

#[test]
fn the_detail_of_a_running_session_ends_with_its_log_after_what_show_prints() {
    let f = logged(3);
    let show = f.here(|| crate::read::show("SES-0001").expect("show").text());
    let text = f.here(|| detail(&read(&f.store, f.now).expect("reads"), "SES-0001"));
    assert!(text.starts_with(&show), "{text}");
    let below = text.strip_prefix(&show).expect("show comes first");
    for n in 1..=3 {
        assert!(below.contains(&format!("log line {n}")), "{below}");
    }
}

#[test]
fn no_log_leaves_the_detail_as_it_is_with_no_error() {
    let f = logged(0);
    let board = crate::read::board_in(&f.store, "MIS-0001")
        .expect("board")
        .text();
    let text = f.here(|| detail(&read(&f.store, f.now).expect("reads"), "MIS-0001"));
    assert_eq!(text, board);
}

#[test]
fn a_session_that_is_not_running_shows_no_log() {
    let f = Fixture::empty();
    let (mission, _) = f.mission("Over", 1);
    f.session(
        mission,
        Role::Coder,
        "laptop",
        f.now.as_unix_seconds() - 60,
        &[SessionEvent::Ended {
            at: at(f.now.as_unix_seconds() - 30),
            how: Ending::Exited { code: 0 },
        }],
    );
    write_log(&f, &numbered(3));
    let board = crate::read::board_in(&f.store, "MIS-0001")
        .expect("board")
        .text();
    let text = f.here(|| detail(&read(&f.store, f.now).expect("reads"), "MIS-0001"));
    assert_eq!(text, board);
}

#[test]
fn a_new_reading_gives_the_lines_the_log_gained() {
    let f = logged(2);
    let before = f.here(|| detail(&read(&f.store, f.now).expect("reads"), "MIS-0001"));
    assert!(!before.contains("log line 3"), "{before}");
    write_log(&f, &numbered(3));
    let after = f.here(|| detail(&read(&f.store, f.now).expect("reads"), "MIS-0001"));
    assert!(after.contains("log line 3"), "{after}");
}

#[test]
fn rows_carry_what_the_left_panel_draws_in_every_section() {
    let f = seeded();
    let snapshot = read_seeded(&f);
    let running = items(&snapshot, Section::Running, f.now);
    let row = |label: &str, rows: &[super::model::Item]| {
        rows.iter()
            .find(|row| row.label == label)
            .unwrap_or_else(|| panic!("no row {label}"))
            .clone()
    };
    // A session is shown under its mission, with the age of the session.
    let first = row("MIS-0001", &running);
    assert_eq!(first.id, "SES-0001");
    assert_eq!(first.title, "Running one");
    assert_eq!(first.state, "running");
    assert_eq!(first.right, "2m00s");
    assert_eq!(first.mission.as_deref(), Some("MIS-0001"));
    let stale = row("MIS-0002", &running);
    assert_eq!((stale.state, stale.right.as_str()), ("stale", "2h00m"));
    // What waits: its own id, its own state word, how long it has waited.
    let waiting = items(&snapshot, Section::Waiting, f.now);
    let question = row("QST-0001", &waiting);
    assert_eq!(question.title, "Which parser?");
    assert_eq!(question.state, "open");
    assert_eq!(question.mission.as_deref(), Some("MIS-0003"));
    assert_eq!(question.right, "5s");
    let held = row("MIS-0003", &waiting);
    assert_eq!((held.state, held.title.as_str()), ("held", "Held one"));
    assert_eq!(held.mission.as_deref(), Some("MIS-0003"));
    assert_eq!(row("MIS-0005", &waiting).state, "draft");
    // Queued: the state, and not what runs.
    let queued = items(&snapshot, Section::Queued, f.now);
    let next = row("MIS-0006", &queued);
    assert_eq!(next.state, "ready");
    assert_eq!(next.title, "Ready one");
    assert!(queued.iter().all(|queued| queued.label != "MIS-0002"));
    // Done: the state and a short hash of the last event.
    let done = items(&snapshot, Section::Done, f.now);
    let finished = row("MIS-0004", &done);
    assert_eq!(finished.state, "done");
    assert_eq!(finished.title, "Done one");
    assert!(
        finished.right.chars().all(|c| c.is_ascii_digit()),
        "{}",
        finished.right
    );
}

/// MIS-0001 in state `running` at round 0 with a coder session that ended (`session`
/// is `None`), or that is live, or stale; and no question.
fn running_mission(session: Option<&str>) -> Fixture {
    let f = Fixture::empty();
    let now = f.now.as_unix_seconds();
    let (mission, milestones) = f.mission("Coder stopped", 2);
    let first = milestones[0];
    f.declare(
        mission,
        vec![
            Declaration::Validate,
            Declaration::Milestone(MilestoneEvent::Started { milestone: first }),
        ],
    );
    match session {
        Some("live") => {
            f.session(
                mission,
                Role::Coder,
                "laptop",
                now - 60,
                &[SessionEvent::Heartbeat { at: at(now - 5) }],
            );
        }
        Some("stale") => {
            f.session(mission, Role::Coder, "laptop", now - 7200, &[]);
        }
        Some("ended") => {
            f.session(
                mission,
                Role::Coder,
                "laptop",
                now - 600,
                &[SessionEvent::Ended {
                    at: at(now - 500),
                    how: Ending::Exited { code: 1 },
                }],
            );
        }
        Some(other) => panic!("unknown session {other}"),
        None => {}
    }
    f
}

fn rows_of(f: &Fixture, section: Section) -> Vec<super::model::Item> {
    items(&read_seeded(f), section, f.now)
}

#[test]
fn a_running_mission_whose_coder_ended_is_under_needs_you_with_its_run_command() {
    for session in [Some("ended"), None] {
        let f = running_mission(session);
        let waiting = rows_of(&f, Section::Waiting);
        assert_eq!(ids(&waiting), ["MIS-0001"], "{session:?}");
        let row = &waiting[0];
        assert_eq!(row.state, "running");
        assert_eq!(row.title, "coder ended mid-way");
        assert_eq!(row.mission.as_deref(), Some("MIS-0001"));
        assert!(row.text.contains("coder ended mid-way"), "{}", row.text);
        assert!(
            row.text.contains("minifactory run MIS-0001"),
            "{}",
            row.text
        );
        // Not as running, and not as queued.
        assert!(rows_of(&f, Section::Running).is_empty(), "{session:?}");
        assert!(rows_of(&f, Section::Queued).is_empty(), "{session:?}");
    }
}

#[test]
fn a_running_mission_in_a_fix_round_names_the_fixer() {
    let f = Fixture::empty();
    let (mission, milestones) = f.mission("Fix stopped", 1);
    f.to_review(mission, &milestones);
    let item = f
        .store
        .allocate::<minifactory_model::FixId>(crate::drive::role_of(crate::actor::Actor::Human))
        .expect("id");
    let finding = minifactory_model::FixItem::new(item, mission, 1, "a finding");
    f.declare(
        mission,
        vec![Declaration::NotValid {
            fixes: vec![item],
            findings: vec![minifactory_model::Finding {
                title: finding.title,
                body: finding.body,
            }],
        }],
    );
    let waiting = rows_of(&f, Section::Waiting);
    assert_eq!(ids(&waiting), ["MIS-0001"]);
    assert_eq!(waiting[0].title, "fixer ended mid-way");
    assert!(waiting[0].text.contains("minifactory run MIS-0001"));
    assert!(rows_of(&f, Section::Queued).is_empty());
}

#[test]
fn a_running_mission_with_a_session_is_not_taken_for_one_that_stopped() {
    // A live session: under RUNNING, never under Needs you.
    let f = running_mission(Some("live"));
    assert!(rows_of(&f, Section::Waiting).is_empty());
    assert_eq!(ids(&rows_of(&f, Section::Running)), ["SES-0001"]);
    // A stale one is still listed as a session, where its silence is shown.
    let f = running_mission(Some("stale"));
    assert!(rows_of(&f, Section::Waiting).is_empty());
    assert_eq!(rows_of(&f, Section::Running)[0].state, "stale");
}

#[test]
fn a_mission_that_waits_on_its_open_question_is_not_listed_twice() {
    let f = running_mission(Some("ended"));
    let session = SessionId::new(1);
    f.ask(MissionId::new(1), session, "Which parser?");
    let waiting = rows_of(&f, Section::Waiting);
    assert_eq!(ids(&waiting), ["QST-0001"]);
}

#[test]
fn what_is_not_running_is_never_taken_for_an_orphan() {
    // Ready, held, review, done and draft missions have no session and are not orphans.
    let f = seeded();
    let waiting = rows_of(&f, Section::Waiting);
    assert!(
        waiting
            .iter()
            .all(|row| !row.title.contains("ended mid-way")),
        "{waiting:?}"
    );
}

#[test]
fn a_mission_with_several_sessions_counts_once_whatever_their_state() {
    // One live and one stale session, then two live ones: one mission either way. A stale
    // session has no heartbeat for hours and still counts as live.
    for second in [None, Some(5)] {
        let f = Fixture::empty();
        let now = f.now.as_unix_seconds();
        let (mission, milestones) = f.mission("Twice", 1);
        f.declare(
            mission,
            vec![
                Declaration::Validate,
                Declaration::Milestone(MilestoneEvent::Started {
                    milestone: milestones[0],
                }),
            ],
        );
        f.session(
            mission,
            Role::Coder,
            "laptop",
            now - 60,
            &[SessionEvent::Heartbeat { at: at(now - 5) }],
        );
        let beat: Vec<SessionEvent> = second
            .map(|ago| SessionEvent::Heartbeat { at: at(now - ago) })
            .into_iter()
            .collect();
        f.session(mission, Role::Coder, "desk", now - 7200, &beat);
        let snapshot = read_seeded(&f);
        assert_eq!(snapshot.running.len(), 2);
        assert_eq!(snapshot.running_count(), 1);
        assert_eq!(super::model::count(&snapshot, Section::Running), 1);
        assert_eq!(items(&snapshot, Section::Running, f.now).len(), 2);
    }
}

#[test]
fn every_count_says_the_same_missions_at_work_and_queued() {
    let f = each_once();
    let snapshot = read_seeded(&f);
    // Four rows (three sessions, one mission between sessions), three missions.
    assert_eq!(items(&snapshot, Section::Running, f.now).len(), 4);
    assert_eq!(super::model::count(&snapshot, Section::Running), 3);
    assert_eq!(snapshot.running_count(), 3);
    // A done mission whose merge is to do is queued and not also done.
    assert_eq!(
        ids(&items(&snapshot, Section::Queued, f.now)),
        ["MIS-0002", "MIS-0005"]
    );
    assert!(items(&snapshot, Section::Done, f.now).is_empty());
    assert_eq!(super::model::count(&snapshot, Section::Done), 0);
    // `status` counts the same.
    let output = f.here(crate::status::run).expect("status");
    let json: Value = serde_json::from_str(&output.json_line()).expect("json");
    assert_eq!(json["running"], 3, "{json}");
    assert_eq!(json["queued"], 2, "{json}");
}

// MIS-0080 milestone 4: a non-blocking question moves no mission.

#[test]
fn a_running_mission_with_a_live_session_and_a_non_blocking_question_stays_running() {
    let f = running_mission(Some("live"));
    f.ask_free(MissionId::new(1), SessionId::new(1), "Later, maybe?");
    let snapshot = read_seeded(&f);
    let running = items(&snapshot, Section::Running, f.now);
    assert_eq!(ids(&running), ["SES-0001"]);
    let waiting = items(&snapshot, Section::Waiting, f.now);
    assert_eq!(ids(&waiting), ["QST-0001"]);
    assert_eq!(waiting[0].state, "open");
    assert_eq!(waiting[0].title, "Later, maybe?");
    assert!(rows_of(&f, Section::Queued).is_empty());
    // The question counts once on its own; the mission is still counted as running.
    assert_eq!(super::model::count(&snapshot, Section::Waiting), 1);
    assert_eq!(super::model::count(&snapshot, Section::Running), 1);
}

#[test]
fn the_same_mission_with_a_blocking_question_is_under_needs_you() {
    let f = running_mission(Some("live"));
    f.ask(MissionId::new(1), SessionId::new(1), "Blocked now?");
    let snapshot = read_seeded(&f);
    assert!(items(&snapshot, Section::Running, f.now).is_empty());
    assert_eq!(
        ids(&items(&snapshot, Section::Waiting, f.now)),
        ["QST-0001"]
    );
    assert_eq!(super::model::count(&snapshot, Section::Waiting), 1);
    assert_eq!(super::model::count(&snapshot, Section::Running), 0);
}

#[test]
fn a_mission_whose_agent_ended_stays_an_orphan_beside_its_non_blocking_question() {
    let f = running_mission(Some("ended"));
    f.ask_free(MissionId::new(1), SessionId::new(1), "Later, maybe?");
    let snapshot = read_seeded(&f);
    // The mission waits as it did without the question, and the question is its own row.
    let waiting = items(&snapshot, Section::Waiting, f.now);
    assert_eq!(ids(&waiting), ["QST-0001", "MIS-0001"]);
    assert_eq!(waiting[1].title, "coder ended mid-way");
    assert_eq!(super::model::count(&snapshot, Section::Waiting), 2);
}

#[test]
fn the_view_lists_a_non_blocking_question_with_the_questions_before_what_is_newer() {
    let f = running_mission(Some("live"));
    f.ask_free(MissionId::new(1), SessionId::new(1), "Older, but free");
    let (draft, _) = f.mission("Newer draft", 1);
    let snapshot = read_seeded(&f);
    let waiting = items(&snapshot, Section::Waiting, f.now);
    // DEC-0083: the questions come first, the blocking ones before the free ones.
    assert_eq!(
        ids(&waiting),
        ["QST-0001", draft.to_string().as_str()],
        "{waiting:?}"
    );
}

/// MIS-0083 milestone 4: a draft initiative is a row of Needs you, counted once, and no
/// other status of an initiative is.
#[test]
fn a_draft_initiative_is_a_needs_you_row_counted_once() {
    use minifactory_model::InitiativeEvent::{Abandoned, Activated, Done};
    use minifactory_model::InitiativeId;

    let f = seeded();
    let before = count(&read_seeded(&f), Section::Waiting);
    let draft = f.initiative("Typed notes", vec![]);
    let snapshot = read_seeded(&f);
    let rows = items(&snapshot, Section::Waiting, f.now);
    let row = rows
        .iter()
        .find(|row| row.id == draft.to_string())
        .expect("the draft initiative waits");
    assert_eq!(row.state, "draft");
    assert_eq!(row.title, "Typed notes");
    assert!(row.text.contains("draft"), "{}", row.text);
    assert_eq!(
        rows.iter().filter(|row| row.id == "INI-0001").count(),
        1,
        "once in the rows"
    );
    assert_eq!(count(&snapshot, Section::Waiting), before + 1);

    // An active, a done and an abandoned initiative wait on nobody.
    let active = f.initiative(
        "Active",
        vec![Activated {
            initiative: InitiativeId::new(2),
        }],
    );
    f.initiative(
        "Done",
        vec![
            Activated {
                initiative: InitiativeId::new(3),
            },
            Done {
                initiative: InitiativeId::new(3),
            },
        ],
    );
    f.initiative(
        "Gone",
        vec![Abandoned {
            initiative: InitiativeId::new(4),
        }],
    );
    assert_eq!(active.to_string(), "INI-0002");
    let snapshot = read_seeded(&f);
    let rows = items(&snapshot, Section::Waiting, f.now);
    let initiatives: Vec<&str> = rows
        .iter()
        .map(|row| row.id.as_str())
        .filter(|id| id.starts_with("INI-"))
        .collect();
    assert_eq!(initiatives, ["INI-0001"]);
    assert_eq!(count(&snapshot, Section::Waiting), before + 1);
}

/// The keys that open `page` from any page, the focus on its content: its digit, or Home
/// and then the sidebar, whose order `Page::ALL` keeps (DEC-0076, DEC-0082).
pub(crate) fn keys_to(page: super::pages::Page) -> String {
    if let Some(key) = page.slot().and_then(|slot| slot.key) {
        return key.to_string();
    }
    let at = super::pages::Page::ALL
        .iter()
        .position(|other| *other == page)
        .unwrap_or(0);
    format!("1<{}<", "j".repeat(at))
}

/// `text` as the keys DEC-0082 binds to what it meant before: `]` and `[` step the views
/// (now Tab and Shift-Tab), and `4`, `5`, `6` and `8` open Missions, Sessions, Drives and
/// Decisions. Every other character is its own key.
pub(crate) fn shell_keys(text: &str) -> Vec<crossterm::event::KeyEvent> {
    use super::pages::Page;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let typed = |text: &str| -> Vec<KeyEvent> {
        text.chars()
            .map(|c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
            .collect()
    };
    text.chars()
        .flat_map(|c| match c {
            ']' => vec![KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)],
            '[' => vec![KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT)],
            '4' => typed(&keys_to(Page::Missions)),
            '5' => typed(&keys_to(Page::Sessions)),
            '6' => typed(&keys_to(Page::Drives)),
            '8' => typed(&keys_to(Page::Decisions)),
            other => typed(&other.to_string()),
        })
        .collect()
}

#[path = "live_tests.rs"]
mod live_tests;
