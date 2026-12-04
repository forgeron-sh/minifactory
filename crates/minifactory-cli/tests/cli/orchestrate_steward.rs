//! MIS-0092: `minifactory orchestrate` launches a steward session between two missions,
//! once `[steward] every` missions are done since the last steward session ended
//! (DEC-0051). The agent is the fake of `orchestrate`, behind a wrapper that answers for
//! the steward and slows the coder that follows one.

use std::os::unix::process::CommandExt;
use std::process::Stdio;
use std::time::{Duration, Instant};

use minifactory_model::{Ending, MissionState, Role, Session, SessionEnd};
use serde_json::{Value, json};

use crate::common::*;
use crate::orchestrate::Fx;

const RULES: &str = ".minifactory/rules.toml";

const INBOX_RULE: &str = r#"
[[rule]]
name = "question-left-open"
types = ["question"]
status = ["open"]
at_least = 1

[rule.inbox]
title = "A question is open"
"#;

/// Answers for the steward, by `STEWARD_MODE`: `exit0` (the default), `exit7` or `hang`
/// (waits for an interrupt, touching `AGENT_TRAP`). Every other role runs the fake agent
/// of `orchestrate`, after a pause of 1.1 s for a coder started after a steward ended:
/// that mission's `done` then falls in a later second than the steward's end, which the
/// count needs (it counts strictly after).
fn wrapper(agent: &str) -> String {
    format!(
        r#"#!/bin/sh
if [ "$MINIFACTORY_ROLE" = steward ]; then
    printf 'start steward %s %s\n' "$(pwd -P)" "$(date +%s%N)" >> "$AGENT_LOG"
    : > "$AGENT_STATE/steward_ran"
    case "$STEWARD_MODE" in
    exit7) exit 7 ;;
    hang)
        sleep 300 &
        trap 'kill "$!"; sleep 1; exit 9' INT TERM
        : > "$AGENT_TRAP"
        wait
        ;;
    esac
    exit 0
fi
if [ "$MINIFACTORY_ROLE" = coder ] && [ -e "$AGENT_STATE/steward_ran" ]; then
    rm -f "$AGENT_STATE/steward_ran"
    sleep 1.1
fi
exec /bin/sh {agent:?} "$@"
"#
    )
}

/// A fixture with `missions` ready missions, the agent behind the wrapper, and `rules`
/// committed as the rules file when given. `prompt` is the agent's prompt.
fn fixture(missions: u32, rules: Option<&str>, prompt: &str) -> Fx {
    let fx = Fx::new();
    for _ in 1..missions {
        fx.add_mission(true);
    }
    let outside = fx.repo.outside();
    let agent = outside.join("agent.sh");
    let wrap = outside.join("wrapper.sh");
    std::fs::write(&wrap, wrapper(agent.to_str().unwrap())).unwrap();
    write_file(
        &fx.xdg,
        "minifactory/agent.toml",
        &format!(
            "command = [\"/bin/sh\", {:?}]\nprompt = {prompt:?}\n[models]\nsteward = \"haiku\"\n",
            wrap.to_str().unwrap()
        ),
    );
    if let Some(rules) = rules {
        write_file(&fx.repo.path, RULES, rules);
        fx.repo.git(&["add", "-f", RULES]);
        fx.repo.git(&["commit", "-q", "-m", "rules"]);
    }
    fx
}

const PROMPT: &str = "You are the {role} of {mission}.";

fn every(n: u32) -> String {
    format!("[steward]\nevery = {n}\n")
}

fn stewards(fx: &Fx) -> Vec<Session> {
    fx.sessions()
        .into_iter()
        .filter(|session| session.role == Role::Steward)
        .collect()
}

/// The index of the first line that is `line` or starts with `line` and a space.
fn at(run: &Run, start: &str) -> usize {
    run.stdout
        .lines()
        .position(|line| line == start || line.starts_with(&format!("{start} ")))
        .unwrap_or_else(|| panic!("no line {start:?} in {}{}", run.stdout, run.stderr))
}

fn ok(run: &Run) {
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
}

fn all_merged(fx: &Fx, count: u32) {
    for number in 1..=count {
        assert_eq!(fx.mission_n(number).state, MissionState::Done, "{number}");
    }
}

fn json_of(run: &Run) -> Value {
    serde_json::from_str(run.stdout.lines().last().unwrap()).unwrap()
}

#[test]
fn one_steward_follows_the_second_mission_and_precedes_the_third_coder() {
    let fx = fixture(3, Some(&every(2)), PROMPT);
    let run = fx.queue(&[], &[]);
    ok(&run);
    all_merged(&fx, 3);
    assert_eq!(
        fx.launched(),
        [
            "coder", "reviewer", "coder", "reviewer", "steward", "coder", "reviewer"
        ]
    );
    let all = stewards(&fx);
    assert_eq!(all.len(), 1, "{all:?}");
    let session = all[0].id;
    assert!(matches!(
        all[0].end,
        Some(SessionEnd::Ended {
            how: Ending::Exited { code: 0 },
            ..
        })
    ));
    let line = format!("steward {session} after MIS-0002");
    assert_eq!(
        at(&run, &line),
        at(&run, "mission MIS-0002 merged") + 1,
        "{}",
        run.stdout
    );
    // None after the third: one mission is done since, of two.
    assert!(!run.stdout.contains("after MIS-0003"), "{}", run.stdout);
    assert_eq!(run.stdout.matches("steward ").count(), 1, "{}", run.stdout);
}

#[test]
fn with_every_1_one_steward_follows_each_mission_and_the_json_lists_them() {
    let fx = fixture(2, Some(&every(1)), PROMPT);
    let run = fx.queue(&[], &["--json"]);
    ok(&run);
    all_merged(&fx, 2);
    assert_eq!(
        fx.launched(),
        [
            "coder", "reviewer", "steward", "coder", "reviewer", "steward"
        ]
    );
    let all = stewards(&fx);
    assert_eq!(all.len(), 2, "{all:?}");
    let value = json_of(&run);
    assert_eq!(
        value["stewards"],
        json!([
            { "after": "MIS-0001", "session": all[0].id.to_string(), "cause": null },
            { "after": "MIS-0002", "session": all[1].id.to_string(), "cause": null },
        ]),
        "{value}"
    );
    assert_eq!(value["merged"], true);
}

#[test]
fn a_steward_that_exits_7_resets_the_count_and_changes_no_exit_code() {
    let fx = fixture(2, Some(&every(1)), PROMPT);
    let run = fx.queue(&[("STEWARD_MODE", "exit7")], &[]);
    ok(&run);
    all_merged(&fx, 2);
    let all = stewards(&fx);
    assert_eq!(all.len(), 2, "{all:?}");
    for session in &all {
        assert!(
            matches!(
                session.end,
                Some(SessionEnd::Ended {
                    how: Ending::Exited { code: 7 },
                    ..
                })
            ),
            "{session:?}"
        );
    }
    assert_eq!(
        fx.launched(),
        [
            "coder", "reviewer", "steward", "coder", "reviewer", "steward"
        ]
    );
}

#[test]
fn a_running_steward_session_blocks_the_launch_and_the_run_still_merges() {
    let fx = fixture(1, Some(&every(1)), PROMPT);
    let running =
        crate::steward::steward_session(&fx.repo.store(), "desk", crate::sessions::now(), &[]);
    let run = fx.queue(&[], &[]);
    ok(&run);
    all_merged(&fx, 1);
    assert_eq!(fx.launched(), ["coder", "reviewer"]);
    assert_eq!(stewards(&fx).len(), 1);
    let line = run
        .stdout
        .lines()
        .find(|line| line.starts_with("steward "))
        .unwrap_or_else(|| panic!("no steward line in {}", run.stdout));
    assert!(
        line.starts_with("steward not launched after MIS-0001: "),
        "{line}"
    );
    assert!(line.contains(&running.to_string()), "{line}");
}

#[test]
fn an_interrupt_during_the_steward_session_ends_the_run_between_missions() {
    let fx = fixture(2, Some(&every(1)), PROMPT);
    let trap = fx.state.join("trap");
    let child = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&fx.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .envs(fx.envs())
        .env("STEWARD_MODE", "hang")
        .arg("orchestrate")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // Its own group, as a foreground program of a terminal has.
        .process_group(0)
        .spawn()
        .unwrap();
    // Only the steward touches the trap: the fake agent's coder does not hang here.
    let deadline = Instant::now() + Duration::from_secs(20);
    while !trap.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(trap.exists(), "the steward session never started");
    let sent = std::process::Command::new("kill")
        .args(["-INT", "--", &format!("-{}", child.id())])
        .status()
        .unwrap();
    assert!(sent.success());
    let output = child.wait_with_output().unwrap();
    let run = Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    };
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let error = run.stderr.trim_end().lines().last().unwrap_or_default();
    assert!(error.starts_with("minifactory: orchestrate"), "{error}");
    let all = stewards(&fx);
    assert_eq!(all.len(), 1, "{all:?}");
    assert!(
        matches!(
            all[0].end,
            Some(SessionEnd::Ended {
                how: Ending::Interrupted,
                ..
            })
        ),
        "{:?}",
        all[0]
    );
    // MIS-0001 merged, no coder started for MIS-0002, which is not reached.
    assert_eq!(fx.launched(), ["coder", "reviewer", "steward"]);
    assert_eq!(fx.mission_n(1).state, MissionState::Done);
    assert_eq!(fx.mission_n(2).state, MissionState::Ready);
    assert_eq!(
        at(&run, "mission MIS-0002 not-reached"),
        run.stdout.lines().count() - 1,
        "{}",
        run.stdout
    );
}

#[test]
fn without_a_steward_table_nothing_is_launched_and_nothing_is_said() {
    for rules in [None, Some(INBOX_RULE)] {
        let fx = fixture(2, rules, PROMPT);
        let run = fx.queue(&[], &["--json"]);
        ok(&run);
        all_merged(&fx, 2);
        assert_eq!(fx.launched(), ["coder", "reviewer", "coder", "reviewer"]);
        assert!(stewards(&fx).is_empty());
        let value = json_of(&run);
        assert!(value.get("stewards").is_none(), "{value}");
        assert!(!run.stdout.contains("steward"), "{}", run.stdout);
        let text = fixture(1, rules, PROMPT).queue(&[], &[]);
        assert!(!text.stdout.contains("steward"), "{}", text.stdout);
    }
}

#[test]
fn a_refused_rules_file_launches_none_says_so_and_the_queue_merges() {
    let fx = fixture(2, Some("[steward]\nevery = 0\n"), PROMPT);
    let run = fx.queue(&[], &[]);
    ok(&run);
    all_merged(&fx, 2);
    assert!(stewards(&fx).is_empty());
    for mission in ["MIS-0001", "MIS-0002"] {
        let line = run
            .stdout
            .lines()
            .find(|line| line.starts_with(&format!("steward not launched after {mission}: ")))
            .unwrap_or_else(|| panic!("no line for {mission} in {}", run.stdout));
        assert!(line.contains("steward.every"), "{line}");
    }
}

#[test]
fn an_empty_queue_with_the_table_says_queue_empty_and_nothing_else() {
    let fx = fixture(1, Some(&every(1)), PROMPT);
    ok(&fx.queue(&[], &[]));
    let run = fx.queue(&[], &[]);
    ok(&run);
    assert_eq!(run.stdout, "queue empty\n");
    assert_eq!(stewards(&fx).len(), 1);
    assert_eq!(
        json_of(&fx.queue(&[], &["--json"])),
        json!({ "merged": true, "missions": [] })
    );
}

#[test]
fn a_launch_that_recorded_no_session_is_not_tried_again_in_the_same_run() {
    // `{difficulty}` is the coder's and the reviewer's, and the steward has no mission:
    // its `run` is refused before it records a session.
    let fx = fixture(2, Some(&every(1)), "You are the {role} at {difficulty}.");
    let run = fx.queue(&[], &[]);
    ok(&run);
    all_merged(&fx, 2);
    assert!(stewards(&fx).is_empty());
    let first = run
        .stdout
        .lines()
        .find(|line| line.starts_with("steward not launched after MIS-0001: "))
        .unwrap_or_else(|| panic!("{}", run.stdout));
    assert!(first.contains("no steward session"), "{first}");
    let second = run
        .stdout
        .lines()
        .find(|line| line.starts_with("steward not launched after MIS-0002: "))
        .unwrap_or_else(|| panic!("{}", run.stdout));
    assert!(second.contains("earlier"), "{second}");
    // `run --steward` was started once, so its refusal is printed once.
    assert_eq!(
        run.stderr.matches("cannot run the steward").count(),
        1,
        "{}",
        run.stderr
    );
    assert_eq!(fx.launched(), ["coder", "reviewer", "coder", "reviewer"]);
}

#[test]
fn the_timeout_is_passed_on_to_the_steward_run() {
    let fx = fixture(1, Some(&every(1)), PROMPT);
    let run = fx.queue(&[], &["--timeout", "120"]);
    ok(&run);
    assert_eq!(stewards(&fx).len(), 1);
}
