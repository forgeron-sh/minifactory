//! MIS-0021 milestone 2: `run` records each session it launches (DEC-0016): created
//! before the agent, a heartbeat at the interval, the end however it stops, pushed to
//! the authority when there is one, and a second running session of a role refused.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use minifactory_model::{
    Ending, MissionId, Role, Session, SessionEnd, SessionEvent, SessionId, Timestamp,
};
use minifactory_store::Record;

use crate::common::*;
use crate::run::{CODER, PROMPT, Setup};

/// The setup of `run`'s tests, with a heartbeat every second.
fn sessioned() -> Setup {
    let setup = Setup::new();
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = {PROMPT:?}\nheartbeat_seconds = 1\n",
        setup.agent()
    ));
    setup
}

fn ses(number: u32) -> SessionId {
    format!("SES-{number:04}").parse().unwrap()
}

fn mis1() -> MissionId {
    "MIS-0001".parse().unwrap()
}

/// Every session of the repository, in identifier order.
fn sessions(setup: &Setup) -> Vec<Session> {
    let store = setup.repo.store();
    store
        .list::<SessionId>()
        .unwrap()
        .ids
        .into_iter()
        .map(|id| store.read::<Session>(id).unwrap().unwrap().snapshot)
        .collect()
}

/// How many heartbeats the session's ref holds.
fn heartbeats(setup: &Setup, id: SessionId) -> usize {
    setup
        .repo
        .store()
        .history::<Session>(id)
        .unwrap()
        .into_iter()
        .filter(|record| matches!(record, Record::Event(SessionEvent::Heartbeat { .. })))
        .count()
}

fn end_of(session: &Session) -> Option<Ending> {
    match session.end {
        Some(SessionEnd::Ended { how, .. }) => Some(how),
        Some(SessionEnd::Lost { .. }) | None => None,
    }
}

/// `run`'s own JSON value: the last line, after whatever the agent printed.
fn last_json(run: &Run) -> serde_json::Value {
    serde_json::from_str(run.stdout.lines().last().unwrap()).unwrap()
}

fn path(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// Waits until `file` exists, at most twenty seconds.
fn wait_for(file: &Path) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !file.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(file.exists(), "{} never appeared", file.display());
}

#[test]
fn a_run_records_one_session_that_ends_with_the_agents_code() {
    for code in [0, 5] {
        let setup = sessioned();
        let seen = setup.repo.outside().join("seen");
        let exit = code.to_string();
        let mut args = CODER.to_vec();
        args.push("--json");
        let run = setup.run_with(
            &setup.repo.path,
            None,
            &[("AGENT_SESSION", path(&seen)), ("AGENT_EXIT", &exit)],
            &args,
        );
        assert_eq!(run.code, code, "{}", run.stderr);
        assert_eq!(run.stderr, "", "{code}");
        // The agent saw its identifier, and its session was in the refs before it started.
        let seen = std::fs::read_to_string(&seen).unwrap();
        assert_eq!(
            seen.lines().collect::<Vec<_>>(),
            ["SES-0001", "refs/minifactory/sessions/SES-0001"],
            "{code}"
        );
        let all = sessions(&setup);
        assert_eq!(all.len(), 1, "{code}: {all:?}");
        let session = &all[0];
        assert_eq!(session.id, ses(1));
        assert_eq!(session.mission, mis1());
        assert_eq!(session.role, Role::Coder);
        assert!(!session.host.is_empty());
        assert_eq!(session.interval_seconds, 1);
        assert_eq!(end_of(session), Some(Ending::Exited { code }), "{code}");
        let json = last_json(&run);
        assert_eq!(json["session"], "SES-0001", "{json}");
        assert_eq!(json["status"], code, "{json}");
    }
}

#[test]
fn an_agent_of_three_seconds_leaves_at_least_two_heartbeats() {
    let setup = sessioned();
    let waiting = setup.repo.outside().join("waiting");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_WAIT", path(&waiting))],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("waited"));
    let count = heartbeats(&setup, ses(1));
    assert!(count >= 2, "{count} heartbeats");
    let session = &sessions(&setup)[0];
    assert!(session.last_heartbeat > session.started_at, "{session:?}");
    assert_eq!(end_of(session), Some(Ending::Exited { code: 0 }));
}

#[test]
fn a_timeout_ends_the_session_timed_out() {
    let setup = sessioned();
    let hang = setup.repo.outside().join("hang");
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "1", "--json"]);
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_HANG", path(&hang))],
        &args,
    );
    assert_eq!(run.code, 124, "{}", run.stderr);
    let all = sessions(&setup);
    assert_eq!(all.len(), 1);
    assert_eq!(end_of(&all[0]), Some(Ending::TimedOut));
    assert_eq!(last_json(&run)["session"], "SES-0001");
}

#[test]
fn a_launch_that_fails_still_ends_the_session() {
    let setup = sessioned();
    let missing = setup.repo.outside().join("no-such-agent");
    setup.config(&format!(
        "command = [{:?}]\nprompt = {PROMPT:?}\nheartbeat_seconds = 1\n",
        path(&missing)
    ));
    let run = setup.run(&CODER);
    let line = run.assert_one_line_error();
    assert!(line.contains("cannot launch"), "{line}");
    let all = sessions(&setup);
    assert_eq!(all.len(), 1, "{all:?}");
    assert!(
        matches!(all[0].end, Some(SessionEnd::Ended { .. })),
        "{:?}",
        all[0]
    );
}

/// `run` for the coder in the background, its agent touching `started` and then
/// sleeping a minute.
fn run_in_background(setup: &Setup, started: &Path) -> Child {
    Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .envs(setup.config_env())
        .env("AGENT_MARK", started)
        .env("AGENT_SLEEP", "60")
        .args(CODER)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

#[test]
fn a_second_run_while_one_runs_is_refused_and_writes_nothing() {
    let setup = sessioned();
    let started = setup.repo.outside().join("first-started");
    let first = run_in_background(&setup, &started);
    wait_for(&started);
    let counter = setup
        .repo
        .git(&["rev-parse", "refs/minifactory/counters/sessions"]);
    for args in [
        &CODER[..],
        &["run", "MIS-0001", "coder", "--lane", "full", "--json"][..],
    ] {
        let run = setup.run(args);
        let line = run.assert_one_line_error();
        assert!(line.contains("SES-0001"), "{line}");
        assert!(line.contains("running"), "{line}");
        assert!(!setup.ran(), "the second agent ran: {line}");
        let ids: Vec<SessionId> = sessions(&setup).iter().map(|s| s.id).collect();
        assert_eq!(ids, [ses(1)]);
        assert_eq!(
            setup
                .repo
                .git(&["rev-parse", "refs/minifactory/counters/sessions"]),
            counter
        );
    }
    // A forwarded termination ends the first one, recorded as interrupted.
    let killed = Command::new("kill")
        .args(["-TERM", &first.id().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let output = first.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(143), "{output:?}");
    assert_eq!(end_of(&sessions(&setup)[0]), Some(Ending::Interrupted));
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[test]
fn a_stale_session_is_recorded_lost_and_the_run_launches() {
    let setup = sessioned();
    let store = setup.repo.store();
    let id = store.allocate::<SessionId>().unwrap();
    let old = Timestamp::from_unix_seconds(unix_now() - 10_000);
    let stale = Session::start(id, mis1(), Role::Coder, "dead-box", old, 300).unwrap();
    store
        .append::<Session>(id, None, &Record::Created(stale))
        .unwrap();
    let run = setup.run(&CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(setup.ran());
    let all = sessions(&setup);
    assert_eq!(all.len(), 2, "{all:?}");
    let Some(SessionEnd::Lost { at }) = all[0].end else {
        panic!("not lost: {:?}", all[0]);
    };
    assert!(at <= all[1].started_at, "{all:?}");
    assert_eq!(end_of(&all[1]), Some(Ending::Exited { code: 0 }));
}

/// A bare repository outside the setup's, named `origin` and recorded as the authority.
fn with_authority(setup: &Setup, reachable: bool) -> PathBuf {
    let bare = setup.repo.outside().join("authority.git");
    if reachable {
        std::fs::create_dir_all(&bare).unwrap();
        git(&bare, &["init", "-q", "--bare"]);
    }
    setup.repo.git(&["remote", "add", "origin", path(&bare)]);
    step(&setup.repo.path, &["init", "--authority", "origin"]);
    bare
}

#[test]
fn with_an_authority_the_session_reaches_it() {
    let setup = sessioned();
    let bare = with_authority(&setup, true);
    let seen = setup.repo.outside().join("seen");
    let waiting = setup.repo.outside().join("waiting");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_SESSION", path(&seen)),
            ("AGENT_AUTHORITY", path(&bare)),
            ("AGENT_WAIT", path(&waiting)),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    // The creation was there before the agent started.
    let seen = std::fs::read_to_string(&seen).unwrap();
    assert!(
        seen.lines()
            .any(|line| line == "authority refs/minifactory/sessions/SES-0001"),
        "{seen}"
    );
    // The heartbeats and the end too: the authority's ref is the local one.
    let reference = "refs/minifactory/sessions/SES-0001";
    assert_eq!(
        git(&bare, &["rev-parse", reference]),
        setup.repo.git(&["rev-parse", reference])
    );
    assert!(heartbeats(&setup, ses(1)) >= 2);
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 0 })
    );
}

#[test]
fn an_unreachable_authority_warns_once_and_the_agent_runs_to_its_end() {
    let setup = sessioned();
    with_authority(&setup, false);
    let waiting = setup.repo.outside().join("waiting");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_WAIT", path(&waiting)), ("AGENT_EXIT", "5")],
        &CODER,
    );
    assert_eq!(run.code, 5, "{}", run.stderr);
    assert!(run.stdout.contains("waited"), "{}", run.stdout);
    let lines: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(lines.len(), 1, "{:?}", run.stderr);
    assert!(lines[0].contains("origin"), "{}", lines[0]);
    assert!(lines[0].contains("SES-0001"), "{}", lines[0]);
    // Every write was still made here.
    assert!(heartbeats(&setup, ses(1)) >= 2);
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 5 })
    );
}

#[test]
fn a_dry_run_writes_no_session() {
    let setup = sessioned();
    let before = Pair::refs(&setup.repo.path);
    let mut args = CODER.to_vec();
    args.push("--dry-run");
    let run = setup.run(&args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(!setup.ran());
    assert_eq!(Pair::refs(&setup.repo.path), before);
    assert!(sessions(&setup).is_empty());
}

// MIS-0021 fix round 1: the time `run` spends recording the session is not the agent's.

/// An authority whose push waits three seconds, then fails: an ssh remote that does not
/// answer, as from a laptop offline.
fn with_slow_authority(setup: &Setup) {
    setup.repo.git(&[
        "remote",
        "add",
        "origin",
        "ssh://unreachable.invalid/repo.git",
    ]);
    setup
        .repo
        .git(&["config", "core.sshCommand", "sleep 3; false"]);
    step(&setup.repo.path, &["init", "--authority", "origin"]);
}

#[test]
fn a_slow_creation_push_does_not_time_out_an_agent_that_exits() {
    let setup = sessioned();
    with_slow_authority(&setup);
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "2"]);
    let run = setup.run_with(&setup.repo.path, None, &[("AGENT_EXIT", "5")], &args);
    assert_eq!(run.code, 5, "{}", run.stderr);
    assert_eq!(run.stderr.trim_end().lines().count(), 1, "{:?}", run.stderr);
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 5 })
    );
}

#[test]
fn an_agent_that_exits_during_a_heartbeat_push_ends_exited() {
    let setup = sessioned();
    with_slow_authority(&setup);
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "4"]);
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_PAUSE", "1.5"), ("AGENT_EXIT", "5")],
        &args,
    );
    assert_eq!(run.code, 5, "{}", run.stderr);
    assert!(heartbeats(&setup, ses(1)) >= 1);
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 5 })
    );
}

#[test]
fn an_agent_that_exits_while_the_store_lock_is_held_ends_exited() {
    let setup = sessioned();
    let started = setup.repo.outside().join("started");
    let child = Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .envs(setup.config_env())
        .env("AGENT_MARK", &started)
        .env("AGENT_PAUSE", "1.5")
        .env("AGENT_EXIT", "5")
        .args(CODER)
        .args(["--timeout", "2"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for(&started);
    // The lock another writer of this repository holds, taken as run takes it, over the
    // first heartbeat and past the agent's exit and its deadline.
    let store = setup.repo.store();
    let writer = store.writer().unwrap();
    std::thread::sleep(Duration::from_secs(3));
    drop(writer);
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(5), "{output:?}");
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 5 })
    );
}

#[test]
fn a_slow_authority_still_lets_the_timeout_stop_a_hanging_agent() {
    let setup = sessioned();
    with_slow_authority(&setup);
    let hang = setup.repo.outside().join("hang");
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "2"]);
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_HANG", path(&hang))],
        &args,
    );
    assert_eq!(run.code, 124, "{}", run.stderr);
    assert_eq!(end_of(&sessions(&setup)[0]), Some(Ending::TimedOut));
}
