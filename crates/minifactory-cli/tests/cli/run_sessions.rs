//! MIS-0021 milestone 2: `run` records each session it launches (DEC-0016): created
//! before the agent, a heartbeat at the interval, the end however it stops, pushed to
//! the authority when there is one, and a second running session of a role refused.
//! MIS-0024 milestone 2, at the end: the drives the session may write, saved by `run`.

use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use minifactory_model::{
    Drive, DriveId, Ending, Milestone, MilestoneId, MilestoneSnapshot, Mission, MissionId,
    MissionSnapshot, Role, Session, SessionEnd, SessionEvent, SessionId, Timestamp,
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
        assert_eq!(session.mission, Some(mis1()));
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

// MIS-0028: a launch that did not happen is not an agent that exited 1.

#[test]
fn a_launch_that_fails_ends_the_session_failed() {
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
    assert!(
        matches!(
            all[0].end,
            Some(SessionEnd::Ended {
                how: Ending::Failed,
                ..
            })
        ),
        "{:?}",
        all[0]
    );
    let shown = crate::common::run(&setup.repo.path, &["show", "SES-0001"]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(
        shown
            .stdout
            .lines()
            .any(|line| line == "end ended how failed"),
        "{}",
        shown.stdout
    );
    let json = crate::common::run(&setup.repo.path, &["show", "SES-0001", "--json"]);
    assert_eq!(json.code, 0, "{}", json.stderr);
    assert!(json.stdout.contains("\"failed\""), "{}", json.stdout);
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
        &[
            "run", "MIS-0001", "--launch", "coder", "--lane", "full", "--json",
        ][..],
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
    let output = wait_with_deadline(
        first,
        "a_second_run_while_one_runs_is_refused_and_writes_nothing",
        WAIT,
    );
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
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let old = Timestamp::from_unix_seconds(unix_now() - 10_000);
    let stale = Session::start(id, mis1(), Role::Coder, "dead-box", old, 300).unwrap();
    store
        .append::<Session>(id, None, &Record::Created(stale), HUMAN_ACTOR)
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
    // `init` contacts the authority twice: it must meet a transport that fails at once,
    // and the slow one is set after it.
    setup.repo.git(&["config", "core.sshCommand", "false"]);
    step(&setup.repo.path, &["init", "--authority", "origin"]);
    setup
        .repo
        .git(&["config", "core.sshCommand", "sleep 3; false"]);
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
    let output = wait_with_deadline(
        child,
        "an_agent_that_exits_while_the_store_lock_is_held_ends_exited",
        WAIT,
    );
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

// MIS-0024 milestone 2: `run` saves the drives its session may write once writing stops,
// and at the end (DEC-0020).

const CONTENT: &str = "refs/minifactory/drive-content/DRV-0001";

/// The file the agent writes in a mission drive, whose layout is imposed.
const NOTES: &str = "milestones/MIL-0001/notes.md";

fn drive_folder(setup: &Setup, id: &str) -> PathBuf {
    setup.repo.path.join(".minifactory/drives").join(id)
}

/// Restores drive `id` as the human, which makes its folder; returns the folder.
fn restored(setup: &Setup, id: &str) -> PathBuf {
    step(&setup.repo.path, &["drive", "restore", id]);
    drive_folder(setup, id)
}

fn has_ref(dir: &Path, reference: &str) -> bool {
    !git(dir, &["for-each-ref", "--format=%(refname)", reference]).is_empty()
}

/// The subjects of the commits of `reference`, oldest first; none when it is absent.
fn subjects(dir: &Path, reference: &str) -> Vec<String> {
    if !has_ref(dir, reference) {
        return Vec::new();
    }
    let mut subjects: Vec<String> = git(dir, &["log", "--format=%s", reference])
        .lines()
        .map(str::to_owned)
        .collect();
    subjects.reverse();
    subjects
}

/// The files of the tree `reference` points to.
fn files_at(dir: &Path, reference: &str) -> Vec<String> {
    git(dir, &["ls-tree", "-r", "--name-only", reference])
        .lines()
        .map(str::to_owned)
        .collect()
}

/// An authority whose pre-receive hook appends the ref updates of each push it gets,
/// then a line `--`, to the returned file: the order in which `run` pushed.
fn logged_authority(setup: &Setup) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let bare = with_authority(setup, true);
    let log = setup.repo.outside().join("pushes");
    let hook = bare.join("hooks").join("pre-receive");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(
        &hook,
        format!(
            "#!/bin/sh\ncat >> '{log}'\necho -- >> '{log}'\n",
            log = path(&log)
        ),
    )
    .unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    log
}

/// The end save reached the authority in an earlier push than the session's end.
fn saved_before_the_end(setup: &Setup, log: &Path) {
    let pushes = std::fs::read_to_string(log).unwrap();
    let batches: Vec<&str> = pushes.split("--\n").collect();
    let pushed_in = |reference: &str| {
        let head = setup.repo.git(&["rev-parse", reference]);
        batches
            .iter()
            .position(|batch| {
                batch.lines().any(|line| {
                    let words: Vec<&str> = line.split(' ').collect();
                    words.get(1) == Some(&head.as_str()) && words.get(2) == Some(&reference)
                })
            })
            .unwrap_or_else(|| panic!("{reference} at {head} never pushed: {pushes}"))
    };
    let content = pushed_in(CONTENT);
    let session = pushed_in("refs/minifactory/sessions/SES-0001");
    assert!(content < session, "{content} {session}: {pushes}");
}

#[test]
fn a_file_left_unchanged_for_five_seconds_is_saved_while_the_agent_runs() {
    let setup = sessioned();
    let folder = restored(&setup, "DRV-0001");
    let saved = setup.repo.outside().join("saved");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(NOTES))),
            ("AGENT_SAVED", path(&saved)),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    // Nine seconds after the write, before the agent exited, the content ref held it.
    assert_eq!(
        std::fs::read_to_string(&saved).unwrap(),
        format!("{NOTES}\n")
    );
    let subjects = subjects(&setup.repo.path, CONTENT);
    assert_eq!(
        subjects.first().map(String::as_str),
        Some("DRV-0001: SES-0001 while running"),
        "{subjects:?}"
    );
    let running = subjects
        .iter()
        .filter(|subject| subject.ends_with("while running"))
        .count();
    assert_eq!(running, 1, "{subjects:?}");
    assert!(
        subjects
            .iter()
            .skip(1)
            .all(|subject| subject == "DRV-0001: SES-0001 at its end"),
        "{subjects:?}"
    );
    assert_eq!(files_at(&setup.repo.path, CONTENT), [NOTES]);
}

#[test]
fn a_file_written_just_before_the_exit_is_saved_at_the_end() {
    let setup = sessioned();
    let log = logged_authority(&setup);
    let folder = restored(&setup, "DRV-0001");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(NOTES))),
            ("AGENT_EXIT", "3"),
        ],
        &CODER,
    );
    assert_eq!(run.code, 3, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    assert_eq!(
        subjects(&setup.repo.path, CONTENT),
        ["DRV-0001: SES-0001 at its end"]
    );
    assert_eq!(files_at(&setup.repo.path, CONTENT), [NOTES]);
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 3 })
    );
    saved_before_the_end(&setup, &log);
}

#[test]
fn a_file_written_before_a_timeout_is_saved_at_the_end() {
    let setup = sessioned();
    let log = logged_authority(&setup);
    let folder = restored(&setup, "DRV-0001");
    let hang = setup.repo.outside().join("hang");
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "1"]);
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(NOTES))),
            ("AGENT_HANG", path(&hang)),
        ],
        &args,
    );
    assert_eq!(run.code, 124, "{}", run.stderr);
    assert_eq!(
        subjects(&setup.repo.path, CONTENT),
        ["DRV-0001: SES-0001 at its end"]
    );
    assert_eq!(files_at(&setup.repo.path, CONTENT), [NOTES]);
    assert_eq!(end_of(&sessions(&setup)[0]), Some(Ending::TimedOut));
    saved_before_the_end(&setup, &log);
}

#[test]
fn a_file_written_before_an_interrupt_is_saved_at_the_end() {
    let setup = sessioned();
    let log = logged_authority(&setup);
    let folder = restored(&setup, "DRV-0001");
    let started = setup.repo.outside().join("started");
    let child = Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .envs(setup.config_env())
        .env("AGENT_WRITE", folder.join(NOTES))
        .env("AGENT_MARK", &started)
        .env("AGENT_SLEEP", "60")
        .args(CODER)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for(&started);
    let killed = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let output = wait_with_deadline(
        child,
        "a_file_written_before_an_interrupt_is_saved_at_the_end",
        WAIT,
    );
    assert_eq!(output.status.code(), Some(143), "{output:?}");
    assert_eq!(
        subjects(&setup.repo.path, CONTENT),
        ["DRV-0001: SES-0001 at its end"]
    );
    assert_eq!(end_of(&sessions(&setup)[0]), Some(Ending::Interrupted));
    saved_before_the_end(&setup, &log);
}

#[test]
fn a_launch_that_fails_still_saves_the_drive_at_the_end() {
    let setup = sessioned();
    let log = logged_authority(&setup);
    let folder = restored(&setup, "DRV-0001");
    write_file(&folder, NOTES, "before the launch\n");
    let missing = setup.repo.outside().join("no-such-agent");
    setup.config(&format!(
        "command = [{:?}]\nprompt = {PROMPT:?}\nheartbeat_seconds = 1\n",
        path(&missing)
    ));
    let run = setup.run(&CODER);
    // The file was there before the launch: the watch says so, then the launch fails.
    assert_eq!(run.code, 1, "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.lines().collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].contains("holds changes never saved"),
        "{}",
        lines[0]
    );
    assert!(lines[1].contains("cannot launch"), "{}", lines[1]);
    assert_eq!(
        subjects(&setup.repo.path, CONTENT),
        ["DRV-0001: SES-0001 at its end"]
    );
    saved_before_the_end(&setup, &log);
}

fn drv(number: u32) -> DriveId {
    DriveId::new(number)
}

/// Creates, through the store, mission MIS-0002 ready with one milestone, its own drive
/// when `own` and the declared drives `drives`.
fn second_mission(setup: &Setup, own: bool, drives: Vec<DriveId>) {
    let store = setup.repo.store();
    let id = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let milestone = store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap();
    store
        .append::<MilestoneSnapshot>(
            milestone,
            None,
            &Record::Created(Milestone::new(
                milestone,
                id,
                NonZeroU32::MIN,
                "Only".to_owned(),
            )),
            HUMAN_ACTOR,
        )
        .unwrap();
    let mut mission = Mission::new(id, "Linked");
    mission.milestones = vec![milestone];
    mission.drives = drives;
    if own {
        let drive = store.allocate::<DriveId>(HUMAN_ACTOR).unwrap();
        mission.drive = Some(drive);
        store
            .create_mission_with_drive(&mission, &Drive::for_mission(drive, id), HUMAN_ACTOR)
            .unwrap();
    } else {
        store
            .append::<MissionSnapshot>(id, None, &Record::Created(mission), HUMAN_ACTOR)
            .unwrap();
    }
    step(&setup.repo.path, &["mission", "ready", &id.to_string()]);
}

/// The human creates a free shared drive written by `writer`.
fn shared_drive(setup: &Setup, name: &str, writer: &str) {
    step(
        &setup.repo.path,
        &[
            "drive", "create", "--name", name, "--scope", "shared", "--layout", "free", "--writer",
            writer,
        ],
    );
}

const SECOND: [&str; 6] = ["run", "MIS-0002", "--launch", "coder", "--lane", "full"];

#[test]
fn only_the_drives_the_role_may_write_are_saved() {
    let setup = sessioned();
    // DRV-0001 is MIS-0001's; DRV-0002 the coder writes, DRV-0003 only the reviewer.
    shared_drive(&setup, "coded", "coder");
    shared_drive(&setup, "reviewed", "reviewer");
    // DRV-0009 does not exist: it cannot be read.
    second_mission(&setup, true, vec![drv(2), drv(3), drv(9)]);
    let own = restored(&setup, "DRV-0004");
    let coded = restored(&setup, "DRV-0002");
    let reviewed = restored(&setup, "DRV-0003");
    let written = [
        own.join("milestones/MIL-0003/notes.md"),
        coded.join("notes.md"),
        reviewed.join("notes.md"),
    ];
    let written: Vec<&str> = written.iter().map(|file| path(file)).collect();
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_WRITE", &written.join(" "))],
        &SECOND,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    // The reviewer's drive is read-only for the coder (MIS-0072), so the fake agent's
    // write there fails with its own line unless the tests run as root, who ignores the
    // mode bits: only Minifactory's own lines are counted.
    let lines: Vec<&str> = run
        .stderr
        .trim_end()
        .lines()
        .filter(|line| !(line.contains("agent.sh") && line.contains("DRV-0003")))
        .collect();
    assert_eq!(lines.len(), 1, "{:?}", run.stderr);
    assert!(lines[0].contains("DRV-0009"), "{}", lines[0]);
    let content = |id: &str| format!("refs/minifactory/drive-content/{id}");
    for (id, file) in [
        ("DRV-0004", "milestones/MIL-0003/notes.md"),
        ("DRV-0002", "notes.md"),
    ] {
        assert_eq!(
            subjects(&setup.repo.path, &content(id)),
            [format!("{id}: SES-0001 at its end")],
            "{id}"
        );
        assert_eq!(files_at(&setup.repo.path, &content(id)), [file], "{id}");
    }
    assert!(!has_ref(&setup.repo.path, &content("DRV-0003")));
    // MIS-0001's drive is no drive of this mission.
    assert!(!has_ref(&setup.repo.path, CONTENT));
}

#[test]
fn with_an_authority_the_drive_saves_reach_it() {
    let setup = sessioned();
    let bare = with_authority(&setup, true);
    let folder = restored(&setup, "DRV-0001");
    let saved = setup.repo.outside().join("saved");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(NOTES))),
            ("AGENT_SAVED", path(&saved)),
            ("AGENT_AUTHORITY", path(&bare)),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    // The save while running reached the authority before the agent exited.
    assert_eq!(
        std::fs::read_to_string(&saved).unwrap(),
        format!("{NOTES}\nauthority {NOTES}\n")
    );
    assert_eq!(
        git(&bare, &["rev-parse", CONTENT]),
        setup.repo.git(&["rev-parse", CONTENT])
    );
}

#[test]
fn an_unreachable_authority_with_a_drive_warns_once_and_keeps_the_agents_code() {
    let setup = sessioned();
    with_authority(&setup, false);
    let folder = restored(&setup, "DRV-0001");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(NOTES))),
            ("AGENT_EXIT", "5"),
        ],
        &CODER,
    );
    assert_eq!(run.code, 5, "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(lines.len(), 1, "{:?}", run.stderr);
    assert!(lines[0].contains("origin"), "{}", lines[0]);
    assert_eq!(files_at(&setup.repo.path, CONTENT), [NOTES]);
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 5 })
    );
}

#[test]
fn a_refused_save_warns_once_and_keeps_the_agents_code() {
    let setup = sessioned();
    let folder = restored(&setup, "DRV-0001");
    // Refused while running, five seconds after the write, and again at the end.
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(".env"))),
            ("AGENT_PAUSE", "9"),
            ("AGENT_EXIT", "5"),
        ],
        &CODER,
    );
    assert_eq!(run.code, 5, "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(lines.len(), 1, "{:?}", run.stderr);
    assert!(lines[0].contains("DRV-0001"), "{}", lines[0]);
    assert!(lines[0].contains(".env"), "{}", lines[0]);
    assert!(!has_ref(&setup.repo.path, CONTENT));
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 5 })
    );
}

#[test]
fn a_refused_save_is_warned_of_while_the_agent_still_runs_and_once() {
    let setup = sessioned();
    let folder = restored(&setup, "DRV-0001");
    let mut watching = setup.spawn_run(
        &[
            ("AGENT_WRITE", path(&folder.join(".env"))),
            ("AGENT_SLEEP", "30"),
        ],
        &CODER,
    );
    let line = watching.line_with("not saved by");
    assert!(line.contains("DRV-0001"), "{line}");
    assert!(line.contains(".env"), "{line}");
    let lines = watching.stop();
    let warned = lines.iter().filter(|l| l.contains("not saved by")).count();
    assert_eq!(warned, 1, "{lines:?}");
}

#[test]
fn a_save_refused_at_the_end_of_a_launch_that_failed_is_warned_of_once_before_the_failure() {
    let setup = sessioned();
    let folder = restored(&setup, "DRV-0001");
    write_file(&folder, ".env", "left before the launch\n");
    let missing = setup.repo.outside().join("no-such-agent");
    setup.config(&format!(
        "command = [{:?}]\nprompt = {PROMPT:?}\nheartbeat_seconds = 1\n",
        path(&missing)
    ));
    let run = setup.run(&CODER);
    assert_eq!(run.code, 1, "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.lines().collect();
    let saves: Vec<usize> = (0..lines.len())
        .filter(|at| lines[*at].contains("not saved by"))
        .collect();
    assert_eq!(saves.len(), 1, "{lines:?}");
    let failure = lines
        .iter()
        .position(|line| line.contains("cannot launch"))
        .unwrap_or_else(|| panic!("no failure line: {lines:?}"));
    assert!(saves[0] < failure, "{lines:?}");
}

/// A file a human leaves in a mission drive, whose layout is imposed.
const B: &str = "milestones/MIL-0001/b.md";

#[test]
fn a_file_left_in_a_watched_folder_before_the_launch_is_warned_of_once_and_still_saved() {
    let setup = sessioned();
    let folder = restored(&setup, "DRV-0001");
    // Under the imposed layout of a mission drive, or the end save would refuse it.
    write_file(&folder, B, "left by the human\n");
    let run = setup.run_with(&setup.repo.path, None, &[("AGENT_EXIT", "3")], &CODER);
    assert_eq!(run.code, 3, "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    for word in [
        "DRV-0001",
        "b.md",
        "SES-0001",
        "minifactory drive status",
        "never saved",
    ] {
        assert!(lines[0].contains(word), "{word}: {}", lines[0]);
    }
    // The end save is unchanged: the file is the session's.
    assert_eq!(files_at(&setup.repo.path, CONTENT), [B]);
}

#[test]
fn the_warning_for_unsaved_files_names_the_first_three_and_counts_the_rest() {
    let setup = sessioned();
    let folder = restored(&setup, "DRV-0001");
    for name in ["e", "b", "d", "a", "c"] {
        write_file(
            &folder,
            &format!("milestones/MIL-0001/{name}.md"),
            "left by the human\n",
        );
    }
    let run = setup.run_with(&setup.repo.path, None, &[], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    // In the order the listing gives them, three of five.
    let names = "milestones/MIL-0001/a.md, milestones/MIL-0001/b.md, milestones/MIL-0001/c.md";
    assert!(
        lines[0].contains(&format!("{names} and 2 more;")),
        "{}",
        lines[0]
    );
}

#[test]
fn a_watched_folder_equal_to_its_restore_gives_no_such_warning() {
    let setup = sessioned();
    restored(&setup, "DRV-0001");
    let run = setup.run_with(&setup.repo.path, None, &[("AGENT_EXIT", "3")], &CODER);
    assert_eq!(run.code, 3, "{}", run.stderr);
    assert_eq!(run.stderr, "");
}

#[test]
fn a_mission_without_a_drive_runs_as_before() {
    let setup = sessioned();
    second_mission(&setup, false, Vec::new());
    let run = setup.run(&SECOND);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    assert!(setup.ran());
    assert!(!has_ref(
        &setup.repo.path,
        "refs/minifactory/drive-content/"
    ));
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 0 })
    );
}

#[test]
fn a_dry_run_saves_no_drive() {
    let setup = sessioned();
    let folder = restored(&setup, "DRV-0001");
    write_file(&folder, NOTES, "unsaved\n");
    let before = Pair::refs(&setup.repo.path);
    let mut args = CODER.to_vec();
    args.push("--dry-run");
    let run = setup.run(&args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(Pair::refs(&setup.repo.path), before);
    assert!(!has_ref(&setup.repo.path, CONTENT));
}

// MIS-0027 fix round 1: drive saves under an authority whose pushes take seconds
// (review 1, REPRO-A and REPRO-B).

/// An ssh authority whose transport runs `transport`. Git runs it twice per push, once
/// with -G to probe the kind of ssh, so `sleep 8; false` is a push of about 16 s.
fn with_ssh_authority(setup: &Setup, transport: &str) {
    setup.repo.git(&[
        "remote",
        "add",
        "origin",
        "ssh://unreachable.invalid/repo.git",
    ]);
    // `init` contacts the authority twice: it must meet a transport that fails at once,
    // and the slow one is set after it.
    setup.repo.git(&["config", "core.sshCommand", "false"]);
    step(&setup.repo.path, &["init", "--authority", "origin"]);
    setup.repo.git(&["config", "core.sshCommand", transport]);
}

#[test]
fn the_end_save_is_made_while_a_long_push_runs() {
    let setup = sessioned();
    with_ssh_authority(&setup, "sleep 8; false");
    let folder = restored(&setup, "DRV-0001");
    let start = Instant::now();
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(NOTES))),
            ("AGENT_PAUSE", "2"),
            ("AGENT_EXIT", "3"),
        ],
        &CODER,
    );
    let took = start.elapsed();
    assert_eq!(run.code, 3, "{}", run.stderr);
    assert!(took < Duration::from_secs(15), "run took {took:?}");
    assert_eq!(
        subjects(&setup.repo.path, CONTENT),
        ["DRV-0001: SES-0001 at its end"],
        "{}",
        run.stderr
    );
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 3 })
    );
    // The push run gave up on left no store lock: the next writer takes it.
    assert!(
        !setup.repo.path.join(".git/minifactory.lock").exists(),
        "the store lock was left behind"
    );
    let sync = setup.repo.run(&["sync"]);
    assert!(!sync.stderr.contains("minifactory.lock"), "{}", sync.stderr);
}

#[test]
fn a_folder_is_saved_while_running_whatever_the_pusher_does() {
    let setup = sessioned();
    // About 6 s a push, and a heartbeat push asked for every second: the pusher is
    // never idle while the agent runs.
    with_ssh_authority(&setup, "sleep 3; false");
    let folder = restored(&setup, "DRV-0001");
    let saved = setup.repo.outside().join("saved");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(NOTES))),
            ("AGENT_SAVED", path(&saved)),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    // Listed by the agent nine seconds after it wrote the file, before it exited.
    assert_eq!(
        std::fs::read_to_string(&saved).unwrap(),
        format!("{NOTES}\n")
    );
    assert_eq!(
        subjects(&setup.repo.path, CONTENT)
            .first()
            .map(String::as_str),
        Some("DRV-0001: SES-0001 while running")
    );
}

/// NB-0134, the drive and slow authority that `run.rs`'s end test lacks: the authority
/// holds each push for two seconds, so a TERM sent just after the agent exited lands
/// while `run` saves the drive and pushes. The writes finish (DEC-0026): the end save,
/// the `Ended` record and the agent's code.
#[test]
fn a_term_during_the_end_save_leaves_the_save_the_end_and_the_agents_code() {
    let setup = sessioned();
    let bare = with_authority(&setup, true);
    let hook = bare.join("hooks").join("pre-receive");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(&hook, "#!/bin/sh\nsleep 2\n").unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let folder = restored(&setup, "DRV-0001");
    let child = Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .envs(setup.config_env())
        .env("AGENT_WRITE", path(&folder.join(NOTES)))
        .env("AGENT_MARK", &setup.mark)
        .env("AGENT_EXIT", "5")
        .args(CODER)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !setup.mark.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(setup.mark.exists(), "the agent never ran");
    // The agent has exited by now; `run` saves the drive, held two seconds by the hook.
    std::thread::sleep(Duration::from_millis(500));
    let sent = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let output = wait_with_deadline(
        child,
        "a_term_during_the_end_save_leaves_the_save_the_end_and_the_agents_code",
        WAIT,
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(5), "{stderr}");
    assert_eq!(
        subjects(&setup.repo.path, CONTENT),
        ["DRV-0001: SES-0001 at its end"],
        "the end save"
    );
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 5 })
    );
    assert_eq!(
        subjects(&bare, CONTENT),
        ["DRV-0001: SES-0001 at its end"],
        "the end save reached the authority"
    );
}

// MIS-0049 milestone 2: a drive save a refused full push left behind reaches the
// authority at the next push `run` asks for (DEC-0020).

/// An authority whose pre-receive hook refuses the first push that updates `CONTENT` and
/// accepts every later one; a marker outside the repository records the refusal.
fn refusing_once_authority(setup: &Setup) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let bare = with_authority(setup, true);
    let marker = setup.repo.outside().join("refused");
    let hook = bare.join("hooks").join("pre-receive");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(
        &hook,
        format!(
            "#!/bin/sh\nwhile read old new ref; do\n  if [ \"$ref\" = '{CONTENT}' ] && [ ! -e '{marker}' ]; then\n    : > '{marker}'\n    echo refused >&2\n    exit 1\n  fi\ndone\n",
            marker = path(&marker)
        ),
    )
    .unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    bare
}

const SESSION: &str = "refs/minifactory/sessions/SES-0001";

fn warning_lines(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|line| line.contains("minifactory sync"))
        .collect()
}

#[test]
fn a_save_refused_once_reaches_the_authority_at_the_next_heartbeat() {
    let setup = sessioned();
    let bare = refusing_once_authority(&setup);
    let folder = restored(&setup, "DRV-0001");
    let saved = setup.repo.outside().join("saved");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(NOTES))),
            ("AGENT_SAVED", path(&saved)),
            ("AGENT_AUTHORITY", path(&bare)),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    // The retried full push reached the authority while the agent ran.
    assert_eq!(
        std::fs::read_to_string(&saved).unwrap(),
        format!("{NOTES}\nauthority {NOTES}\n")
    );
    for reference in [CONTENT, SESSION] {
        assert_eq!(
            git(&bare, &["rev-parse", reference]),
            setup.repo.git(&["rev-parse", reference]),
            "{reference}"
        );
    }
    assert_eq!(warning_lines(&run.stderr).len(), 1, "{}", run.stderr);
}

#[test]
fn a_save_refused_once_reaches_the_authority_at_the_end_when_no_heartbeat_comes() {
    let setup = Setup::new();
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = {PROMPT:?}\nheartbeat_seconds = 3600\n",
        setup.agent()
    ));
    let bare = refusing_once_authority(&setup);
    let folder = restored(&setup, "DRV-0001");
    let saved = setup.repo.outside().join("saved");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(NOTES))),
            ("AGENT_SAVED", path(&saved)),
            ("AGENT_PAUSE", "3"),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    // No end save wrote a commit that would have asked a push of its own.
    assert_eq!(
        subjects(&setup.repo.path, CONTENT),
        ["DRV-0001: SES-0001 while running"]
    );
    for reference in [CONTENT, SESSION] {
        assert_eq!(
            git(&bare, &["rev-parse", reference]),
            setup.repo.git(&["rev-parse", reference]),
            "{reference}"
        );
    }
}

#[test]
fn a_broken_ref_after_a_drive_save_is_named_once_and_the_session_ref_still_arrives() {
    let setup = sessioned();
    let bare = with_authority(&setup, true);
    let folder = restored(&setup, "DRV-0001");
    let broken = "refs/minifactory/broken";
    std::fs::write(
        setup.repo.path.join(".git").join(broken),
        "this is not an object id\n",
    )
    .unwrap();
    let saved = setup.repo.outside().join("saved");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(NOTES))),
            ("AGENT_SAVED", path(&saved)),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.lines().collect();
    assert_eq!(lines.len(), 1, "{}", run.stderr);
    assert!(
        lines[0].contains(broken) && lines[0].contains("minifactory sync"),
        "{}",
        run.stderr
    );
    assert!(!has_ref(&bare, CONTENT));
    assert!(!has_ref(&bare, broken));
    assert_eq!(
        git(&bare, &["rev-parse", SESSION]),
        setup.repo.git(&["rev-parse", SESSION])
    );
}

// MIS-0052 (DEC-0034): `run` records its heartbeats with `Store::append`, so another
// process holding the store lock does not hold them up. Since MIS-0066 (DEC-0044) its end
// is written with its log under the lock, so the end waits for the lock and is recorded
// once it is free.

#[test]
fn run_records_heartbeats_while_another_process_holds_the_lock_and_its_end_after() {
    let setup = sessioned();
    let started = setup.repo.outside().join("started");
    let child = Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .envs(setup.config_env())
        .env("AGENT_MARK", &started)
        .env("AGENT_PAUSE", "5")
        .env("AGENT_EXIT", "5")
        .args(CODER)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for(&started);
    // The session was created before the agent started. Hold the lock, as another process
    // of this repository would, until three heartbeats are on SES-0001 or ten seconds
    // have passed.
    let store = setup.repo.store();
    let writer = store.writer().unwrap();
    let held_since = Instant::now();
    while heartbeats(&setup, ses(1)) < 3 && held_since.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(50));
    }
    // Read while the lock is still held: an append that waited for it cannot be counted.
    let beats = heartbeats(&setup, ses(1));
    let lock_held = setup.repo.path.join(".git/minifactory.lock").exists();
    drop(writer);
    let output = wait_with_deadline(
        child,
        "run_records_heartbeats_while_another_process_holds_the_lock_and_its_end_after",
        WAIT,
    );
    assert!(beats >= 3, "{beats} heartbeats while the lock was held");
    let end = end_of(&sessions(&setup)[0]);
    assert_eq!(end, Some(Ending::Exited { code: 5 }));
    assert!(
        lock_held,
        "the lock was not held while the records were read"
    );
    assert_eq!(output.status.code(), Some(5), "{output:?}");
    let stderr = Run {
        code: 5,
        stdout: String::new(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
    .without_worktree_warning()
    .stderr;
    assert_eq!(stderr, "");
}

// DEC-0044: the end is written with its log under the store lock, which it waits for during
// 10 s. This test is over the 10 s budget of DEC-0096 on purpose (MIS-0113, accepted by the
// human): the fallback it proves is defined by that wait, which the binary has no option to
// shorten.
#[test]
fn an_end_that_cannot_take_the_lock_in_ten_seconds_is_recorded_alone_with_one_warning() {
    let setup = sessioned();
    let started = setup.repo.outside().join("started");
    let child = Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .envs(setup.config_env())
        .env("AGENT_MARK", &started)
        // Output for the log to keep, and an exit while the lock is held.
        .env("AGENT_STDIO", "1")
        .env("AGENT_PAUSE", "1")
        .env("AGENT_EXIT", "5")
        .args(CODER)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for(&started);
    // A drive folder that exists is saved before the end, and that save waits for the lock
    // too: with no folder, the end is the only write that waits for it.
    std::fs::remove_dir_all(drive_folder(&setup, "DRV-0002")).unwrap();
    let names = |dir: &Path| -> Vec<String> {
        refs(dir)
            .into_iter()
            .map(|line| {
                line.split_whitespace()
                    .next()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect()
    };
    // The session and its counter exist already; only a log ref could be new.
    let before = names(&setup.repo.path);
    let store = setup.repo.store();
    let writer = store.writer().unwrap();
    let output = wait_with_deadline(
        child,
        "an_end_that_cannot_take_the_lock_in_ten_seconds_is_recorded_alone_with_one_warning",
        Duration::from_secs(20),
    );
    drop(writer);
    assert_eq!(output.status.code(), Some(5), "{output:?}");
    assert_eq!(
        end_of(&sessions(&setup)[0]),
        Some(Ending::Exited { code: 5 })
    );
    assert_eq!(
        names(&setup.repo.path),
        before,
        "a ref was added or removed"
    );
    assert!(
        !names(&setup.repo.path)
            .iter()
            .any(|name| name.contains("logs/")),
        "the log was kept"
    );
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let warnings: Vec<&str> = stderr
        .lines()
        .filter(|line| line.contains("cannot keep the log of SES-0001"))
        .collect();
    assert_eq!(warnings.len(), 1, "{stderr}");
    // Another process can write again: the lock was not left held.
    assert!(setup.repo.store().writer().is_ok());
}

// MIS-0055 (DEC-0032): `run` is a human gate, so its session records name the human; its
// saves keep the session's role in their `Saved-by:` line.

#[test]
fn a_runs_session_records_and_counter_name_the_human_and_its_save_the_session_role() {
    let setup = sessioned();
    let folder = restored(&setup, "DRV-0001");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_WRITE", path(&folder.join(NOTES))),
            ("AGENT_PAUSE", "3"),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(heartbeats(&setup, ses(1)) >= 1);
    let found = actors(&setup.repo.path, "SES-0001");
    assert!(found.len() >= 3, "created, heartbeats, ended: {found:?}");
    assert!(found.iter().all(|actor| actor == "human"), "{found:?}");
    let counter = "refs/minifactory/counters/sessions";
    assert!(
        last_paragraph(&setup.repo.path, counter).starts_with("Written-by: human\nNonce: "),
        "{}",
        last_paragraph(&setup.repo.path, counter)
    );
    // The save the run made for the coder: its role, and no line of the entity commits.
    let message = git(&setup.repo.path, &["log", "-1", "--format=%B", CONTENT]);
    assert!(
        last_paragraph(&setup.repo.path, CONTENT).starts_with("Saved-by: coder\nNonce: "),
        "{message}"
    );
    assert!(
        !message.lines().any(|line| line.starts_with("Written-by:")),
        "{message}"
    );
}

#[test]
fn the_lost_record_of_a_stale_session_names_the_human() {
    let setup = sessioned();
    let store = setup.repo.store();
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let old = Timestamp::from_unix_seconds(unix_now() - 10_000);
    let stale = Session::start(id, mis1(), Role::Coder, "dead-box", old, 300).unwrap();
    store
        .append::<Session>(id, None, &Record::Created(stale), Role::Reviewer)
        .unwrap();
    let run = setup.run(&CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    // Created by a reviewer in this test, so only the record `run` wrote is the human's.
    assert_eq!(
        actors(&setup.repo.path, "SES-0001"),
        ["agent:reviewer", "human"]
    );
}

// MIS-0072 (NB-0225): the drive's folder has the access of the session's own role,
// whatever session came before it in the worktree.

/// Whether `root`, and everything under it, has its write bit off.
fn all_readonly(root: &Path) -> bool {
    let mine = std::fs::metadata(root).unwrap().permissions().readonly();
    mine && (!root.is_dir()
        || std::fs::read_dir(root)
            .unwrap()
            .all(|entry| all_readonly(&entry.unwrap().path())))
}

/// Whether `root`, and everything under it, has its write bit on.
fn all_writable(root: &Path) -> bool {
    let mine = !std::fs::metadata(root).unwrap().permissions().readonly();
    mine && (!root.is_dir()
        || std::fs::read_dir(root)
            .unwrap()
            .all(|entry| all_writable(&entry.unwrap().path())))
}

#[test]
fn a_coder_launched_after_a_reviewer_gets_the_drive_writable_and_its_files_are_saved() {
    let setup = sessioned();
    let folder = restored(&setup, "DRV-0001");
    write_file(&folder, NOTES, "first\n");
    step(&setup.repo.path, &["drive", "save", "DRV-0001"]);
    // The reviewer's restore leaves the folder read-only (DEC-0004).
    step_as(
        &setup.repo.path,
        "reviewer",
        &["drive", "restore", "DRV-0001"],
    );
    assert!(all_readonly(&folder));

    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[(
            "AGENT_WRITE",
            &format!("{} {}", path(&folder.join(B)), path(&folder.join(NOTES))),
        )],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    assert!(all_writable(&folder));
    let files = files_at(&setup.repo.path, CONTENT);
    assert!(files.contains(&B.to_owned()), "{files:?}");
}

// MIS-0085 milestone 5: `run` watches the drive of the mission's initiative for the roles
// that may write it (DEC-0020, DEC-0047, DEC-0048).

/// INI-0001 active with its drive DRV-0002 (DRV-0001 is MIS-0001's), and MIS-0002 naming
/// the initiative, in the state whose turn is `role`'s. Returns the initiative's drive
/// folder, restored by the human.
fn initiative_drive(setup: &Setup, role: &str) -> PathBuf {
    let initiative = crate::drive::bare_initiative(&setup.repo);
    step(
        &setup.repo.path,
        &[
            "drive",
            "create",
            "--name",
            "goal",
            "--scope",
            "initiative",
            "--initiative",
            &initiative,
            "--layout",
            "free",
        ],
    );
    let store = setup.repo.store();
    let (id, milestones) = mission_of(
        &store,
        "Of an initiative",
        1,
        Some(initiative.parse().unwrap()),
    );
    match role {
        "author" => {}
        "coder" => declare(&store, id, vec![minifactory_model::Declaration::Validate]),
        "reviewer" => to_review(&store, id, &milestones),
        "fixer" => {
            // A refused review and the fix started: back to running, in round 1.
            to_review(&store, id, &milestones);
            let item = store
                .allocate::<minifactory_model::FixId>(HUMAN_ACTOR)
                .unwrap();
            let finding = minifactory_model::FixItem::new(item, id, 1, "a finding").with_body(BODY);
            declare(
                &store,
                id,
                vec![
                    not_valid(vec![finding]),
                    minifactory_model::Declaration::Fix(minifactory_model::FixEvent::Started {
                        item,
                    }),
                ],
            );
        }
        other => panic!("no turn of {other}"),
    }
    restored(setup, "DRV-0002")
}

const INITIATIVE_CONTENT: &str = "refs/minifactory/drive-content/DRV-0002";

fn launch(role: &'static str) -> [&'static str; 6] {
    ["run", "MIS-0002", "--launch", role, "--lane", "full"]
}

#[test]
fn a_reviewer_or_an_author_session_saves_the_initiatives_drive_under_its_role() {
    for role in ["reviewer", "author"] {
        let setup = sessioned();
        let folder = initiative_drive(&setup, role);
        let run = setup.run_with(
            &setup.repo.path,
            None,
            &[("AGENT_WRITE", path(&folder.join("plan.md")))],
            &launch(role),
        );
        assert_eq!(run.code, 0, "{role}: {}", run.stderr);
        assert_eq!(run.stderr, "", "{role}");
        assert_eq!(
            files_at(&setup.repo.path, INITIATIVE_CONTENT),
            ["plan.md"],
            "{role}"
        );
        assert_eq!(
            subjects(&setup.repo.path, INITIATIVE_CONTENT),
            ["DRV-0002: SES-0001 at its end"],
            "{role}"
        );
        assert!(
            last_paragraph(&setup.repo.path, INITIATIVE_CONTENT)
                .starts_with(&format!("Saved-by: {role}\nNonce: ")),
            "{role}: {}",
            last_paragraph(&setup.repo.path, INITIATIVE_CONTENT)
        );
        assert!(all_writable(&folder), "{role}");
    }
}

#[test]
fn a_coder_or_a_fixer_session_finds_the_initiatives_drive_read_only_and_saves_nothing() {
    for role in ["coder", "fixer"] {
        let setup = sessioned();
        let folder = initiative_drive(&setup, role);
        // A file saved first, so the head exists and must stay as it is.
        write_file(&folder, "kept.md", "kept\n");
        step(&setup.repo.path, &["drive", "save", "DRV-0002"]);
        let head = git(&setup.repo.path, &["rev-parse", INITIATIVE_CONTENT]);
        let look = setup.repo.outside().join("look");
        let run = setup.run_with(
            &setup.repo.path,
            None,
            &[
                ("AGENT_WRITE", path(&folder.join("other.md"))),
                ("AGENT_LOOK", path(&look)),
                (
                    "AGENT_LOOK_DIRS",
                    &format!("{} {}", path(&folder), path(&folder.join("kept.md"))),
                ),
            ],
            &launch(role),
        );
        assert_eq!(run.code, 0, "{role}: {}", run.stderr);
        // While the agent ran, the folder and the file restored in it had their write bits
        // off; once `run` returned they are given back (NB-0227).
        let seen = looked_at(&look);
        assert_eq!(seen.len(), 2, "{role}: {seen:?}");
        assert!(
            seen.iter().all(|(mode, _)| !owner_writes(mode)),
            "{role}: {seen:?}"
        );
        assert!(all_writable(&folder), "{role}");
        assert_eq!(
            git(&setup.repo.path, &["rev-parse", INITIATIVE_CONTENT]),
            head,
            "{role}"
        );
        assert_eq!(
            files_at(&setup.repo.path, INITIATIVE_CONTENT),
            ["kept.md"],
            "{role}"
        );
    }
}

// MIS-0090 milestone 3: each session `run` records is created with its own drive, which
// is restored and watched for that session only (DEC-0052, DEC-0047).

/// Every drive of scope `session`, in identifier order.
fn session_drives(setup: &Setup) -> Vec<Drive> {
    let store = setup.repo.store();
    store
        .list::<DriveId>()
        .unwrap()
        .ids
        .into_iter()
        .map(|id| store.read::<Drive>(id).unwrap().unwrap().snapshot)
        .filter(|drive| drive.scope == minifactory_model::Scope::Session)
        .collect()
}

/// The identifiers of the drives of scope `session` that name `session`.
fn drives_naming(setup: &Setup, session: SessionId) -> Vec<DriveId> {
    session_drives(setup)
        .into_iter()
        .filter(|drive| drive.session == Some(session))
        .map(|drive| drive.id)
        .collect()
}

/// The lines the agent wrote with `AGENT_LOOK`: the mode found, and the folder.
fn looked_at(file: &Path) -> Vec<(String, String)> {
    std::fs::read_to_string(file)
        .unwrap()
        .lines()
        .map(|line| {
            let (mode, folder) = line.split_once(' ').unwrap();
            (mode.to_owned(), folder.to_owned())
        })
        .collect()
}

/// Whether the owner of a folder whose mode is `mode` may write it.
fn owner_writes(mode: &str) -> bool {
    u32::from_str_radix(mode, 8).is_ok_and(|bits| bits & 0o200 != 0)
}

#[test]
fn a_session_that_writes_nothing_leaves_one_drive_of_its_scope_never_saved() {
    let setup = sessioned();
    let folder = drive_folder(&setup, "DRV-0002");
    let look = setup.repo.outside().join("look");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_LOOK", path(&look)),
            ("AGENT_LOOK_DIRS", path(&folder)),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    let drives = session_drives(&setup);
    assert_eq!(drives.len(), 1, "{drives:?}");
    let drive = &drives[0];
    assert_eq!(drive.id, drv(2), "after the mission's own drive");
    assert_eq!(drive.session, Some(ses(1)));
    assert_eq!(drive.name, "SES-0001");
    assert_eq!(drive.writers, vec![Role::Coder]);
    assert_eq!(drive.lifetime, minifactory_model::Lifetime::Mission);
    assert_eq!(drive.layout, minifactory_model::Layout::Free);
    assert_eq!(drive.cleaned, None);
    // Never saved: no content ref.
    assert!(!has_ref(
        &setup.repo.path,
        "refs/minifactory/drive-content/DRV-0002"
    ));
    // The folder was there, and writable, when the agent started.
    let seen = looked_at(&look);
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert!(owner_writes(&seen[0].0), "{seen:?}");
    assert!(folder.is_dir());
    assert!(all_writable(&folder));
    assert_eq!(files_of_folder(&folder), Vec::<String>::new());
    // The session names its drive in the refs it left.
    let store = setup.repo.store();
    assert!(store.read::<Session>(ses(1)).unwrap().is_some());
    assert_eq!(drives_naming(&setup, ses(1)), [drv(2)]);
}

/// The paths of the files under `folder`, from it.
fn files_of_folder(folder: &Path) -> Vec<String> {
    crate::drive::files_of(folder).into_keys().collect()
}

#[test]
fn a_file_the_agent_writes_in_its_drive_is_the_drives_last_save_under_its_role() {
    let setup = sessioned();
    let folder = drive_folder(&setup, "DRV-0002");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_WRITE", path(&folder.join("hello.txt")))],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    let content = "refs/minifactory/drive-content/DRV-0002";
    assert_eq!(files_at(&setup.repo.path, content), ["hello.txt"]);
    assert_eq!(
        subjects(&setup.repo.path, content),
        ["DRV-0002: SES-0001 at its end"]
    );
    assert!(
        last_paragraph(&setup.repo.path, content).starts_with("Saved-by: coder\nNonce: "),
        "{}",
        last_paragraph(&setup.repo.path, content)
    );
    // The mission's own drive was not touched.
    assert!(!has_ref(&setup.repo.path, CONTENT));
}

/// MIS-0001 in review, after its coder session: the coder's milestones done.
fn after_the_coders_session(setup: &Setup, written: &[&str]) {
    let folder = drive_folder(setup, "DRV-0002");
    let joined: Vec<String> = written
        .iter()
        .map(|file| path(&folder.join(file)).to_owned())
        .collect();
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_WRITE", &joined.join(" "))],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    write_file(&setup.repo.path, "tests/a.rs", "#[test] fn a() {}\n");
    run_milestone(&setup.repo.path, "MIL-0001", "tests");
    run_milestone(&setup.repo.path, "MIL-0002", "tests");
}

const REVIEW: [&str; 6] = ["run", "MIS-0001", "--launch", "reviewer", "--lane", "full"];

#[test]
fn a_later_session_finds_the_earlier_ones_drive_read_only_unwatched_and_unchanged() {
    let setup = sessioned();
    after_the_coders_session(&setup, &["coder.txt"]);
    let earlier = "refs/minifactory/drive-content/DRV-0002";
    let head = git(&setup.repo.path, &["rev-parse", earlier]);
    let coders = drive_folder(&setup, "DRV-0002");
    let reviewers = drive_folder(&setup, "DRV-0003");
    assert!(all_writable(&coders), "the coder's own session left it so");
    let look = setup.repo.outside().join("look");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_LOOK", path(&look)),
            (
                "AGENT_LOOK_DIRS",
                &format!("{} {}", path(&coders), path(&reviewers)),
            ),
            // The reviewer writes in both folders: only its own is saved. Where a user
            // may not write the coder's folder at all, the write fails and changes nothing.
            (
                "AGENT_WRITE",
                &format!(
                    "{} {}",
                    path(&coders.join("intruder.txt")),
                    path(&reviewers.join("mine.txt"))
                ),
            ),
        ],
        &REVIEW,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    // At its start the earlier drive was read-only and its own drive writable.
    let seen = looked_at(&look);
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert!(!owner_writes(&seen[0].0), "{seen:?}");
    assert!(owner_writes(&seen[1].0), "{seen:?}");
    // Given back once the session ended, for the human to find it writable (NB-0227).
    assert!(all_writable(&coders));
    // Its head is where the coder's session left it, with no file of the reviewer's.
    assert_eq!(git(&setup.repo.path, &["rev-parse", earlier]), head);
    assert_eq!(files_at(&setup.repo.path, earlier), ["coder.txt"]);
    assert_eq!(
        subjects(&setup.repo.path, earlier),
        ["DRV-0002: SES-0001 at its end"]
    );
    // Its own drive is writable and saved under its role.
    let own = "refs/minifactory/drive-content/DRV-0003";
    assert!(all_writable(&reviewers));
    assert_eq!(files_at(&setup.repo.path, own), ["mine.txt"]);
    assert_eq!(
        subjects(&setup.repo.path, own),
        ["DRV-0003: SES-0002 at its end"]
    );
    assert!(
        last_paragraph(&setup.repo.path, own).starts_with("Saved-by: reviewer\nNonce: "),
        "{}",
        last_paragraph(&setup.repo.path, own)
    );
    // Each session has exactly one drive.
    assert_eq!(drives_naming(&setup, ses(1)), [drv(2)]);
    assert_eq!(drives_naming(&setup, ses(2)), [drv(3)]);
}

#[test]
fn a_refused_run_and_a_dry_run_allocate_no_drive_and_write_nothing() {
    let setup = sessioned();
    let store = setup.repo.store();
    // A session of the coder that is running, as far as the store can tell.
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let running = Session::start(
        id,
        mis1(),
        Role::Coder,
        "box",
        Timestamp::from_unix_seconds(unix_now()),
        300,
    )
    .unwrap();
    store
        .append::<Session>(id, None, &Record::Created(running), HUMAN_ACTOR)
        .unwrap();
    let before = state_of(&setup.repo.path);
    for args in [
        &CODER[..],
        &[
            "run", "MIS-0001", "--launch", "coder", "--lane", "full", "--json",
        ][..],
    ] {
        let run = setup.run(args);
        let line = run.assert_one_line_error();
        assert!(
            line.contains("SES-0001") && line.contains("running"),
            "{line}"
        );
        assert_eq!(state_of(&setup.repo.path), before);
        assert!(!drive_folder(&setup, "DRV-0002").exists());
    }
    assert!(session_drives(&setup).is_empty());

    // A dry run, on a repository where nothing runs.
    let fresh = sessioned();
    let before = state_of(&fresh.repo.path);
    let mut args = CODER.to_vec();
    args.push("--dry-run");
    let run = fresh.run(&args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(state_of(&fresh.repo.path), before);
    assert!(session_drives(&fresh).is_empty());
    assert!(!drive_folder(&fresh, "DRV-0002").exists());
}

#[test]
fn a_launch_after_a_lost_session_gives_the_new_session_alone_a_drive() {
    let setup = sessioned();
    let store = setup.repo.store();
    let id = store.allocate::<SessionId>(HUMAN_ACTOR).unwrap();
    let old = Timestamp::from_unix_seconds(unix_now() - 10_000);
    let stale = Session::start(id, mis1(), Role::Coder, "dead-box", old, 300).unwrap();
    store
        .append::<Session>(id, None, &Record::Created(stale), HUMAN_ACTOR)
        .unwrap();
    let run = setup.run(&CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(drives_naming(&setup, ses(1)), Vec::<DriveId>::new());
    assert_eq!(drives_naming(&setup, ses(2)), [drv(2)]);
    assert_eq!(session_drives(&setup).len(), 1);
}

#[test]
fn a_fixer_launched_after_a_reviewer_gets_the_drive_writable_and_saves_it() {
    let setup = sessioned();
    let folder = restored(&setup, "DRV-0001");
    write_file(&folder, NOTES, "first\n");
    step(&setup.repo.path, &["drive", "save", "DRV-0001"]);
    write_file(&setup.repo.path, "tests/a.rs", "#[test] fn a() {}\n");
    run_milestone(&setup.repo.path, "MIL-0001", "tests");
    run_milestone(&setup.repo.path, "MIL-0002", "tests");
    let store = setup.repo.store();
    let item = store
        .allocate::<minifactory_model::FixId>(HUMAN_ACTOR)
        .unwrap();
    declare(
        &store,
        mis1(),
        vec![not_valid(vec![
            minifactory_model::FixItem::new(item, mis1(), 1, "wrong").with_body(BODY),
        ])],
    );
    // The reviewer's restore leaves the folder read-only (DEC-0004).
    step_as(
        &setup.repo.path,
        "reviewer",
        &["drive", "restore", "DRV-0001"],
    );
    assert!(all_readonly(&folder));
    let look = setup.repo.outside().join("look");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_LOOK", path(&look)),
            ("AGENT_LOOK_DIRS", path(&folder)),
            ("AGENT_WRITE", path(&folder.join(B))),
        ],
        &["run", "MIS-0001", "--launch", "fixer", "--lane", "full"],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    let seen = looked_at(&look);
    assert!(owner_writes(&seen[0].0), "{seen:?}");
    assert!(all_writable(&folder));
    let files = files_at(&setup.repo.path, CONTENT);
    assert!(files.contains(&B.to_owned()), "{files:?}");
    assert!(
        last_paragraph(&setup.repo.path, CONTENT).starts_with("Saved-by: fixer\nNonce: "),
        "{}",
        last_paragraph(&setup.repo.path, CONTENT)
    );
}
