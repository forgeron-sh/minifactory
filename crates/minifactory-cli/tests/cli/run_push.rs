//! MIS-0027: `run` pushes to the authority off its poll loop (NB-0083), so a slow
//! authority delays neither the timeout nor a signal, and waits for the last push at
//! most ten seconds at the end. Also NB-0092 (a launch failure keeps the session's
//! warnings) and NB-0089 (the suite's helper does not pass an inherited session on).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use minifactory_model::{Ending, Session, SessionEnd, SessionId};
use minifactory_store::{Record, Store};

use crate::common::*;
use crate::run::{CODER, PROMPT, Setup};

/// An agent that touches `start` in `AGENT_DIR` once launched. With `AGENT_MODE=hang` it
/// waits until a TERM, whose trap touches `term`; with `int`, until an INT, whose trap
/// touches `int`; with `pause`, it sleeps `AGENT_PAUSE` seconds; otherwise it exits with
/// `AGENT_EXIT`. The traps write the time as the file's modification time.
const AGENT: &str = r#"#!/bin/sh
: > "$AGENT_DIR/start"
case "$AGENT_MODE" in
hang)
    trap ': > "$AGENT_DIR/term"; exit 143' TERM
    waited=0; while [ "$waited" -lt 1200 ]; do sleep 0.05; waited=$((waited + 1)); done; exit 99 ;;
int)
    trap ': > "$AGENT_DIR/int"; exit 130' INT
    waited=0; while [ "$waited" -lt 1200 ]; do sleep 0.05; waited=$((waited + 1)); done; exit 99 ;;
pause)
    sleep "$AGENT_PAUSE" ;;
esac
exit "${AGENT_EXIT:-0}"
"#;

/// The setup of `run`'s tests with this file's agent and a heartbeat every second; the
/// directory the agent writes its files to.
fn setup() -> (Setup, PathBuf) {
    let setup = Setup::new();
    let outside = setup.repo.outside();
    let agent = outside.join("push-agent.sh");
    std::fs::write(&agent, AGENT).unwrap();
    let dir = outside.join("agent");
    std::fs::create_dir_all(&dir).unwrap();
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = {PROMPT:?}\nheartbeat_seconds = 1\n",
        path(&agent)
    ));
    (setup, dir)
}

fn path(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn ses1() -> SessionId {
    "SES-0001".parse().unwrap()
}

fn session(setup: &Setup) -> Session {
    setup
        .repo
        .store()
        .read::<Session>(ses1())
        .unwrap()
        .unwrap()
        .snapshot
}

fn end_of(session: &Session) -> Option<Ending> {
    match session.end {
        Some(SessionEnd::Ended { how, .. }) => Some(how),
        Some(SessionEnd::Lost { .. }) | None => None,
    }
}

/// When the agent touched `name` in `dir`.
fn touched(dir: &Path, name: &str) -> SystemTime {
    std::fs::metadata(dir.join(name))
        .unwrap_or_else(|err| panic!("{name}: {err}"))
        .modified()
        .unwrap()
}

fn between(earlier: SystemTime, later: SystemTime) -> Duration {
    later
        .duration_since(earlier)
        .unwrap_or_else(|err| panic!("{earlier:?} after {later:?}: {err}"))
}

/// Waits until `file` exists, at most twenty seconds.
fn wait_for(file: &Path) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !file.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(file.exists(), "{} never appeared", file.display());
}

/// An ssh authority whose transport runs `transport`, as a shell command, for each push:
/// `sleep N; false` is a host that does not answer for N seconds, then fails.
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

/// The lines of stderr that name `minifactory sync`.
fn sync_warnings(stderr: &str) -> usize {
    stderr
        .lines()
        .filter(|line| line.contains("minifactory sync"))
        .count()
}

#[test]
fn an_agent_hanging_under_a_timeout_gets_term_on_time_during_a_slow_push() {
    let (setup, dir) = setup();
    with_ssh_authority(&setup, "sleep 6; false");
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "2"]);
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_DIR", path(&dir)), ("AGENT_MODE", "hang")],
        &args,
    );
    assert_eq!(run.code, 124, "{}", run.stderr);
    let waited = between(touched(&dir, "start"), touched(&dir, "term"));
    assert!(waited < Duration::from_secs(3), "TERM after {waited:?}");
    assert_eq!(end_of(&session(&setup)), Some(Ending::TimedOut));
    // The warnings of a session that timed out are printed with its failure.
    assert!(run.stderr.contains("timed out"), "{}", run.stderr);
    assert!(sync_warnings(&run.stderr) >= 1, "{}", run.stderr);
}

#[test]
fn an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once() {
    let (setup, dir) = setup();
    // The first push, the creation's, fails at once; every later one waits six seconds,
    // so the push in progress 1.5 s after the start is the first heartbeat's. Git first
    // runs the command with -G to learn what kind of ssh it is: that probe is no push.
    let count = setup.repo.outside().join("pushes");
    let transport = setup.repo.outside().join("transport.sh");
    std::fs::write(
        &transport,
        format!(
            "#!/bin/sh\nif [ \"$1\" = -G ]; then exit 1; fi\nn=$(cat '{count}' 2>/dev/null || echo 0)\necho $((n + 1)) > '{count}'\nif [ \"$n\" -gt 0 ]; then sleep 6; fi\nexit 1\n",
            count = path(&count)
        ),
    )
    .unwrap();
    with_ssh_authority(&setup, &format!("/bin/sh {}", path(&transport)));
    let started = Instant::now();
    let child = Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .envs(setup.config_env())
        .env("AGENT_DIR", &dir)
        .env("AGENT_MODE", "int")
        .args(CODER)
        // With a timeout the agent has its own process group, and run passes an
        // interrupt on to it.
        .args(["--timeout", "30"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for(&dir.join("start"));
    std::thread::sleep(Duration::from_millis(1500).saturating_sub(started.elapsed()));
    let pushes = std::fs::read_to_string(&count).unwrap_or_default();
    assert_eq!(
        pushes.trim(),
        "2",
        "the heartbeat's push is not in progress"
    );
    // A file's time, like the trap's: the clock of file times can lag the system's by
    // a few milliseconds.
    std::fs::write(dir.join("sent"), "").unwrap();
    let killed = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let output = wait_with_deadline(
        child,
        "an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once",
        WAIT,
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(130), "{stderr}");
    let waited = between(touched(&dir, "sent"), touched(&dir, "int"));
    assert!(waited < Duration::from_secs(1), "INT after {waited:?}");
    assert_eq!(end_of(&session(&setup)), Some(Ending::Interrupted));
    assert!(sync_warnings(&stderr) >= 1, "{stderr}");
}

#[test]
fn a_push_that_never_answers_holds_run_at_most_ten_seconds_at_the_end() {
    let (setup, dir) = setup();
    with_ssh_authority(&setup, "sleep 60; false");
    let start = Instant::now();
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_DIR", path(&dir)), ("AGENT_EXIT", "5")],
        &CODER,
    );
    let took = start.elapsed();
    assert!(took < Duration::from_secs(15), "run took {took:?}");
    assert_eq!(run.code, 5, "{}", run.stderr);
    assert_eq!(end_of(&session(&setup)), Some(Ending::Exited { code: 5 }));
    assert_eq!(sync_warnings(&run.stderr), 1, "{}", run.stderr);
    assert!(run.stderr.contains("SES-0001"), "{}", run.stderr);
}

/// A bare authority whose pre-receive hook appends the ref updates of each push it gets,
/// then a line `--`, to the returned file.
fn logged_authority(setup: &Setup) -> (PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let bare = setup.repo.outside().join("authority.git");
    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    setup.repo.git(&["remote", "add", "origin", path(&bare)]);
    step(&setup.repo.path, &["init", "--authority", "origin"]);
    let log = setup.repo.outside().join("received");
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
    (bare, log)
}

#[test]
fn a_reachable_authority_gets_the_creation_the_heartbeats_and_the_end_last() {
    let (setup, dir) = setup();
    let (bare, log) = logged_authority(&setup);
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_DIR", path(&dir)),
            ("AGENT_MODE", "pause"),
            ("AGENT_PAUSE", "2.5"),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    let reference = "refs/minifactory/sessions/SES-0001";
    // The session's records, oldest first: its creation, its heartbeats, its end.
    let records: Vec<String> = setup
        .repo
        .git(&["rev-list", "--reverse", reference])
        .lines()
        .map(str::to_owned)
        .collect();
    assert!(records.len() >= 4, "{records:?}");
    // What the authority received for the session, push after push.
    let received = std::fs::read_to_string(&log).unwrap();
    let pushed: Vec<usize> = received
        .lines()
        .filter_map(|line| {
            let words: Vec<&str> = line.split(' ').collect();
            (words.get(2) == Some(&reference))
                .then(|| words.get(1).copied())
                .flatten()
        })
        .map(|head| {
            records
                .iter()
                .position(|record| record == head)
                .unwrap_or_else(|| panic!("{head} is no record of SES-0001: {received}"))
        })
        .collect();
    assert_eq!(pushed.first(), Some(&0), "the creation: {received}");
    assert!(
        pushed.iter().any(|at| *at > 0 && *at < records.len() - 1),
        "no heartbeat push: {received}"
    );
    assert!(
        pushed.windows(2).all(|pair| pair[0] < pair[1]),
        "out of order: {received}"
    );
    assert_eq!(pushed.last(), Some(&(records.len() - 1)), "{received}");
    // The authority's last record is the end.
    assert_eq!(
        git(&bare, &["rev-parse", reference]),
        setup.repo.git(&["rev-parse", reference])
    );
    assert_eq!(end_of(&session(&setup)), Some(Ending::Exited { code: 0 }));
}

#[test]
fn a_launch_failure_prints_the_push_warning_with_it() {
    let (setup, _dir) = setup();
    // An authority whose push fails at once: a remote that does not exist.
    let gone = setup.repo.outside().join("gone.git");
    setup.repo.git(&["remote", "add", "origin", path(&gone)]);
    step(&setup.repo.path, &["init", "--authority", "origin"]);
    let missing = setup.repo.outside().join("no-such-agent");
    setup.config(&format!(
        "command = [{:?}]\nprompt = {PROMPT:?}\nheartbeat_seconds = 1\n",
        path(&missing)
    ));
    let run = setup.run(&CODER);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(!run.stderr.contains("panicked"), "{}", run.stderr);
    let lines: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines.iter().any(|line| line.contains("cannot launch")),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| line.contains("cannot push SES-0001") && line.contains("minifactory sync")),
        "{lines:?}"
    );
    assert_eq!(end_of(&session(&setup)), Some(Ending::Failed));
}

// MIS-0045 milestone 2: a push never sends from a ref that cannot be read, and `run` says
// which.

// MIS-0048: the pushes after a session record send the session's ref alone, so a ref
// that cannot be read, and is none of the session's, no longer stops them; the full
// push after a save, and the push of the session's own ref, still refuse to send from
// one (tests/store/sync.rs).
#[test]
fn a_ref_that_cannot_be_read_does_not_stop_the_session_ref_reaching_the_authority() {
    let (setup, dir) = setup();
    let (bare, _log) = logged_authority(&setup);
    // A loose ref whose file is no object id: git's own push would delete it on the
    // authority. The name is none the layout reads, so only a full push meets it.
    let broken = "refs/minifactory/broken";
    let file = setup.repo.path.join(".git").join(broken);
    std::fs::write(&file, "this is not an object id\n").unwrap();
    let run = setup.run_with(&setup.repo.path, None, &[("AGENT_DIR", path(&dir))], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    let reference = "refs/minifactory/sessions/SES-0001";
    assert_eq!(
        git(
            &bare,
            &["for-each-ref", "--format=%(refname)", "refs/minifactory/"]
        ),
        // What `init` sent: the project drive and its counter (MIS-0090).
        format!("refs/minifactory/counters/drives\nrefs/minifactory/drives/DRV-0002\n{reference}"),
        "the session ref and what init sent, and the broken ref is not deleted or sent"
    );
    assert_eq!(
        git(&bare, &["rev-parse", reference]),
        setup.repo.git(&["rev-parse", reference])
    );
}

// MIS-0048 milestone 2: the pushes after a session record send the session's ref alone
// (NB-0084).

const DEC: &str = "refs/minifactory/decisions/DEC-0001";

fn synced(dir: &Path) {
    let run = run(dir, &["sync"]);
    assert_eq!(run.code, 0, "sync: {}\n{}", run.stderr, run.stdout);
}

/// The authority of `setup` (a bare repository) with DEC-0001 diverged: the authority
/// holds the rejected decision another clone pushed, the clone of `setup` the accepted
/// one. Returns the authority's path and the value of its DEC-0001.
fn with_a_diverged_decision(setup: &Setup) -> (PathBuf, String) {
    use minifactory_model::{Decision, DecisionEvent};
    let (bare, _log) = logged_authority(setup);
    let id = decision(&setup.repo.store(), "Disputed");
    synced(&setup.repo.path);
    let other = setup.repo.outside().join("other");
    git(
        &setup.repo.outside(),
        &["clone", "-q", path(&bare), path(&other)],
    );
    let init = run(&other, &["init"]);
    assert_eq!(init.code, 0, "{}", init.stderr);
    synced(&other);
    let reject = |dir: &Path, event: DecisionEvent| {
        let store = Store::open(dir).unwrap();
        let head = store.head(id).unwrap();
        store
            .append::<Decision>(id, head, &Record::Event(event), HUMAN_ACTOR)
            .unwrap();
    };
    reject(&other, DecisionEvent::Rejected { decision: id });
    synced(&other);
    reject(&setup.repo.path, DecisionEvent::Accepted { decision: id });
    let held = git(&bare, &["rev-parse", DEC]);
    assert_ne!(held, setup.repo.git(&["rev-parse", DEC]), "not diverged");
    (bare, held)
}

#[test]
fn a_heartbeat_moves_the_session_ref_while_another_ref_diverged() {
    let (setup, dir) = setup();
    let (bare, held) = with_a_diverged_decision(&setup);
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_DIR", path(&dir)),
            ("AGENT_MODE", "pause"),
            ("AGENT_PAUSE", "3"),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(sync_warnings(&run.stderr), 0, "{}", run.stderr);
    let reference = "refs/minifactory/sessions/SES-0001";
    assert_eq!(
        git(&bare, &["rev-parse", reference]),
        setup.repo.git(&["rev-parse", reference]),
        "the authority holds the end of the session"
    );
    assert_eq!(git(&bare, &["rev-parse", DEC]), held, "DEC-0001 unchanged");
}

#[test]
fn a_decision_never_synced_is_not_sent_by_run() {
    let (setup, dir) = setup();
    let (bare, _log) = logged_authority(&setup);
    decision(&setup.repo.store(), "Local only");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_DIR", path(&dir)),
            ("AGENT_MODE", "pause"),
            ("AGENT_PAUSE", "2.5"),
        ],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    let held = git(
        &bare,
        &["for-each-ref", "--format=%(refname)", "refs/minifactory/"],
    );
    // What `init` sent: the project drive and its counter (MIS-0090).
    assert_eq!(
        held,
        "refs/minifactory/counters/drives\nrefs/minifactory/drives/DRV-0002\nrefs/minifactory/sessions/SES-0001"
    );
}

/// Run by [`the_suite_helper_does_not_pass_an_inherited_session_on`] in a test process
/// that has `MINIFACTORY_SESSION` set: a question asked through the suite's helper sees
/// no session.
#[test]
#[ignore = "run by the_suite_helper_does_not_pass_an_inherited_session_on"]
fn the_suite_helper_with_a_session_in_its_environment() {
    assert!(std::env::var_os("MINIFACTORY_SESSION").is_some());
    let repo = Repo::new();
    let output = minifactory(&repo.path)
        .env("MINIFACTORY_ROLE", "coder")
        .args(["question", "ask", "Which one?"])
        .timeout(WAIT)
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("MINIFACTORY_SESSION is not set"),
        "{stderr}"
    );
}

#[test]
fn the_suite_helper_does_not_pass_an_inherited_session_on() {
    let output = output_with_deadline(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "run_push::the_suite_helper_with_a_session_in_its_environment",
                "--ignored",
                "--test-threads=1",
            ])
            .env("MINIFACTORY_SESSION", "SES-0001"),
        "the_suite_helper_does_not_pass_an_inherited_session_on",
        WAIT,
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "{stdout}");
    assert!(stdout.contains("1 passed"), "{stdout}");
}

// MIS-0056 milestone 4: an authority whose URL is relative is read against the main root.

#[test]
fn a_relative_authority_url_takes_the_session_pushes_of_a_coder_run_in_its_worktree() {
    let (setup, dir) = setup();
    crate::drive::code_commit(&setup.repo);
    let added = setup.repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(added.code, 0, "{}", added.stderr);
    let wt = setup
        .repo
        .path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees/MIS-0001");
    // `../authority.git` names the bare repository next to the main root.
    let bare = setup.repo.path.parent().unwrap().join("authority.git");
    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    setup
        .repo
        .git(&["remote", "add", "origin", "../authority.git"]);
    step(&setup.repo.path, &["init", "--authority", "origin"]);
    let run = setup.run_with(&wt, None, &[("AGENT_DIR", path(&dir))], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "", "no push warning");
    let reference = "refs/minifactory/sessions/SES-0001";
    assert_eq!(
        git(&bare, &["rev-parse", reference]),
        setup.repo.git(&["rev-parse", reference])
    );
}
