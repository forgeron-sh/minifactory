//! MIS-0170 milestone 1: a claimed job runs as a session, against a server started in the
//! test process and a fake agent written as a shell script. MIS-0272: the runner loads the
//! workspace before the agent, keeps the drives in step beside it, and holds the end of the
//! job to the rules of `finish`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use minifactory_cli::client::load_drive;
use minifactory_model::SessionId;
use minifactory_model::schedule::HEARTBEAT_SECONDS;
use minifactory_model::settings::{AgentRole, Effort};
use minifactory_model::stored::Record;
use minifactory_model::{
    Change, Drive, DriveId, Ending, Group, Milestone, MilestoneId, MilestoneSnapshot, Mission,
    MissionEvent, MissionId, ModelName, Role, Session, SessionEnd, Setting,
};
use minifactory_protocol::Definition;

use super::{Serve, Stop, Target, Tuning};
use crate::machine::Machine;
use crate::run::AgentFile;
use crate::view::tests::Fixture;

const HUMAN: Role = Role::Human(minifactory_model::HumanForm::Terminal);

fn tuning() -> Tuning {
    Tuning {
        poll: Duration::from_millis(50),
        heartbeat: Duration::from_millis(200),
        tick: Duration::from_millis(30),
        quiet: Duration::from_millis(300),
    }
}

fn git(dir: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

/// A project on a server with a clone that has a commit, and a runner token.
struct World {
    fixture: Fixture,
    /// Where the fake agents push their branch: a coder is not finished until it has.
    origin: tempfile::TempDir,
    records: tempfile::TempDir,
    spool: tempfile::TempDir,
    runner: minifactory_cli::client::Client,
    runner_token: String,
    human: minifactory_cli::client::Client,
}

impl World {
    fn new() -> Self {
        let fixture = Fixture::empty();
        git(
            fixture.path(),
            &["commit", "--allow-empty", "-q", "-m", "init"],
        );
        let origin = tempfile::tempdir().expect("tempdir");
        git(origin.path(), &["init", "-q", "--bare"]);
        git(
            fixture.path(),
            &[
                "remote",
                "add",
                "origin",
                &origin.path().display().to_string(),
            ],
        );
        let token = fixture
            .served
            .token(minifactory_protocol::TokenKind::Runner, "demo");
        let runner = fixture.served.client("demo", &token);
        let human = fixture.store.client().expect("a client").clone();
        Self {
            fixture,
            origin,
            records: tempfile::tempdir().expect("tempdir"),
            spool: tempfile::tempdir().expect("tempdir"),
            runner,
            runner_token: token,
            human,
        }
    }

    fn spool(&self) -> PathBuf {
        self.spool.path().to_path_buf()
    }

    fn records(&self) -> PathBuf {
        self.records.path().to_path_buf()
    }

    fn target(&self) -> Target {
        let served = &self.fixture.served;
        Target {
            url: format!("{}/p/demo", served.url),
            server: served.url.clone(),
            slug: "demo".to_owned(),
            root: self.fixture.path().to_path_buf(),
            client: self.runner.clone(),
        }
    }

    /// A mission made ready, so that the flow calls for a coder: its id, its drive and its
    /// milestone.
    fn ready(&self) -> (MissionId, DriveId, MilestoneId) {
        let id = self.human.allocate::<MissionId>().expect("id");
        let drive_id = self.human.allocate::<DriveId>().expect("id");
        let milestone = self.human.allocate::<MilestoneId>().expect("id");
        let mut definition = Mission::new(id, "Serve").with_body("## Objective\n\nRun.\n");
        definition.milestones = vec![milestone];
        definition.drive = Some(drive_id);
        self.human
            .create_with_drive(
                Definition::Mission(definition),
                &Drive::for_mission(drive_id, id),
                HUMAN,
            )
            .expect("mission");
        self.human
            .append::<MilestoneSnapshot>(
                milestone,
                None,
                &Record::Created(
                    Milestone::new(milestone, id, std::num::NonZeroU32::MIN, "first")
                        .with_body("## Objective\n\nDo it.\n"),
                ),
                HUMAN,
            )
            .expect("milestone");
        let read = self.human.read_board(id).expect("board");
        self.human
            .write_group(
                &read,
                &Group::new(vec![Change::Mission(MissionEvent::Validated {
                    mission: id,
                })]),
                HUMAN,
            )
            .expect("validated");
        (id, drive_id, milestone)
    }

    fn job_states(&self) -> Vec<(u64, String)> {
        self.human
            .jobs()
            .expect("jobs")
            .iter()
            .map(|job| {
                (
                    job["id"].as_u64().expect("an id"),
                    job["state"].as_str().expect("a state").to_owned(),
                )
            })
            .collect()
    }
}

fn machine(url: &str, slots: u32, models: &str) -> Machine {
    let text = format!(
        r#"
name = "laptop"

[[project]]
url = "{url}"
priority = 5

[[account]]
name = "max"
provider = "anthropic"
billing = "subscription"

[[pool]]
name = "main"
kind = "local"
agent = "claude"
account = "max"
models = [{models}]
slots = {slots}
builds = true
"#
    );
    Machine::parse(&text, &["claude"]).expect("a machine")
}

/// What a coder does last: puts its branch on `origin`, which `finish` asks of it.
const PUSH: &str = "git push -q origin HEAD:refs/heads/$(git rev-parse --abbrev-ref HEAD)";

/// The prompt of every session: one line that sends the agent to its workspace.
const PROMPT: &str = "Read .minifactory/README.md and follow it.";

/// An agent whose command is the shell script `script` and then a push, with the job's
/// model and effort as its first two arguments and the prompt as its third.
fn agents(script: &str) -> AgentFile {
    agents_raw(&format!("{script}\n{PUSH}"))
}

/// Like [`agents`], with the script as it is.
fn agents_raw(script: &str) -> AgentFile {
    let script = script
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    AgentFile::parse(&format!(
        "[agents.claude]\ncommand = [\"sh\", \"-c\", \"{script}\", \"agent\", \"{{model}}\", \"{{effort}}\"]\nprompt = \"{{role}} of {{mission}}\"\n"
    ))
    .expect("agents")
}

/// Runs `serve` on a thread until `done` says so, then stops it, and returns what `done`
/// saw last. Stops the runner whatever happens.
fn serving<T>(serve: Serve<'_>, stop: &Arc<Stop>, mut done: impl FnMut() -> Option<T>) -> T {
    let limit = Instant::now() + Duration::from_secs(60);
    std::thread::scope(|scope| {
        let runner = scope.spawn(|| serve.run(stop));
        let found = loop {
            if let Some(found) = done() {
                break Some(found);
            }
            if Instant::now() > limit {
                break None;
            }
            std::thread::sleep(Duration::from_millis(30));
        };
        stop.request();
        stop.request();
        runner.join().expect("the runner ends");
        found.expect("what the test waits for happens within a minute")
    })
}

fn waited(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

#[test]
fn the_agent_gets_the_model_and_effort_of_its_job_and_the_job_token_not_the_human_one() {
    let world = World::new();
    world
        .human
        .change_settings(
            Setting::Model(
                AgentRole::Coder,
                ModelName::try_from("opus".to_owned()).expect("a model"),
            ),
            HUMAN,
        )
        .expect("model");
    world
        .human
        .change_settings(Setting::Effort(AgentRole::Coder, Effort::High), HUMAN)
        .expect("effort");
    world.ready();
    let records = world.records();
    let script = format!(
        "echo \"$1 $2 $3\" > {r}/args; echo \"$MINIFACTORY_TOKEN\" > {r}/token; echo \"$MINIFACTORY_ROLE\" > {r}/role; echo \"$MINIFACTORY_SESSION\" > {r}/session; pwd > {r}/cwd",
        r = records.display()
    );
    let machine = machine(&world.target().url, 2, "\"opus\", \"sonnet\"");
    let agents = agents(&script);
    let stop = Arc::new(Stop::default());
    let serve = Serve {
        machine: &machine,
        agents: &agents,
        targets: vec![world.target()],
        tuning: tuning(),
        spool: world.spool(),
    };
    serving(serve, &stop, || {
        let done = world.job_states().iter().any(|(_, state)| state == "done");
        done.then_some(())
    });
    assert_eq!(
        waited(&records.join("args")).as_deref(),
        Some(format!("opus high {PROMPT}\n")).as_deref()
    );
    let token = waited(&records.join("token")).expect("a token");
    let token = token.trim();
    assert!(!token.is_empty());
    let human_token =
        minifactory_cli::connection::token_for(&world.fixture.served.url).expect("a human token");
    assert_ne!(token, human_token, "the agent got the human's token");
    assert_ne!(
        token, world.runner_token,
        "the agent got the runner's token"
    );
    assert_eq!(waited(&records.join("role")).as_deref(), Some("coder\n"));
    assert!(
        waited(&records.join("session"))
            .expect("a session")
            .starts_with("SES-"),
    );
    assert!(
        waited(&records.join("cwd"))
            .expect("a directory")
            .contains("MIS-0001")
    );
}

#[test]
fn a_pool_of_two_slots_never_runs_more_than_two_sessions_at_once() {
    let world = World::new();
    for _ in 0..10 {
        world.ready();
    }
    let records = world.records();
    let script = format!(
        "echo + >> {r}/log; sleep 0.4; echo - >> {r}/log",
        r = records.display()
    );
    let machine = machine(&world.target().url, 2, "\"sonnet\"");
    let agents = agents(&script);
    let stop = Arc::new(Stop::default());
    let serve = Serve {
        machine: &machine,
        agents: &agents,
        targets: vec![world.target()],
        tuning: tuning(),
        spool: world.spool(),
    };
    // Ten sessions started and ended: the runner took them two at a time.
    serving(serve, &stop, || {
        let log = waited(&records.join("log")).unwrap_or_default();
        (log.matches('-').count() >= 10).then_some(())
    });
    let log = waited(&records.join("log")).expect("a log");
    let (mut running, mut most) = (0_i32, 0_i32);
    for mark in log.lines() {
        running += if mark == "+" { 1 } else { -1 };
        most = most.max(running);
    }
    assert_eq!(most, 2, "{log}");
}

/// The file `path` of `drive` as the server holds it now.
fn on_server(world: &World, drive: DriveId, path: &str) -> Option<Vec<u8>> {
    let mut link = world.human.files_link();
    let load = load_drive(&mut link, drive, SessionId::new(9999), HUMAN, None).expect("a load");
    load.files.get(path).and_then(|file| file.content.clone())
}

#[test]
fn the_watcher_sends_the_drives_while_the_agent_runs_and_the_job_ends_with_its_session_and_log() {
    let world = World::new();
    let (mission, drive, milestone) = world.ready();
    let records = world.records();
    let script = format!(
        "d=$(ls -d .minifactory/drives/*/ | head -1); mkdir -p $d/milestones/{milestone} && echo hello > $d/milestones/{milestone}/note.txt; echo working; while [ ! -f {r}/go ]; do sleep 0.05; done; echo finished",
        r = records.display()
    );
    let machine = machine(&world.target().url, 1, "\"sonnet\"");
    let agents = agents(&script);
    let stop = Arc::new(Stop::default());
    let serve = Serve {
        machine: &machine,
        agents: &agents,
        targets: vec![world.target()],
        tuning: tuning(),
        spool: world.spool(),
    };
    let path = format!("milestones/{milestone}/note.txt");
    let mut sent_while_running = false;
    let mut busy = 0;
    serving(serve, &stop, || {
        if !sent_while_running {
            // The agent is still waiting for `go`: only the watcher beside it can have sent.
            if on_server(&world, drive, &path).as_deref() == Some(b"hello\n".as_slice()) {
                sent_while_running = true;
                busy = world
                    .human
                    .machines()
                    .expect("machines")
                    .iter()
                    .map(|pool| pool.busy)
                    .sum();
                std::fs::write(records.join("go"), "").expect("go");
            }
            return None;
        }
        world
            .job_states()
            .iter()
            .any(|(_, state)| state == "done")
            .then_some(())
    });
    assert!(sent_while_running);
    assert_eq!(
        busy, 1,
        "the pool shows its busy slot while the session runs"
    );
    let sessions = world.human.read_all::<Session>().expect("sessions");
    let session = sessions
        .iter()
        .filter(|entry| entry.snapshot.mission == Some(mission))
        .find(|entry| {
            matches!(
                entry.snapshot.end,
                Some(SessionEnd::Ended {
                    how: Ending::Exited { code: 0 },
                    ..
                })
            )
        })
        .expect("the session of the job, ended");
    let log = world
        .human
        .read_log(session.snapshot.id)
        .expect("a log")
        .unwrap_or_else(|| panic!("the session's log: {sessions:?}"));
    let log = String::from_utf8(log).expect("text");
    assert!(log.contains("working") && log.contains("finished"), "{log}");
}

#[test]
fn the_prompt_is_one_line_naming_the_workspace_readme() {
    let world = World::new();
    world.ready();
    let records = world.records();
    run_one(
        &world,
        &agents(&format!("echo \"$3\" > {r}/prompt", r = records.display())),
    );
    let prompt = waited(&records.join("prompt")).expect("a prompt");
    assert_eq!(prompt.lines().count(), 1, "{prompt:?}");
    assert!(prompt.contains(".minifactory/README.md"), "{prompt:?}");
}

#[cfg(unix)]
#[test]
fn the_agent_finds_its_workspace_and_skill_in_its_worktree_and_none_of_them_on_the_branch() {
    let world = World::new();
    world.ready();
    let records = world.records();
    let script = format!(
        "test -f .minifactory/README.md && echo yes > {r}/readme; ls .claude/skills/*/SKILL.md > {r}/skill; git status --porcelain > {r}/status; git ls-files > {r}/tracked",
        r = records.display()
    );
    let bin = tempfile::tempdir().expect("tempdir");
    run_one(&world, &claude(bin.path(), &script));
    assert_eq!(waited(&records.join("readme")).as_deref(), Some("yes\n"));
    let skill = waited(&records.join("skill")).expect("a skill listing");
    assert!(skill.contains("minifactory-implement-mission"), "{skill}");
    // Out of `git status` and `git add -A`, so out of the commits the coder makes.
    assert_eq!(waited(&records.join("status")).as_deref(), Some(""));
    let tracked = waited(&records.join("tracked")).expect("tracked files");
    assert!(
        !tracked.contains(".minifactory") && !tracked.contains(".claude"),
        "{tracked}"
    );
    // The branch the agent pushed holds neither.
    let pushed = std::process::Command::new("git")
        .args(["ls-tree", "-r", "--name-only", "minifactory/MIS-0001"])
        .current_dir(world.origin.path())
        .output()
        .expect("git runs");
    assert!(pushed.status.success(), "the branch was not pushed");
    let pushed = String::from_utf8(pushed.stdout).expect("text");
    assert!(
        !pushed.contains(".minifactory") && !pushed.contains(".claude"),
        "{pushed}"
    );
}

#[test]
fn an_agent_that_ends_with_a_drive_file_unsynced_leaves_the_job_failed_with_the_refusal_as_its_reason()
 {
    let world = World::new();
    let (mission, _, _) = world.ready();
    let script = "d=$(ls -d .minifactory/drives/*/ | head -1); echo TOKEN=1 > $d.env";
    run_one_ending(&world, &agents(script), "failed");
    assert!(
        world.job_states().iter().all(|(_, state)| state != "done"),
        "{:?}",
        world.job_states()
    );
    let sessions = world.human.read_all::<Session>().expect("sessions");
    let session = sessions
        .iter()
        .find(|entry| entry.snapshot.mission == Some(mission) && entry.snapshot.end.is_some())
        .expect("the session of the job, ended");
    assert!(
        !matches!(
            session.snapshot.end,
            Some(SessionEnd::Ended {
                how: Ending::Exited { code: 0 },
                ..
            })
        ),
        "{:?}",
        session.snapshot.end
    );
    let log = world
        .human
        .read_log(session.snapshot.id)
        .expect("a log")
        .expect("the session's log");
    let log = String::from_utf8(log).expect("text");
    assert!(
        log.contains("cannot finish") && log.contains(".env"),
        "the log does not give the refusal: {log}"
    );
}

#[test]
fn a_session_the_agent_ended_itself_is_not_ended_twice_and_still_gets_the_runners_log() {
    let world = World::new();
    let (mission, _, _) = world.ready();
    let records = world.records();
    let script = format!(
        "echo \"$MINIFACTORY_TOKEN\" > {r}/token; echo \"$MINIFACTORY_SESSION\" > {r}/session; echo agentline; while [ ! -f {r}/go ]; do sleep 0.05; done",
        r = records.display()
    );
    let machine = machine(&world.target().url, 1, "\"sonnet\"");
    let agents = agents(&script);
    let stop = Arc::new(Stop::default());
    let serve = Serve {
        machine: &machine,
        agents: &agents,
        targets: vec![world.target()],
        tuning: tuning(),
        spool: world.spool(),
    };
    let mut ended = false;
    serving(serve, &stop, || {
        if !ended {
            // What `minifactory finish` does with the agent's own token, once its checks pass.
            let (Some(token), Some(session)) = (
                waited(&records.join("token")).filter(|text| text.ends_with('\n')),
                waited(&records.join("session")).filter(|text| text.ends_with('\n')),
            ) else {
                return None;
            };
            let id: SessionId = session.trim().parse().expect("a session id");
            let agent = world.fixture.served.client("demo", token.trim());
            let head = agent
                .read::<Session>(id)
                .expect("read")
                .expect("a session")
                .head;
            let at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| since.as_secs());
            // A heartbeat may move the session between the read and the end: try again.
            let result = agent.end_session(
                id,
                head,
                minifactory_model::SessionEvent::Ended {
                    at: minifactory_model::Timestamp::from_unix_seconds(at),
                    how: Ending::Exited { code: 0 },
                },
                b"",
                Role::Coder,
                Role::Coder,
            );
            if result.is_err() {
                return None;
            }
            ended = true;
            std::fs::write(records.join("go"), "").expect("go");
            return None;
        }
        // The job is done when the agent ends its own session; the runner's log comes after
        // the agent exits, so the test waits for it rather than racing the stop requests.
        let done = world.job_states().iter().any(|(_, state)| state == "done");
        let logged = world
            .human
            .read_all::<Session>()
            .expect("sessions")
            .iter()
            .filter(|entry| entry.snapshot.mission == Some(mission))
            .any(|entry| {
                world
                    .human
                    .read_log(entry.snapshot.id)
                    .is_ok_and(|log| log.is_some())
            });
        (done && logged).then_some(())
    });
    let sessions = world.human.read_all::<Session>().expect("sessions");
    let session = sessions
        .iter()
        .find(|entry| entry.snapshot.mission == Some(mission) && entry.snapshot.end.is_some())
        .expect("the session of the job, ended");
    assert!(matches!(
        session.snapshot.end,
        Some(SessionEnd::Ended {
            how: Ending::Exited { code: 0 },
            ..
        })
    ));
    let log = world
        .human
        .read_log(session.snapshot.id)
        .expect("a log")
        .expect("the runner's log");
    assert!(String::from_utf8_lossy(&log).contains("agentline"));
}

#[test]
fn an_agent_that_did_not_push_its_branch_leaves_the_job_failed() {
    let world = World::new();
    world.ready();
    run_one_ending(&world, &agents_raw("true"), "failed");
}

#[cfg(target_os = "linux")]
fn alive(pid: &str) -> bool {
    Path::new(&format!("/proc/{}", pid.trim())).exists()
}

/// Runs a session that waits for `go` and holds a child of its own, asks the runner to stop
/// `times` and returns the records, the world, the job states and the runner's end.
#[cfg(target_os = "linux")]
fn stopped_with(times: u32) -> (World, PathBuf, Vec<(u64, String)>) {
    let world = World::new();
    world.ready();
    let records = world.records();
    let script = format!(
        "echo $$ > {r}/pid; sleep 30 & echo $! > {r}/child; while [ ! -f {r}/go ]; do sleep 0.05; done",
        r = records.display()
    );
    let machine = machine(&world.target().url, 1, "\"sonnet\"");
    let agents = agents(&script);
    let stop = Arc::new(Stop::default());
    let serve = Serve {
        machine: &machine,
        agents: &agents,
        targets: vec![world.target()],
        tuning: tuning(),
        spool: world.spool(),
    };
    std::thread::scope(|scope| {
        let runner = scope.spawn(|| serve.run(&stop));
        let limit = Instant::now() + Duration::from_secs(60);
        while waited(&records.join("child")).is_none() {
            assert!(Instant::now() < limit, "the agent never started");
            std::thread::sleep(Duration::from_millis(30));
        }
        for _ in 0..times {
            stop.request();
            std::thread::sleep(Duration::from_millis(300));
        }
        if times == 1 {
            // The first request lets the session end: it does when it is told to.
            assert!(!runner.is_finished(), "the runner left a running session");
            std::fs::write(records.join("go"), "").expect("go");
        }
        runner.join().expect("the runner ends");
    });
    let states = world.job_states();
    (world, records, states)
}

#[cfg(target_os = "linux")]
#[test]
fn a_first_request_to_stop_lets_the_session_end_and_leaves_nothing_running() {
    let (_world, records, states) = stopped_with(1);
    assert_eq!(
        states.first().map(|(_, state)| state.as_str()),
        Some("done")
    );
    for name in ["pid", "child"] {
        let pid = waited(&records.join(name)).expect("a pid");
        let limit = Instant::now() + Duration::from_secs(5);
        while alive(&pid) && Instant::now() < limit {
            std::thread::sleep(Duration::from_millis(30));
        }
        assert!(!alive(&pid), "{name} {pid} is still running");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_second_request_ends_the_session_now_and_gives_the_lease_back() {
    let (_world, records, states) = stopped_with(2);
    assert_eq!(
        states.first().map(|(_, state)| state.as_str()),
        Some("queued"),
        "{states:?}"
    );
    for name in ["pid", "child"] {
        let pid = waited(&records.join(name)).expect("a pid");
        let limit = Instant::now() + Duration::from_secs(5);
        while alive(&pid) && Instant::now() < limit {
            std::thread::sleep(Duration::from_millis(30));
        }
        assert!(!alive(&pid), "{name} {pid} is still running");
    }
}

#[test]
fn the_heartbeat_of_the_job_is_a_minute() {
    assert_eq!(
        Tuning::default().heartbeat,
        Duration::from_secs(HEARTBEAT_SECONDS)
    );
}

/// An agent named `claude`, the program a receiver is started for, whose body is `script`.
#[cfg(unix)]
fn claude(dir: &Path, script: &str) -> AgentFile {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join("claude");
    std::fs::write(&path, format!("#!/bin/sh\n{script}\n{PUSH}\n")).expect("a script");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    AgentFile::parse(&format!(
        "[agents.claude]\ncommand = [\"{}\"]\nprompt = \"{{role}} of {{mission}}\"\n",
        path.display()
    ))
    .expect("agents")
}

fn run_one(world: &World, agents: &AgentFile) {
    run_one_ending(world, agents, "done");
}

/// Runs the runner until a job is in `state`.
fn run_one_ending(world: &World, agents: &AgentFile, state: &str) {
    let machine = machine(&world.target().url, 1, "\"sonnet\"");
    let stop = Arc::new(Stop::default());
    let serve = Serve {
        machine: &machine,
        agents,
        targets: vec![world.target()],
        tuning: tuning(),
        spool: world.spool(),
    };
    serving(serve, &stop, || {
        let done = world.job_states().iter().any(|(_, seen)| seen == state);
        done.then_some(())
    });
}

fn spooled(world: &World) -> Vec<minifactory_events::Event> {
    let dir = world.spool().join("demo");
    minifactory_events::spool::closed(&dir)
        .expect("a spool")
        .iter()
        .flat_map(|file| minifactory_events::spool::read(file).expect("a file"))
        .collect()
}

#[cfg(unix)]
#[test]
fn a_claude_session_spools_its_events_and_records_the_sums_as_its_cost() {
    let world = World::new();
    world.ready();
    let records = world.records();
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../minifactory-events/tests/fixtures");
    let script = format!(
        "echo \"$OTEL_EXPORTER_OTLP_ENDPOINT\" > {r}/endpoint; echo \"$MINIFACTORY_SESSION\" >> {r}/session; for f in otlp-logs-1.json otlp-logs-2.json; do curl -sSi --noproxy '*' -X POST -H 'Content-Type: application/json' --data-binary @{f}/$f \"$OTEL_EXPORTER_OTLP_ENDPOINT/v1/logs\" >> {r}/curl 2>&1; done",
        r = records.display(),
        f = fixtures.display()
    );
    let bin = tempfile::tempdir().expect("tempdir");
    run_one(&world, &claude(bin.path(), &script));

    // The runner may start a second job of the mission before the test stops it: the first
    // session is the one whose end the test saw.
    let session = waited(&records.join("session")).expect("a session");
    let session = session.lines().next().expect("a first session").to_owned();
    let all = spooled(&world);
    assert!(
        !all.is_empty(),
        "nothing was spooled: {:?}",
        waited(&records.join("curl"))
    );
    let events: Vec<_> = all
        .into_iter()
        .filter(|event| event.session.as_deref() == Some(session.as_str()))
        .collect();
    assert!(!events.is_empty(), "no event of {session}");
    let sums = minifactory_events::session_cost::cost_of(&events).expect("a cost");
    assert!(sums.input_tokens + sums.output_tokens > 0, "{sums:?}");
    let id: minifactory_model::SessionId = session.parse().expect("a session id");
    let recorded = world
        .human
        .read::<Session>(id)
        .expect("read")
        .expect("a session")
        .snapshot
        .cost;
    assert_eq!(recorded, Some(sums));
}

/// The usage records of the spooled events, with the raw data of each.
fn usage_spooled(world: &World) -> Vec<(minifactory_model::usage::UsageRecord, serde_json::Value)> {
    spooled(world)
        .iter()
        .filter(|event| event.kind == minifactory_model::usage::USAGE_RECORDED)
        .map(|event| {
            let data = event.data.clone().expect("data");
            (
                serde_json::from_value(data.clone()).expect("a record"),
                data,
            )
        })
        .collect()
}

#[cfg(unix)]
#[test]
fn a_session_on_a_subscription_account_writes_records_stamped_with_it() {
    let world = World::new();
    world.ready();
    let records = world.records();
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../minifactory-events/tests/fixtures");
    let script = format!(
        "echo \"$MINIFACTORY_SESSION\" >> {r}/session; for f in otlp-logs-1.json otlp-logs-2.json; do curl -sSi --noproxy '*' -X POST -H 'Content-Type: application/json' --data-binary @{f}/$f \"$OTEL_EXPORTER_OTLP_ENDPOINT/v1/logs\" >> {r}/curl 2>&1; done",
        r = records.display(),
        f = fixtures.display()
    );
    let bin = tempfile::tempdir().expect("tempdir");
    run_one(&world, &claude(bin.path(), &script));

    // A second job may start before the test stops the runner: only the first session counts.
    let session = waited(&records.join("session")).expect("a session");
    let session = session.lines().next().expect("a first session").to_owned();
    let usage: Vec<_> = usage_spooled(&world)
        .into_iter()
        .filter(|(record, _)| record.session == session)
        .collect();
    assert!(!usage.is_empty(), "no usage record was spooled");
    for (record, data) in &usage {
        assert_eq!(record.account.as_deref(), Some("max"));
        assert_eq!(record.provider, "anthropic");
        assert!(
            record.job.is_some() && record.mission.is_some(),
            "{record:?}"
        );
        assert!(data.get("reported_nothing").is_none());
        // A fast request is reported metered; every other takes the account's billing.
        if record.billing_source == minifactory_model::usage::BillingSource::Account {
            assert_eq!(
                record.billing,
                minifactory_model::usage::Billing::Subscription
            );
        }
    }
    assert!(usage.iter().any(
        |(record, _)| record.billing_source == minifactory_model::usage::BillingSource::Account
    ));
    // The session's cost is the sum of its records.
    let id: minifactory_model::SessionId = session.parse().expect("a session id");
    let recorded = world
        .human
        .read::<Session>(id)
        .expect("read")
        .expect("a session")
        .snapshot
        .cost
        .expect("a cost");
    let summed = minifactory_model::usage::session_cost(usage.iter().map(|(record, _)| record))
        .expect("records");
    assert_eq!(recorded.input_tokens, summed.input_tokens);
    assert_eq!(recorded.output_tokens, summed.output_tokens);
}

#[cfg(unix)]
#[test]
fn a_session_that_exports_nothing_leaves_one_zero_record_flagged_reported_nothing() {
    let world = World::new();
    world.ready();
    let bin = tempfile::tempdir().expect("tempdir");
    run_one(&world, &claude(bin.path(), "true"));
    // Each session that ended leaves exactly one record: a second job may have started.
    let usage = usage_spooled(&world);
    assert!(!usage.is_empty());
    for (record, _) in &usage {
        let of_session = usage.iter().filter(|(r, _)| r.session == record.session);
        assert_eq!(of_session.count(), 1, "{usage:?}");
    }
    let (record, data) = &usage[0];
    assert_eq!(record.tokens.total(), 0);
    assert_eq!(record.account.as_deref(), Some("max"));
    assert_eq!(
        record.billing,
        minifactory_model::usage::Billing::Subscription
    );
    assert_eq!(data["reported_nothing"], serde_json::json!(true));
}

#[cfg(unix)]
#[test]
fn another_agent_gets_no_receiver_and_its_session_ends_normally() {
    let world = World::new();
    world.ready();
    let records = world.records();
    let script = format!(
        "echo \"[$OTEL_EXPORTER_OTLP_ENDPOINT$CLAUDE_CODE_ENABLE_TELEMETRY]\" > {r}/env",
        r = records.display()
    );
    run_one(&world, &agents(&script));
    assert_eq!(waited(&records.join("env")).as_deref(), Some("[]\n"));
    // It exported nothing, so its only record is the zero one.
    assert!(
        spooled(&world)
            .iter()
            .all(|event| event.kind == minifactory_model::usage::USAGE_RECORDED)
    );
}

#[cfg(unix)]
#[test]
fn the_port_of_a_receiver_refuses_connections_once_its_session_ended() {
    let world = World::new();
    world.ready();
    let records = world.records();
    let script = format!(
        "echo \"$OTEL_EXPORTER_OTLP_ENDPOINT\" > {r}/endpoint",
        r = records.display()
    );
    let bin = tempfile::tempdir().expect("tempdir");
    run_one(&world, &claude(bin.path(), &script));
    let endpoint = waited(&records.join("endpoint")).expect("an endpoint");
    let address = endpoint.trim().trim_start_matches("http://");
    assert!(
        std::net::TcpStream::connect(address).is_err(),
        "{address} still listens"
    );
}

impl World {
    /// A bug the reviewer's session wrote, waiting in triage.
    fn bug_in_triage(&self, title: &str) -> minifactory_model::TicketId {
        use minifactory_model::note::{Actor, Effort as Size, Evidence, NoteAuthor, NoteScope};
        use minifactory_model::{Properties, Source, Ticket, TicketType};
        let id = self
            .human
            .allocate_ticket(TicketType::Bug)
            .expect("a ticket id");
        let ticket = Ticket::write(
            id,
            title,
            "It breaks.",
            NoteScope::Project,
            NoteAuthor {
                role: Role::Reviewer,
                session: Some(SessionId::new(3)),
            },
            None,
            Vec::new(),
            minifactory_model::note::Priority::High,
            Source::Agent {
                role: Role::Reviewer,
                session: SessionId::new(3),
            },
            Properties::Bug {
                severity: minifactory_model::note::Severity::High,
                effort: Size::S,
                evidence: Evidence::Reproduced,
                actor: Actor::NormalUse,
            },
            minifactory_model::Timestamp::from_unix_seconds(10),
        )
        .expect("a ticket");
        self.human
            .append::<Ticket>(id, None, &Record::Created(ticket), Role::Reviewer)
            .expect("written");
        id
    }
}

#[test]
fn a_triage_job_runs_in_a_scratch_folder_with_the_project_pack_and_ends() {
    let world = World::new();
    let ticket = world.bug_in_triage("A defect");
    world
        .human
        .release(&minifactory_protocol::Release {
            missions: Vec::new(),
            triage: true,
        })
        .expect("released");
    let records = world.records();
    let script = format!(
        "pwd > {r}/cwd; echo \"$MINIFACTORY_ROLE\" > {r}/role; ls .minifactory/tickets > {r}/tickets; test -f .minifactory/README.md && echo yes > {r}/readme; git rev-parse --show-toplevel > {r}/toplevel 2>/dev/null; true",
        r = records.display()
    );
    run_one(&world, &agents_raw(&script));
    assert_eq!(waited(&records.join("role")).as_deref(), Some("triage\n"));
    assert_eq!(waited(&records.join("readme")).as_deref(), Some("yes\n"));
    let listed = waited(&records.join("tickets")).expect("the tickets folder");
    assert!(listed.contains(&format!("{ticket}.md")), "{listed}");
    // A scratch folder: no worktree of a mission, no repository at all.
    let cwd = waited(&records.join("cwd")).expect("a directory");
    assert!(!cwd.contains("MIS-"), "{cwd}");
    assert!(
        waited(&records.join("toplevel")).is_none_or(|top| top.trim().is_empty()),
        "the scratch folder is inside a repository"
    );
    // The job ended with its session, which belongs to the project.
    let sessions = world.human.read_all::<Session>().expect("sessions");
    let session = sessions
        .iter()
        .find(|entry| entry.snapshot.role == Role::Triage)
        .expect("the triage session");
    assert_eq!(session.snapshot.mission, None);
    assert!(matches!(
        session.snapshot.end,
        Some(SessionEnd::Ended {
            how: Ending::Exited { code: 0 },
            ..
        })
    ));
    // The scratch folder is gone with the session.
    assert!(!std::path::Path::new(cwd.trim()).exists(), "{cwd}");
}
