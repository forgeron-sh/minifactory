//! MIS-0067 (DEC-0045): `run` resumes the coder's earlier agent session through `resume`
//! in agent.toml, and falls back once to a fresh launch. The agent is a script of its
//! own that records how it was launched, and the tests read what it saw.

use std::path::{Path, PathBuf};

use minifactory_model::session::AgentSessionId;
use minifactory_model::{
    Declaration, Ending, FixEvent, FixId, FixItem, MissionId, Role, Session, SessionEnd,
    SessionEvent, SessionId,
};
use minifactory_store::Record;

use crate::common::*;
use crate::run::{PROMPT, Setup};

/// Records one line per launch in `AGENT_LOG`: the arguments, without the program, and
/// the time it starts in `AGENT_TIMES`. A launch that resumes exits with `RESUME_EXIT`
/// after `RESUME_SLEEP` seconds and may first move the mission (`RESUME_MOVE`); a fresh
/// one exits with `FRESH_EXIT` after `FRESH_SLEEP` seconds. The agent's output is small and
/// goes to the session's log.
const AGENT: &str = r#"#!/bin/sh
printf '%s\n' "$*" >> "$AGENT_LOG"
date +%s%N >> "$AGENT_TIMES"
case "$1" in
--resume)
    if [ -n "$RESUME_SLEEP" ]; then sleep "$RESUME_SLEEP"; fi
    if [ -n "$RESUME_MOVE" ]; then "$MF" milestone start MIL-0002 > /dev/null 2>&1; fi
    exit "${RESUME_EXIT:-0}" ;;
*)
    if [ -n "$FRESH_SLEEP" ]; then sleep "$FRESH_SLEEP"; fi
    exit "${FRESH_EXIT:-0}" ;;
esac
"#;

struct Resuming {
    setup: Setup,
    log: PathBuf,
    times: PathBuf,
}

impl Resuming {
    /// A ready MIS-0001 and an agent configured with `resume` when `resume` is set.
    fn new(resume: bool) -> Self {
        let setup = Setup::new();
        let outside = setup.repo.outside();
        let agent = outside.join("resume-agent.sh");
        std::fs::write(&agent, AGENT).unwrap();
        let agent = agent.to_str().unwrap().to_owned();
        let resume_line = if resume {
            format!("resume = [\"/bin/sh\", {agent:?}, \"--resume\", \"{{agent_session}}\"]\n")
        } else {
            String::new()
        };
        setup.config(&format!(
            "command = [\"/bin/sh\", {agent:?}, \"--session-id\", \"{{agent_session}}\"]\n{resume_line}prompt = {PROMPT:?}\n"
        ));
        Self {
            log: outside.join("launches"),
            times: outside.join("times"),
            setup,
        }
    }

    fn dir(&self) -> &Path {
        &self.setup.repo.path
    }

    /// `run` as the coder or the fixer, with the agent's own variables.
    fn run(&self, role: &str, envs: &[(&str, &str)]) -> Run {
        let mf = assert_cmd::cargo::cargo_bin("minifactory");
        let mut all = vec![
            ("AGENT_LOG", self.log.to_str().unwrap()),
            ("AGENT_TIMES", self.times.to_str().unwrap()),
            ("MF", mf.to_str().unwrap()),
            ("MINIFACTORY_QUIET_AGENT", "1"),
        ];
        all.extend_from_slice(envs);
        self.setup.run_with(
            self.dir(),
            None,
            &all,
            &["run", "MIS-0001", "--launch", role, "--lane", "full"],
        )
    }

    /// The first milestone done: the coder has milestones under way.
    fn milestones_under_way(&self) {
        write_file(self.dir(), "tests/a.rs", "#[test] fn a() {}\n");
        run_milestone(self.dir(), "MIL-0001", "tests");
    }

    /// Both milestones done and a `not valid` verdict that opens round 1.
    fn round_one(&self) {
        write_file(self.dir(), "tests/a.rs", "#[test] fn a() {}\n");
        run_milestone(self.dir(), "MIL-0001", "tests");
        run_milestone(self.dir(), "MIL-0002", "tests");
        let store = self.setup.repo.store();
        let item = store.allocate::<FixId>(HUMAN_ACTOR).unwrap();
        declare(
            &store,
            mission(),
            vec![not_valid(vec![
                FixItem::new(item, mission(), 1, "wrong").with_body(BODY),
            ])],
        );
    }

    /// The arguments of each launch, oldest first.
    fn launches(&self) -> Vec<String> {
        std::fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// When each launch started, in nanoseconds, oldest first.
    fn started(&self) -> Vec<u128> {
        std::fs::read_to_string(&self.times)
            .unwrap_or_default()
            .lines()
            .map(|line| line.parse().unwrap())
            .collect()
    }

    /// `run` with `--timeout`, and how long it took.
    fn run_within(&self, seconds: &str, envs: &[(&str, &str)]) -> (Run, std::time::Duration) {
        let mf = assert_cmd::cargo::cargo_bin("minifactory");
        let mut all = vec![
            ("AGENT_LOG", self.log.to_str().unwrap()),
            ("AGENT_TIMES", self.times.to_str().unwrap()),
            ("MF", mf.to_str().unwrap()),
            ("MINIFACTORY_QUIET_AGENT", "1"),
        ];
        all.extend_from_slice(envs);
        let began = std::time::Instant::now();
        let run = self.setup.run_with(
            self.dir(),
            None,
            &all,
            &[
                "run",
                "MIS-0001",
                "--launch",
                "coder",
                "--lane",
                "full",
                "--timeout",
                seconds,
            ],
        );
        (run, began.elapsed())
    }

    fn sessions(&self) -> Vec<Session> {
        let store = self.setup.repo.store();
        store
            .list::<SessionId>()
            .unwrap()
            .ids
            .into_iter()
            .map(|id| store.read::<Session>(id).unwrap().unwrap().snapshot)
            .collect()
    }
}

fn mission() -> MissionId {
    "MIS-0001".parse().unwrap()
}

/// The id a launch was given: the first argument after the flag.
fn id_in(launch: &str) -> AgentSessionId {
    launch.split(' ').nth(1).unwrap().parse().unwrap()
}

fn flag_of(launch: &str) -> &str {
    launch.split(' ').next().unwrap()
}

#[test]
fn a_session_has_an_agent_session_id_that_its_command_was_given() {
    let fx = Resuming::new(true);
    let run = fx.run("coder", &[]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let launches = fx.launches();
    assert_eq!(launches.len(), 1, "{launches:?}");
    assert_eq!(flag_of(&launches[0]), "--session-id");
    let sessions = fx.sessions();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].agent_session, Some(id_in(&launches[0])));
    assert_eq!(sessions[0].resumed, None);
}

#[test]
fn each_session_gets_a_new_id() {
    let fx = Resuming::new(false);
    fx.run("coder", &[]);
    fx.run("coder", &[]);
    let launches = fx.launches();
    assert_eq!(launches.len(), 2, "{launches:?}");
    assert_ne!(id_in(&launches[0]), id_in(&launches[1]));
}

#[test]
fn without_resume_a_coder_called_back_starts_fresh() {
    let fx = Resuming::new(false);
    fx.run("coder", &[]);
    fx.milestones_under_way();
    let run = fx.run("coder", &[]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let launches = fx.launches();
    assert_eq!(launches.len(), 2, "{launches:?}");
    assert!(
        launches.iter().all(|line| flag_of(line) == "--session-id"),
        "{launches:?}"
    );
    let sessions = fx.sessions();
    assert!(sessions.iter().all(|session| session.resumed.is_none()));
}

#[test]
fn a_coder_with_milestones_under_way_resumes_its_earlier_session() {
    let fx = Resuming::new(true);
    fx.run("coder", &[]);
    fx.milestones_under_way();
    let run = fx.run("coder", &[]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let launches = fx.launches();
    assert_eq!(launches.len(), 2, "{launches:?}");
    assert_eq!(flag_of(&launches[1]), "--resume");
    let earlier = id_in(&launches[0]);
    assert_eq!(id_in(&launches[1]), earlier);
    let sessions = fx.sessions();
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[1].role, Role::Coder);
    assert_eq!(sessions[1].resumed, Some(earlier.clone()));
    assert_eq!(sessions[1].agent_session, Some(earlier));
}

#[test]
fn the_fixer_of_round_one_resumes_the_coders_session() {
    let fx = Resuming::new(true);
    fx.run("coder", &[]);
    fx.round_one();
    let run = fx.run("fixer", &[]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let launches = fx.launches();
    assert_eq!(launches.len(), 2, "{launches:?}");
    assert_eq!(flag_of(&launches[1]), "--resume");
    assert_eq!(id_in(&launches[1]), id_in(&launches[0]));
    let sessions = fx.sessions();
    assert_eq!(sessions[1].role, Role::Fixer);
    assert_eq!(sessions[1].resumed, Some(id_in(&launches[0])));
}

#[test]
fn a_resume_that_fails_without_moving_the_mission_is_followed_by_one_fresh_launch() {
    let fx = Resuming::new(true);
    fx.run("coder", &[]);
    fx.milestones_under_way();
    let run = fx.run("coder", &[("RESUME_EXIT", "3")]);
    assert_eq!(run.code, 0, "the fresh launch's status: {}", run.stderr);
    let launches = fx.launches();
    assert_eq!(launches.len(), 3, "{launches:?}");
    assert_eq!(flag_of(&launches[1]), "--resume");
    assert_eq!(flag_of(&launches[2]), "--session-id");
    let earlier = id_in(&launches[0]);
    assert_ne!(
        id_in(&launches[2]),
        earlier,
        "the fresh launch has its own id"
    );
    let sessions = fx.sessions();
    assert_eq!(sessions.len(), 3);
    assert_eq!(sessions[1].resumed, Some(earlier.clone()));
    assert_eq!(
        sessions[1].end,
        Some(SessionEnd::Ended {
            at: sessions[1].end.unwrap().at(),
            how: Ending::Exited { code: 3 }
        })
    );
    assert_eq!(sessions[2].resumed, None);
    assert_eq!(sessions[2].agent_session, Some(id_in(&launches[2])));
    let log = fx.setup.repo.run(&["logs", "SES-0002"]);
    let line = format!("resume of {earlier} failed, launching fresh");
    assert!(
        log.stdout.contains(&line) || log.stderr.contains(&line),
        "{} {}",
        log.stdout,
        log.stderr
    );
}

/// MIS-0090 milestone 3: a resume that failed and the fresh launch after it are two
/// sessions, each with its own drive.
#[test]
fn a_failed_resume_and_the_fresh_launch_after_it_each_have_their_own_drive() {
    let fx = Resuming::new(true);
    fx.run("coder", &[]);
    fx.milestones_under_way();
    let run = fx.run("coder", &[("RESUME_EXIT", "3")]);
    assert_eq!(run.code, 0, "the fresh launch's status: {}", run.stderr);
    let sessions = fx.sessions();
    assert_eq!(sessions.len(), 3);
    let store = fx.setup.repo.store();
    let drives: Vec<minifactory_model::Drive> = store
        .list::<minifactory_model::DriveId>()
        .unwrap()
        .ids
        .into_iter()
        .map(|id| {
            store
                .read::<minifactory_model::Drive>(id)
                .unwrap()
                .unwrap()
                .snapshot
        })
        .filter(|drive| drive.scope == minifactory_model::Scope::Session)
        .collect();
    assert_eq!(drives.len(), 3, "{drives:?}");
    for session in &sessions {
        let own: Vec<_> = drives
            .iter()
            .filter(|drive| drive.session == Some(session.id))
            .collect();
        assert_eq!(own.len(), 1, "{}: {drives:?}", session.id);
    }
    // The mission's own drive is DRV-0001; the sessions' follow, one after the other.
    assert_eq!(
        drives
            .iter()
            .map(|drive| drive.id.to_string())
            .collect::<Vec<_>>(),
        ["DRV-0002", "DRV-0003", "DRV-0004"]
    );
}

#[test]
fn the_fresh_launch_after_a_failed_resume_is_the_last_and_gives_its_status() {
    let fx = Resuming::new(true);
    fx.run("coder", &[]);
    fx.milestones_under_way();
    let run = fx.run("coder", &[("RESUME_EXIT", "3"), ("FRESH_EXIT", "4")]);
    assert_eq!(run.code, 4, "{}", run.stderr);
    assert_eq!(fx.launches().len(), 3, "{:?}", fx.launches());
}

#[test]
fn a_resume_that_moved_the_mission_before_failing_is_not_followed_by_a_fresh_launch() {
    let fx = Resuming::new(true);
    fx.run("coder", &[]);
    fx.milestones_under_way();
    let run = fx.run("coder", &[("RESUME_EXIT", "3"), ("RESUME_MOVE", "1")]);
    assert_eq!(run.code, 3, "{}", run.stderr);
    let launches = fx.launches();
    assert_eq!(launches.len(), 2, "{launches:?}");
    assert_eq!(fx.sessions().len(), 2);
}

#[test]
fn a_fresh_launch_that_fails_is_not_launched_again() {
    let fx = Resuming::new(true);
    let run = fx.run("coder", &[("FRESH_EXIT", "5")]);
    assert_eq!(run.code, 5, "{}", run.stderr);
    assert_eq!(fx.launches().len(), 1);
}

#[test]
fn a_mission_continued_on_another_host_starts_fresh() {
    let fx = Resuming::new(true);
    fx.milestones_under_way();
    let store = fx.setup.repo.store();
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let earlier: AgentSessionId = "123e4567-e89b-42d3-a456-426614174000".parse().unwrap();
    let definition = Session::start(id, mission(), Role::Coder, "another-host", at(100), 300)
        .unwrap()
        .with_agent_session(earlier.clone(), None);
    let head = store
        .append::<Session>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    store
        .append::<Session>(
            id,
            Some(head),
            &Record::Event(SessionEvent::Ended {
                at: at(200),
                how: Ending::Exited { code: 0 },
            }),
            HUMAN_ACTOR,
        )
        .unwrap();
    let run = fx.run("coder", &[]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let launches = fx.launches();
    assert_eq!(launches.len(), 1, "{launches:?}");
    assert_eq!(flag_of(&launches[0]), "--session-id");
    assert_ne!(id_in(&launches[0]), earlier);
}

/// `run`'s exit code when a session timed out.
const TIMED_OUT: i32 = 124;

#[test]
fn a_failed_resume_and_its_fallback_share_the_timeout() {
    let fx = Resuming::new(true);
    fx.run("coder", &[]);
    fx.milestones_under_way();
    // The resume fails after 3 of the 4 seconds: the fallback has one left, not four.
    let (run, took) = fx.run_within(
        "4",
        &[
            ("RESUME_SLEEP", "3"),
            ("RESUME_EXIT", "3"),
            ("FRESH_SLEEP", "30"),
        ],
    );
    assert_eq!(run.code, TIMED_OUT, "{}", run.stderr);
    let launches = fx.launches();
    assert_eq!(launches.len(), 3, "{launches:?}");
    assert_eq!(flag_of(&launches[2]), "--session-id");
    let times = fx.started();
    let gap = times[2] - times[1];
    assert!(gap >= 2_900_000_000, "the fallback started at once: {gap}");
    assert!(
        took < std::time::Duration::from_secs(6),
        "the fallback had its own timeout: {took:?}"
    );
    let last = fx.sessions().pop().unwrap();
    assert!(matches!(
        last.end,
        Some(SessionEnd::Ended {
            how: Ending::TimedOut,
            ..
        })
    ));
}

#[test]
fn a_resume_that_uses_the_whole_timeout_launches_no_fallback() {
    let fx = Resuming::new(true);
    fx.run("coder", &[]);
    fx.milestones_under_way();
    let (run, _) = fx.run_within(
        "2",
        &[
            ("RESUME_SLEEP", "30"),
            ("RESUME_EXIT", "3"),
            ("FRESH_SLEEP", "30"),
        ],
    );
    assert_eq!(run.code, TIMED_OUT, "{}", run.stderr);
    assert_eq!(fx.launches().len(), 2, "{:?}", fx.launches());
}

#[test]
fn a_fallback_inside_the_timeout_runs_as_before() {
    let fx = Resuming::new(true);
    fx.run("coder", &[]);
    fx.milestones_under_way();
    let (run, _) = fx.run_within("60", &[("RESUME_EXIT", "3")]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(fx.launches().len(), 3, "{:?}", fx.launches());
}

#[test]
fn after_a_fallback_round_two_resumes_the_fallbacks_session() {
    let fx = Resuming::new(true);
    fx.run("coder", &[]);
    fx.round_one();
    // Round 1: the resume fails, the fallback runs under an id of its own.
    let run = fx.run("fixer", &[("RESUME_EXIT", "3")]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let launches = fx.launches();
    assert_eq!(launches.len(), 3, "{launches:?}");
    let coder = id_in(&launches[0]);
    let fallback = id_in(&launches[2]);
    assert_ne!(fallback, coder);
    // Round 1's item is worked and refused again: round 2 opens on a second item.
    let store = fx.setup.repo.store();
    let first = "FIX-0001".parse().unwrap();
    let second = store.allocate::<FixId>(HUMAN_ACTOR).unwrap();
    declare(
        &store,
        mission(),
        vec![
            Declaration::Fix(FixEvent::Started { item: first }),
            Declaration::Fix(FixEvent::Done {
                item: first,
                at: at(20),
            }),
            not_valid(vec![
                FixItem::new(second, mission(), 2, "again").with_body(BODY),
            ]),
        ],
    );
    let run = fx.run("fixer", &[]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let launches = fx.launches();
    assert_eq!(launches.len(), 4, "{launches:?}");
    assert_eq!(flag_of(&launches[3]), "--resume");
    assert_eq!(id_in(&launches[3]), fallback, "{launches:?}");
    let sessions = fx.sessions();
    assert_eq!(sessions[3].resumed, Some(fallback));
}

#[test]
fn a_session_records_the_missions_round_and_show_says_so() {
    let fx = Resuming::new(true);
    fx.run("coder", &[]);
    fx.round_one();
    let run = fx.run("fixer", &[("RESUME_EXIT", "3")]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    // The coder at round 0, then the failed resume and its fallback, both at round 1.
    let rounds: Vec<Option<u8>> = fx.sessions().iter().map(|session| session.round).collect();
    assert_eq!(rounds, [Some(0), Some(1), Some(1)]);
    let json = fx.setup.repo.run(&["--json", "show", "SES-0003"]).json();
    assert_eq!(json["round"], 1, "{json}");
    let plain = fx.setup.repo.run(&["show", "SES-0003"]);
    assert!(
        plain
            .stdout
            .lines()
            .any(|line| line.starts_with("round") && line.ends_with('1')),
        "{}",
        plain.stdout
    );
    let rows = fx.setup.repo.run(&["--json", "list", "sessions"]).json();
    assert!(!rows.to_string().contains("round"), "{rows}");
}

#[test]
fn a_session_recorded_without_a_round_shows_none() {
    let fx = Resuming::new(true);
    let store = fx.setup.repo.store();
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let definition = Session::start(id, mission(), Role::Coder, "box", at(100), 300).unwrap();
    store
        .append::<Session>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    let json = fx.setup.repo.run(&["--json", "show", "SES-0001"]).json();
    assert!(json.get("round").is_none(), "{json}");
    let plain = fx.setup.repo.run(&["show", "SES-0001"]);
    assert!(
        !plain.stdout.lines().any(|line| line.starts_with("round")),
        "{}",
        plain.stdout
    );
}
