//! MIS-0067 (DEC-0045): `run` resumes the coder's earlier agent session through `resume`
//! in agent.toml, and falls back once to a fresh launch. The agent is a script of its
//! own that records how it was launched, and the tests read what it saw.

use std::path::{Path, PathBuf};

use minifactory_model::session::AgentSessionId;
use minifactory_model::{
    Ending, FixId, FixItem, MissionId, Role, Session, SessionEnd, SessionEvent, SessionId,
};
use minifactory_store::Record;

use crate::common::*;
use crate::run::{PROMPT, Setup};

/// Records one line per launch in `AGENT_LOG`: the arguments, without the program. A
/// launch that resumes exits with `RESUME_EXIT` and may first move the mission
/// (`RESUME_MOVE`); a fresh one exits with `FRESH_EXIT`. The agent's output is small and
/// goes to the session's log.
const AGENT: &str = r#"#!/bin/sh
printf '%s\n' "$*" >> "$AGENT_LOG"
case "$1" in
--resume)
    if [ -n "$RESUME_MOVE" ]; then "$MF" milestone start MIL-0002 > /dev/null 2>&1; fi
    exit "${RESUME_EXIT:-0}" ;;
*) exit "${FRESH_EXIT:-0}" ;;
esac
"#;

struct Resuming {
    setup: Setup,
    log: PathBuf,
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
