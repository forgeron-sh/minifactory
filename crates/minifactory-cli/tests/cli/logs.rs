//! MIS-0059 milestone 3: `minifactory logs` prints the last lines of a session's log, or
//! of the latest session of a mission (DEC-0038), and follows it while the session runs.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use minifactory_cli::state::Store;
use minifactory_model::{Ending, MissionId, Role, Session, SessionEvent, SessionId};
use minifactory_store::Record;

use crate::common::*;

const INTERVAL: u64 = 300;

/// A session of `mission` started at `started` seconds, running or ended.
fn session(store: &Store, mission: MissionId, started: u64, ended: bool) -> SessionId {
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let definition =
        Session::start(id, mission, Role::Coder, "laptop", at(started), INTERVAL).unwrap();
    let head = store
        .append::<Session>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    if ended {
        end(store, id, started + 10, head);
    }
    id
}

fn end(store: &Store, id: SessionId, when: u64, head: minifactory_cli::state::Head) {
    store
        .append::<Session>(
            id,
            Some(head),
            &Record::Event(SessionEvent::Ended {
                at: at(when),
                how: Ending::Exited { code: 0 },
            }),
            HUMAN_ACTOR,
        )
        .unwrap();
}

fn log_path(repo: &Repo, id: &str) -> PathBuf {
    repo.path
        .join(".git/minifactory/sessions")
        .join(format!("{id}.log"))
}

fn write_log(repo: &Repo, id: &str, text: &str) {
    let path = log_path(repo, id);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn numbered(count: usize) -> String {
    (1..=count).map(|n| format!("line {n}\n")).collect()
}

/// MIS-0001 with one ended session whose log holds twelve lines.
fn one_session() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = self::mission(&store, "Logs", 1);
    session(&store, mission, 1_000, true);
    write_log(&repo, "SES-0001", &numbered(12));
    repo
}

#[test]
fn the_last_ten_lines_of_a_session_are_printed_by_default() {
    let repo = one_session();
    let run = repo.run(&["logs", "SES-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let expected: String = (3..=12).map(|n| format!("line {n}\n")).collect();
    assert_eq!(run.stdout, expected);
    assert_eq!(run.stderr, "");
}

#[test]
fn n_sets_how_many_lines_and_more_than_there_are_prints_all() {
    let repo = one_session();
    let run = repo.run(&["logs", "SES-0001", "-n", "2"]);
    assert_eq!(run.stdout, "line 11\nline 12\n");
    let run = repo.run(&["logs", "SES-0001", "-n", "50"]);
    assert_eq!(run.stdout, numbered(12));
}

#[test]
fn a_last_line_without_a_newline_is_printed() {
    let repo = one_session();
    write_log(&repo, "SES-0001", "a\nb\nc");
    let run = repo.run(&["logs", "SES-0001", "-n", "2"]);
    assert_eq!(run.stdout, "b\nc\n");
}

#[test]
fn a_mission_stands_for_its_latest_session_by_start() {
    let repo = Repo::new();
    let store = repo.store();
    let (first, _) = mission(&store, "Logs", 1);
    let (other, _) = mission(&store, "Elsewhere", 1);
    // SES-0001 starts after SES-0002: the latest is by start, not by number.
    session(&store, first, 2_000, true);
    session(&store, first, 1_000, true);
    session(&store, other, 3_000, true);
    write_log(&repo, "SES-0001", "late\n");
    write_log(&repo, "SES-0002", "early\n");
    write_log(&repo, "SES-0003", "elsewhere\n");
    let run = repo.run(&["logs", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout, "late\n");
}

#[test]
fn a_session_with_no_log_says_so_and_names_board() {
    let repo = one_session();
    std::fs::remove_file(log_path(&repo, "SES-0001")).unwrap();
    for id in ["SES-0001", "MIS-0001"] {
        let run = repo.run(&["logs", id]);
        assert_eq!(run.code, 1, "{id}");
        assert_eq!(run.stdout, "");
        let line = run.assert_one_line_error();
        assert!(
            line.contains("SES-0001") && line.contains("no log"),
            "{line}"
        );
        assert!(line.contains("minifactory show MIS-0001"), "{line}");
    }
}

#[test]
fn a_mission_with_no_session_says_so_and_names_board() {
    let repo = Repo::new();
    mission(&repo.store(), "Logs", 1);
    let run = repo.run(&["logs", "MIS-0001"]);
    assert_eq!(run.code, 1);
    let line = run.assert_one_line_error();
    assert!(
        line.contains("MIS-0001") && line.contains("no session"),
        "{line}"
    );
    assert!(line.contains("minifactory show MIS-0001"), "{line}");
}

#[test]
fn another_kind_of_identifier_is_refused_with_a_fix() {
    let repo = one_session();
    for id in ["DRV-0001", "DEC-0001", "QST-0001"] {
        let run = repo.run(&["logs", id]);
        assert_eq!(run.code, 1, "{id}");
        let line = run.assert_one_line_error();
        assert!(line.contains(id), "{line}");
        assert!(line.contains("SES-") && line.contains("MIS-"), "{line}");
    }
}

#[test]
fn follow_on_an_ended_session_prints_the_last_lines_and_returns_at_once() {
    let repo = one_session();
    let started = Instant::now();
    let run = repo.run(&["logs", "SES-0001", "-f", "-n", "3"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout, "line 10\nline 11\nline 12\n");
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn follow_prints_what_is_appended_then_what_remains_when_the_session_ends() {
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = mission(&store, "Logs", 1);
    // Started now: a session whose last heartbeat is old is stale, and `-f` stops on it.
    let started = now_seconds();
    let id = session(&store, mission, started, false);
    write_log(&repo, "SES-0001", "first\n");
    let mut child = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .args(["logs", "SES-0001", "-f"])
        .current_dir(&repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1_200));
    assert!(
        child.try_wait().unwrap().is_none(),
        "it returned while the session runs"
    );
    append(&repo, "second\nthird");
    std::thread::sleep(Duration::from_millis(1_200));
    append(&repo, "\nlast\n");
    let head = store.head(id).unwrap().unwrap();
    end(&store, id, started + 100, head);
    let output = wait(child);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "first\nsecond\nthird\nlast\n"
    );
}

fn now_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[test]
fn follow_on_a_stale_session_prints_its_lines_warns_once_and_returns() {
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = self::mission(&store, "Logs", 1);
    // The last heartbeat is far older than three intervals, and no end is recorded.
    let id = session(&store, mission, 1_000, false);
    write_log(&repo, "SES-0001", &numbered(5));
    let head = store.head(id).unwrap();
    let mut command = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"));
    command
        .args(["logs", "SES-0001", "-f", "-n", "3"])
        .current_dir(&repo.path)
        .env_remove("MINIFACTORY_ROLE");
    let started = Instant::now();
    let output = output_with_deadline(
        &mut command,
        "logs -f did not return on a stale session",
        Duration::from_secs(20),
    );
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "line 3\nline 4\nline 5\n"
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("SES-0001"), "{stderr}");
    // It reads and never writes: the session is not recorded lost.
    assert_eq!(store.head(id).unwrap(), head);
    assert!(
        store
            .read::<Session>(id)
            .unwrap()
            .unwrap()
            .snapshot
            .end
            .is_none()
    );
}

#[test]
fn follow_prints_what_a_stale_session_appended_before_it_returned() {
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = self::mission(&store, "Logs", 1);
    session(&store, mission, 1_000, false);
    write_log(&repo, "SES-0001", "a\nb\nlast with no newline");
    let mut command = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"));
    command
        .args(["logs", "SES-0001", "-f"])
        .current_dir(&repo.path)
        .env_remove("MINIFACTORY_ROLE");
    let output = output_with_deadline(
        &mut command,
        "logs -f did not return on a stale session",
        Duration::from_secs(20),
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "a\nb\nlast with no newline\n"
    );
}

fn append(repo: &Repo, text: &str) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(log_path(repo, "SES-0001"))
        .unwrap();
    file.write_all(text.as_bytes()).unwrap();
}

fn wait(child: std::process::Child) -> std::process::Output {
    wait_with_deadline(
        child,
        "logs -f did not return after the session ended",
        Duration::from_secs(20),
    )
}

#[test]
fn json_gives_the_session_the_path_and_the_lines() {
    let repo = one_session();
    let run = repo.run(&["--json", "logs", "MIS-0001", "-n", "2"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    assert_eq!(json["session"], "SES-0001");
    assert_eq!(json["lines"], serde_json::json!(["line 11", "line 12"]));
    let path = json["path"].as_str().unwrap();
    assert!(
        Path::new(path).ends_with(".git/minifactory/sessions/SES-0001.log"),
        "{path}"
    );
}

#[test]
fn json_with_follow_is_refused() {
    let repo = one_session();
    let run = repo.run(&["--json", "logs", "SES-0001", "-f"]);
    assert_eq!(run.code, 1);
    assert!(
        run.stderr.contains("--follow") || run.stderr.contains("-f"),
        "{}",
        run.stderr
    );
    assert!(run.stdout.contains("error"), "{}", run.stdout);
}

#[test]
fn logs_is_a_read_command_an_agent_may_run() {
    let repo = one_session();
    let run = run_as(&repo.path, "coder", &["logs", "SES-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
}

/// Keeps `text` as the log of `SES-0001` in the store, as `run` does when a session ends.
fn keep(repo: &Repo, text: &str) {
    repo.store()
        .write_log("SES-0001".parse().unwrap(), text.as_bytes(), Role::Coder)
        .unwrap();
}

/// MIS-0001 with one ended session whose log is only in the store.
fn stored_only() -> Repo {
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = self::mission(&store, "Logs", 1);
    session(&store, mission, 1_000, true);
    keep(&repo, &numbered(12));
    repo
}

#[test]
fn the_log_is_read_from_the_store_when_the_file_is_not_on_this_machine() {
    let repo = stored_only();
    for id in ["SES-0001", "MIS-0001"] {
        let run = repo.run(&["logs", id]);
        assert_eq!(run.code, 0, "{id}: {}", run.stderr);
        let expected: String = (3..=12).map(|n| format!("line {n}\n")).collect();
        assert_eq!(run.stdout, expected);
        assert_eq!(run.stderr, "");
    }
    let run = repo.run(&["logs", "SES-0001", "-n", "2"]);
    assert_eq!(run.stdout, "line 11\nline 12\n");
    let run = repo.run(&["logs", "SES-0001", "-n", "50"]);
    assert_eq!(run.stdout, numbered(12));
}

#[test]
fn the_local_file_wins_over_the_store() {
    let repo = stored_only();
    write_log(&repo, "SES-0001", "local\n");
    let run = repo.run(&["logs", "SES-0001"]);
    assert_eq!(run.stdout, "local\n");
}

#[test]
fn follow_on_a_session_with_only_the_ref_prints_its_last_lines_and_exits() {
    // Not ended: with the file, `-f` would wait. Nothing more is appended here.
    let repo = Repo::new();
    let store = repo.store();
    let (mission, _) = self::mission(&store, "Logs", 1);
    session(&store, mission, 1_000, false);
    keep(&repo, &numbered(12));
    let started = Instant::now();
    let run = repo.run(&["logs", "SES-0001", "-f", "-n", "3"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout, "line 10\nline 11\nline 12\n");
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn json_says_where_the_log_came_from() {
    let repo = stored_only();
    let json = repo.run(&["--json", "logs", "SES-0001", "-n", "2"]).json();
    assert_eq!(json["source"], "store");
    assert_eq!(json["session"], "SES-0001");
    assert_eq!(json["lines"], serde_json::json!(["line 11", "line 12"]));
    assert_eq!(json["path"], serde_json::Value::Null);
    write_log(&repo, "SES-0001", "local\n");
    let json = repo.run(&["--json", "logs", "SES-0001"]).json();
    assert_eq!(json["source"], "file");
    assert!(json["path"].as_str().unwrap().ends_with("SES-0001.log"));
}

#[test]
fn a_session_with_neither_file_nor_ref_has_no_log_as_before() {
    let repo = stored_only();
    // Another session of the mission, with nothing kept.
    let store = repo.store();
    session(&store, MissionId::new(1), 2_000, true);
    let run = repo.run(&["logs", "SES-0002"]);
    assert_eq!(run.code, 1);
    let line = run.assert_one_line_error();
    assert!(
        line.contains("SES-0002") && line.contains("no log"),
        "{line}"
    );
}

/// A session run in one clone, its log read in another after `sync` (DEC-0039).
#[test]
fn a_clone_that_synced_reads_the_log_of_a_session_run_in_another_clone() {
    use crate::run::{CODER, Setup};
    let setup = Setup::new();
    let bare = setup.repo.outside().join("authority.git");
    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    setup
        .repo
        .git(&["remote", "add", "origin", bare.to_str().unwrap()]);
    step(&setup.repo.path, &["init", "--authority", "origin"]);
    // The other clone is initialised before the session runs: `init` fetches what the
    // authority holds (MIS-0090), so a clone initialised after it would hold the log
    // before any `sync`.
    let other = setup.repo.outside().join("other");
    git(
        &setup.repo.outside(),
        &[
            "clone",
            "-q",
            bare.to_str().unwrap(),
            other.to_str().unwrap(),
        ],
    );
    let init = run_in(&other, &["init", "--authority", "origin"]);
    assert_eq!(init.code, 0, "{}", init.stderr);
    let run = setup.run_with(&setup.repo.path, None, &[("AGENT_STDIO", "1")], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let written = std::fs::read_to_string(
        setup
            .repo
            .path
            .join(".git/minifactory/sessions/SES-0001.log"),
    )
    .unwrap();

    let before = run_in(&other, &["logs", "SES-0001"]);
    assert_eq!(before.code, 1, "no log before the sync");
    let synced = run_in(&other, &["sync"]);
    assert_eq!(synced.code, 0, "{}", synced.stderr);
    let logs = run_in(&other, &["logs", "SES-0001", "-n", "100"]);
    assert_eq!(logs.code, 0, "{}", logs.stderr);
    for line in written.lines() {
        assert!(logs.stdout.lines().any(|each| each == line), "{line}");
    }
    let json = run_in(&other, &["--json", "logs", "SES-0001"]).json();
    assert_eq!(json["source"], "store");
}

fn run_in(dir: &Path, args: &[&str]) -> Run {
    crate::common::run(dir, args)
}
