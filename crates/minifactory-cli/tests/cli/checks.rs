//! `minifactory checks`, end to end: the checks are shell scripts written in the
//! repository's `.minifactory/checks.toml`.

use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use super::common::{Repo, Run, WAIT, wait_with_deadline, write_file};

const FILE: &str = ".minifactory/checks.toml";

/// One `[[check]]` running `script` through `sh -c`.
fn check(name: &str, script: &str, timeout: Option<u64>) -> String {
    let mut text = format!("[[check]]\nname = {name:?}\ncommand = [\"sh\", \"-c\", {script:?}]\n");
    if let Some(seconds) = timeout {
        text.push_str(&format!("timeout_seconds = {seconds}\n"));
    }
    text.push('\n');
    text
}

fn repo_with(text: &str) -> Repo {
    let repo = Repo::new();
    write_file(&repo.path, FILE, text);
    repo
}

fn log(repo: &Repo, name: &str) -> String {
    std::fs::read_to_string(repo.path.join(format!(".minifactory/checks/{name}.log"))).unwrap()
}

fn lines(run: &Run) -> Vec<&str> {
    run.stdout.lines().collect()
}

#[test]
fn three_passing_checks_exit_0_with_a_line_each_in_order() {
    let repo = repo_with(
        &[
            check("one", "true", None),
            check("two", "echo hi", None),
            check("three", "true", None),
        ]
        .concat(),
    );
    let run = repo.run(&["checks"]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let lines = lines(&run);
    assert_eq!(lines.len(), 3, "{lines:?}");
    for (line, name) in lines.iter().zip(["one", "two", "three"]) {
        assert!(line.starts_with(&format!("check {name} ")), "{line}");
        assert!(line.contains("passed"), "{line}");
    }
    assert_eq!(log(&repo, "two"), "hi\n");
}

#[test]
fn a_failing_check_stops_the_run_and_shows_its_log() {
    let repo = Repo::new();
    let marker = repo.outside().join("third-ran");
    let third = format!("touch {}", marker.display());
    write_file(
        &repo.path,
        FILE,
        &[
            check("one", "true", None),
            check("two", "echo boom-line; echo err-line >&2; exit 3", None),
            check("three", &third, None),
        ]
        .concat(),
    );
    let run = repo.run(&["checks"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let lines = lines(&run);
    assert!(lines[0].starts_with("check one passed "), "{lines:?}");
    assert!(lines[1].starts_with("check two "), "{lines:?}");
    assert!(
        lines[1].contains(" failed ") && lines[1].ends_with(" code 3"),
        "{lines:?}"
    );
    assert!(run.stdout.contains("boom-line"), "{}", run.stdout);
    assert!(run.stdout.contains("err-line"), "{}", run.stdout);
    assert!(run.stdout.contains("checks/two.log"), "{}", run.stdout);
    assert!(!run.stdout.contains("three"), "{}", run.stdout);
    assert!(!marker.exists(), "the third check started");
}

#[test]
fn a_failing_check_shows_exactly_the_last_20_lines_of_its_log() {
    let repo = repo_with(&check(
        "loud",
        "i=1; while [ $i -le 25 ]; do echo line-$i; i=$((i+1)); done; exit 1",
        None,
    ));
    let run = repo.run(&["checks"]);
    assert_eq!(run.code, 1);
    for kept in 6..=25 {
        assert!(
            run.stdout
                .lines()
                .any(|l| l == format!("output line-{kept}")),
            "{kept}: {}",
            run.stdout
        );
    }
    for dropped in 1..=5 {
        assert!(
            !run.stdout
                .lines()
                .any(|l| l == format!("output line-{dropped}")),
            "{dropped}"
        );
    }
    // The log itself is whole.
    assert_eq!(log(&repo, "loud").lines().count(), 25);
}

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill")
        .args(["-0", pid])
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}

#[test]
fn a_check_past_its_timeout_is_stopped_with_its_children() {
    let repo = Repo::new();
    let pidfile = repo.outside().join("child.pid");
    let script = format!("sleep 30 & echo $! > {}; wait", pidfile.display());
    write_file(
        &repo.path,
        FILE,
        &[
            check("slow", &script, Some(1)),
            check("after", "true", None),
        ]
        .concat(),
    );
    let start = Instant::now();
    let run = repo.run(&["checks"]);
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert!(
        run.stdout.lines().next().unwrap().contains(" timed-out "),
        "{}",
        run.stdout
    );
    assert!(!run.stdout.contains("after"), "{}", run.stdout);
    let pid = std::fs::read_to_string(&pidfile).unwrap();
    assert!(!alive(pid.trim()), "the child is still running");
}

#[test]
fn an_interrupt_during_a_check_ends_the_run_with_the_checks_code() {
    let repo = Repo::new();
    let started = repo.outside().join("started");
    let later = repo.outside().join("later");
    let script = format!(
        "trap 'exit 130' INT; touch {}; while :; do sleep 0.1; done",
        started.display()
    );
    write_file(
        &repo.path,
        FILE,
        &[
            check("trapping", &script, Some(60)),
            check("after", &format!("touch {}", later.display()), None),
        ]
        .concat(),
    );
    let child = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .arg("checks")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    while !started.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(started.exists(), "the check never started");
    // To checks alone, as a terminal would not: the check is in a group of its own.
    let killed = std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let output = wait_with_deadline(
        child,
        "an_interrupt_during_a_check_ends_the_run_with_the_checks_code",
        WAIT,
    );
    assert_eq!(output.status.code(), Some(130), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.lines().next().unwrap().contains("interrupted"),
        "{stdout}"
    );
    assert!(!later.exists(), "a later check started");
}

#[test]
fn an_interrupted_check_that_exits_0_keeps_its_own_code_in_json_and_the_command_exits_130() {
    let repo = Repo::new();
    let started = repo.outside().join("started");
    let script = format!(
        "trap 'exit 0' INT; touch {}; while :; do sleep 0.1; done",
        started.display()
    );
    write_file(&repo.path, FILE, &check("trapping", &script, Some(60)));
    let child = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .args(["--json", "checks"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    while !started.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(started.exists(), "the check never started");
    let killed = std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let output = wait_with_deadline(
        child,
        "an_interrupted_check_that_exits_0_keeps_its_own_code_in_json_and_the_command_exits_130",
        WAIT,
    );
    assert_eq!(output.status.code(), Some(130), "{output:?}");
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["checks"][0]["result"], "interrupted", "{json}");
    assert_eq!(json["checks"][0]["code"], 0, "{json}");
}

#[test]
fn a_program_that_does_not_exist_is_not_started() {
    let repo = repo_with(
        "[[check]]\nname = \"ghost\"\ncommand = [\"/no/such/program\"]\n\n[[check]]\nname = \"after\"\ncommand = [\"true\"]\n",
    );
    let run = repo.run(&["checks"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let first = run.stdout.lines().next().unwrap();
    assert!(first.starts_with("check ghost not-started "), "{first}");
    assert!(
        first.contains("/no/such/program") || first.contains("No such file"),
        "{first}"
    );
    assert!(!run.stdout.contains("after"), "{}", run.stdout);
}

#[test]
fn a_missing_file_says_how_to_add_it_and_runs_nothing() {
    let repo = Repo::new();
    let run = repo.run(&["checks"]);
    let line = run.assert_one_line_error();
    assert!(line.contains(".minifactory/checks.toml"), "{line}");
    assert!(
        line.contains("missing") || line.contains("does not exist"),
        "{line}"
    );
    assert!(line.contains("merge"), "{line}");
    assert!(
        line.contains("git add -f .minifactory/checks.toml"),
        "{line}"
    );
    assert!(!repo.path.join(".minifactory/checks").exists());
}

#[test]
fn a_refused_file_runs_nothing_and_writes_no_log() {
    let repo = Repo::new();
    let marker = repo.outside().join("ran");
    write_file(
        &repo.path,
        FILE,
        &[
            check("good", &format!("touch {}", marker.display()), None),
            check("../bad", "true", None),
        ]
        .concat(),
    );
    let run = repo.run(&["checks"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("checks.toml"), "{line}");
    assert!(!marker.exists(), "a check ran");
    assert!(!repo.path.join(".minifactory/checks").exists());
}

#[test]
fn outside_a_worktree_it_fails_on_one_line() {
    let repo = Repo::new();
    let run = super::common::run(&repo.outside(), &["checks"]);
    run.assert_one_line_error();
}

#[test]
fn the_log_is_overwritten_by_the_next_run() {
    let repo = repo_with(&check("count", "echo run >> /dev/null; date +%N", None));
    let first = {
        assert_eq!(repo.run(&["checks"]).code, 0);
        log(&repo, "count")
    };
    std::thread::sleep(Duration::from_millis(5));
    assert_eq!(repo.run(&["checks"]).code, 0);
    let second = log(&repo, "count");
    assert_eq!(second.lines().count(), 1, "{second}");
    assert_ne!(first, second);
}

#[test]
fn json_for_a_passing_run() {
    let repo = repo_with(&[check("a", "true", None), check("b", "true", Some(5))].concat());
    let run = repo.run(&["--json", "checks"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    assert_eq!(json["passed"], true);
    let checks = json["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 2);
    assert_eq!(checks[0]["name"], "a");
    assert_eq!(checks[1]["name"], "b");
    assert_eq!(checks[0]["result"], "passed");
    assert_eq!(checks[0]["code"], 0);
    assert!(checks[0]["seconds"].is_number());
    assert!(checks[0]["log"].as_str().unwrap().ends_with("checks/a.log"));
}

#[test]
fn json_for_a_failing_run_lists_only_the_checks_that_ran() {
    let repo = repo_with(
        &[
            check("a", "true", None),
            check("b", "exit 3", None),
            check("c", "true", None),
        ]
        .concat(),
    );
    let run = repo.run(&["--json", "checks"]);
    assert_eq!(run.code, 1);
    let json = run.json();
    assert_eq!(json["passed"], false);
    let checks = json["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 2);
    assert_eq!(checks[1]["result"], "failed");
    assert_eq!(checks[1]["code"], 3);
}

#[test]
fn json_for_a_timeout_has_no_code() {
    let repo = repo_with(&check("slow", "sleep 30", Some(1)));
    let json = repo.run(&["--json", "checks"]).json();
    assert_eq!(json["checks"][0]["result"], "timed out");
    assert!(json["checks"][0].get("code").is_none() || json["checks"][0]["code"].is_null());
}

fn checks_run_in(dir: &Path) -> Run {
    super::common::run(dir, &["checks"])
}

#[test]
fn from_a_subdirectory_the_checks_run_in_the_root() {
    let repo = repo_with(&check("where", "pwd; ls .minifactory/checks.toml", None));
    let sub = repo.path.join("a/b");
    std::fs::create_dir_all(&sub).unwrap();
    let run = checks_run_in(&sub);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let root = std::fs::canonicalize(&repo.path).unwrap();
    let printed = log(&repo, "where");
    assert_eq!(printed.lines().next().unwrap(), root.to_str().unwrap());
}

#[test]
fn an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130() {
    // The first check marks its end and exits; the test signals `checks` at once, which
    // lands between the checks, before `checks` has seen the first one end. The second
    // check does not start, nor the third, the summary names `interrupted`, and the code
    // is 130. With no watch the window between two checks would end the command by the
    // signal itself.
    //
    // The signal is sent from this process: spawning `kill(1)` takes milliseconds under
    // load, long enough for `checks` to start the second check first, which DEC-0026
    // allows. A round where the second check had started before the signal was sent
    // says nothing about the interrupt, so it is skipped and counted apart. The test
    // cannot always tell: under heavy load it can be descheduled between reading the
    // marker and sending the signal. A second check that the summary calls interrupted
    // was running when the signal reached `checks`, so that round is skipped too; one
    // that started after the signal is reported as passed, and fails the round.
    const WANTED: usize = 5;
    const MAX_ROUNDS: usize = 200;
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut failures = Vec::new();
    let mut counted = 0;
    let mut skipped = 0;
    for round in 0..MAX_ROUNDS {
        if counted >= WANTED || Instant::now() >= deadline {
            break;
        }
        let repo = Repo::new();
        let ended = repo.outside().join("ended");
        let later = repo.outside().join("later");
        let second_started = repo.outside().join("second-started");
        write_file(
            &repo.path,
            FILE,
            &[
                check("first", &format!("touch {}", ended.display()), None),
                check(
                    "second",
                    &format!("touch {}; sleep 5", second_started.display()),
                    Some(60),
                ),
                check("third", &format!("touch {}", later.display()), None),
            ]
            .concat(),
        );
        let child = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
            .current_dir(&repo.path)
            .env_remove("MINIFACTORY_ROLE")
            .arg("checks")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        while !ended.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        let started_before_the_signal = second_started.exists();
        let pid = rustix::process::Pid::from_raw(child.id().try_into().unwrap()).unwrap();
        rustix::process::kill_process(pid, rustix::process::Signal::INT).unwrap();
        let output = wait_with_deadline(
            child,
            "an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130",
            WAIT,
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        if started_before_the_signal
            || (second_started.exists() && stdout.contains("check second interrupted"))
        {
            skipped += 1;
            continue;
        }
        counted += 1;
        if output.status.code() != Some(130)
            || !stdout.contains("interrupted")
            || second_started.exists()
            || later.exists()
        {
            failures.push(format!(
                "round {round}: {:?} {stdout:?} second={} later={}",
                output.status,
                second_started.exists(),
                later.exists()
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert!(
        counted >= WANTED,
        "only {counted} rounds counted of {WANTED}: the second check had already started in \
         {skipped} rounds, so the interrupt was not tested"
    );
}
