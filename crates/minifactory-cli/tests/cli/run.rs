//! MIS-0010: `minifactory run` launches one agent session for a role on a mission. The
//! agent is a fake: a shell script that prints what it was given.

use std::path::{Path, PathBuf};

use crate::common::*;

/// The fake agent: prints its role marker, its arguments and its directory, touches the
/// file `AGENT_MARK` names so a test can tell it ran, and exits with `AGENT_EXIT`.
const AGENT: &str = r#"#!/bin/sh
printf 'role=[%s]\n' "${MINIFACTORY_ROLE-unset}"
for arg in "$@"; do printf 'arg=[%s]\n' "$arg"; done
printf 'pwd=[%s]\n' "$(pwd -P)"
if [ -n "$AGENT_MARK" ]; then : > "$AGENT_MARK"; fi
exit "${AGENT_EXIT:-0}"
"#;

const PROMPT: &str = "You are the {role} of {mission}, lane {lane}.";

/// A repository with a ready MIS-0001, the fake agent outside it, and the configuration
/// that launches it.
struct Setup {
    repo: Repo,
    agent: PathBuf,
    /// The file the agent touches when it runs.
    mark: PathBuf,
}

impl Setup {
    fn new() -> Self {
        let setup = Self::bare();
        ready_mission(&setup.repo.path);
        setup
    }

    /// The agent and its configuration, with no mission.
    fn bare() -> Self {
        let repo = Repo::new();
        let outside = repo.outside();
        let agent = outside.join("agent.sh");
        std::fs::write(&agent, AGENT).unwrap();
        let setup = Self {
            mark: outside.join("ran"),
            agent,
            repo,
        };
        setup.config(&format!(
            "command = [\"/bin/sh\", {:?}]\nprompt = {PROMPT:?}\n",
            setup.agent.to_str().unwrap()
        ));
        setup
    }

    fn config_path(&self) -> PathBuf {
        self.repo.path.join(".minifactory").join("agent.toml")
    }

    fn config(&self, text: &str) {
        write_file(&self.repo.path, ".minifactory/agent.toml", text);
    }

    fn agent(&self) -> &str {
        self.agent.to_str().unwrap()
    }

    /// `minifactory run` with `args`, as the human, in `dir`, with the caller's role
    /// marker set to `marker` or unset.
    fn run_in(&self, dir: &Path, marker: Option<&str>, args: &[&str]) -> Run {
        let mut command = minifactory(dir);
        command.env("AGENT_MARK", &self.mark);
        if let Some(marker) = marker {
            command.env("MINIFACTORY_ROLE", marker);
        }
        let output = command.args(args).output().unwrap();
        Run {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    fn run(&self, args: &[&str]) -> Run {
        self.run_in(&self.repo.path, None, args)
    }

    fn ran(&self) -> bool {
        self.mark.exists()
    }
}

// Milestone 1: the launch plan.

#[test]
fn dry_run_prints_the_command_the_arguments_and_the_one_environment_change() {
    let setup = Setup::new();
    let run = setup.run(&["run", "MIS-0001", "coder", "--lane", "full", "--dry-run"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(
        lines,
        [
            "command: /bin/sh".to_owned(),
            format!(
                "arguments: {:?} {:?}",
                setup.agent(),
                "You are the coder of MIS-0001, lane full."
            ),
            "environment: MINIFACTORY_ROLE=coder".to_owned(),
        ],
        "{}",
        run.stdout
    );
    assert!(!setup.ran(), "a dry run launched the agent");
}

#[test]
fn dry_run_with_json_prints_the_plan_as_one_value() {
    let setup = Setup::new();
    let run = setup.run(&[
        "run",
        "MIS-0001",
        "coder",
        "--lane",
        "light",
        "--dry-run",
        "--json",
    ]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(value["mission"], "MIS-0001");
    assert_eq!(value["role"], "coder");
    assert_eq!(value["command"], "/bin/sh");
    assert_eq!(
        value["arguments"],
        serde_json::json!([setup.agent(), "You are the coder of MIS-0001, lane light."])
    );
    assert_eq!(
        value["environment"],
        serde_json::json!({ "MINIFACTORY_ROLE": "coder" })
    );
    assert!(!setup.ran(), "a dry run launched the agent");
}

#[test]
fn dry_run_shows_the_exact_role_word_whatever_marker_the_human_caller_has() {
    let setup = Setup::new();
    // Each of these is the human (NB-0035): none is an agent role word.
    for marker in [
        None,
        Some(""),
        Some("agent:reviewer"),
        Some("Reviewer"),
        Some("human"),
    ] {
        let run = setup.run_in(
            &setup.repo.path,
            marker,
            &["run", "MIS-0001", "coder", "--lane", "full", "--dry-run"],
        );
        assert_eq!(run.code, 0, "{marker:?}: {}", run.stderr);
        assert!(
            run.stdout
                .lines()
                .any(|line| line == "environment: MINIFACTORY_ROLE=coder"),
            "{marker:?}: {}",
            run.stdout
        );
    }
    assert!(!setup.ran());
}

/// Asserts `run` failed on one line naming the configuration file and `names`, and
/// launched nothing.
fn config_refused(setup: &Setup, run: &Run, names: &[&str]) {
    let line = run.assert_one_line_error();
    let file = setup.config_path();
    assert!(
        line.contains(&file.display().to_string()),
        "the file is not named: {line}"
    );
    for name in names {
        assert!(line.contains(name), "{name} is not named: {line}");
    }
    assert!(line.contains("fix:"), "{line}");
    assert!(!setup.ran(), "the agent ran: {line}");
}

#[test]
fn a_missing_config_names_the_file_and_launches_nothing() {
    let setup = Setup::new();
    std::fs::remove_file(setup.config_path()).unwrap();
    for args in [
        &["run", "MIS-0001", "coder", "--lane", "full"][..],
        &["run", "MIS-0001", "coder", "--lane", "full", "--dry-run"][..],
    ] {
        let run = setup.run(args);
        config_refused(&setup, &run, &["does not exist"]);
    }
}

#[test]
fn a_malformed_config_names_the_file_and_the_key_and_launches_nothing() {
    let setup = Setup::new();
    let agent = format!("{:?}", setup.agent());
    let cases: [(String, &[&str]); 7] = [
        (format!("prompt = {PROMPT:?}\n"), &["command", "missing"]),
        (
            format!("command = [\"/bin/sh\", {agent}]\n"),
            &["prompt", "missing"],
        ),
        (
            format!(
                "command = \"/bin/sh {}\"\nprompt = {PROMPT:?}\n",
                setup.agent()
            ),
            &["command"],
        ),
        (format!("command = []\nprompt = {PROMPT:?}\n"), &["command"]),
        (
            format!("command = [\"/bin/sh\", {agent}]\nprompt = 3\n"),
            &["prompt"],
        ),
        (
            format!("command = [\"/bin/sh\", {agent}]\nprompt = {PROMPT:?}\nmodel = \"opus\"\n"),
            &["model", "unknown"],
        ),
        (
            format!("command = [\"/bin/sh\", {agent}]\nprompt = \"{{role}} of {{mision}}\"\n"),
            &["prompt", "{mision}"],
        ),
    ];
    for (text, names) in cases {
        setup.config(&text);
        for dry in [false, true] {
            let mut args = vec!["run", "MIS-0001", "coder", "--lane", "full"];
            if dry {
                args.push("--dry-run");
            }
            let run = setup.run(&args);
            config_refused(&setup, &run, names);
        }
    }
}

#[test]
fn a_config_that_is_not_toml_names_the_file_and_the_line() {
    let setup = Setup::new();
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = \n",
        setup.agent()
    ));
    let run = setup.run(&["run", "MIS-0001", "coder", "--lane", "full"]);
    config_refused(&setup, &run, &["line 2"]);
}

#[test]
fn a_prompt_naming_the_lane_needs_the_lane() {
    let setup = Setup::new();
    let run = setup.run(&["run", "MIS-0001", "coder", "--dry-run"]);
    config_refused(&setup, &run, &["prompt", "{lane}", "--lane"]);
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = \"{{role}} of {{mission}}\"\n",
        setup.agent()
    ));
    let run = setup.run(&["run", "MIS-0001", "coder", "--dry-run"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.contains("\"coder of MIS-0001\""),
        "{}",
        run.stdout
    );
}

#[test]
fn run_on_a_mission_that_does_not_exist_launches_nothing() {
    let setup = Setup::bare();
    let run = setup.run(&["run", "MIS-0001", "coder", "--lane", "full"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0001"), "{line}");
    assert!(!setup.ran());
    let run = setup.run(&["run", "MIL-0001", "coder", "--lane", "full"]);
    run.assert_one_line_error();
    assert!(!setup.ran());
}

#[test]
fn run_takes_only_an_agent_role() {
    let setup = Setup::new();
    for role in ["human", "human via mcp"] {
        let run = setup.run(&["run", "MIS-0001", role, "--lane", "full", "--dry-run"]);
        let line = run.assert_one_line_error();
        assert!(line.contains("author, coder, reviewer, fixer"), "{line}");
    }
    let run = setup.run(&["run", "MIS-0001", "orchestrator", "--lane", "full"]);
    run.assert_one_line_error();
    assert!(!setup.ran());
}
