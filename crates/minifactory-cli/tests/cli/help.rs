//! MIS-0061 milestone 6: `--help` lists the commands in circles, hides the agents' circle
//! and the repair commands, and ends with the exit codes (DEC-0040, DEC-0041).

use crate::common::*;

/// The commands listed under `heading`: the first word of each indented line after it.
fn under(help: &str, heading: &str) -> Vec<String> {
    let mut lines = help
        .lines()
        .skip_while(|line| *line != format!("{heading}:"));
    assert!(lines.next().is_some(), "no heading {heading} in\n{help}");
    lines
        .take_while(|line| line.starts_with("  "))
        .map(|line| line.split_whitespace().next().unwrap().to_owned())
        .collect()
}

fn headings(help: &str) -> Vec<&str> {
    help.lines()
        .filter(|line| !line.starts_with(' ') && line.ends_with(':'))
        .collect()
}

#[test]
fn the_help_lists_work_then_read_in_their_order() {
    let repo = Repo::new();
    let run = repo.run(&["--help"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        under(&run.stdout, "Work"),
        [
            "init",
            "project",
            "login",
            "machine",
            "doctor",
            "runner",
            "decision",
            "research",
            "mission",
            "delivery",
            "pitch",
            "initiative",
            "run",
            "replay",
            "answer",
            "settings",
            "note",
            "ticket",
            "bench",
        ]
    );
    assert_eq!(
        under(&run.stdout, "Read"),
        [
            "show", "logs", "log", "list", "search", "diff", "rules", "events"
        ]
    );
    let all = headings(&run.stdout);
    assert_eq!(
        all,
        ["Work:", "Read:", "Options:", "Exit codes:"],
        "{all:?}"
    );
}

#[test]
fn the_help_of_a_human_names_no_agent_or_repair_command() {
    let repo = Repo::new();
    let run = repo.run(&["--help"]);
    let listed: Vec<String> = ["Work", "Read"]
        .iter()
        .flat_map(|heading| under(&run.stdout, heading))
        .collect();
    for hidden in [
        "instructions",
        "milestone",
        "review",
        "fix",
        "question",
        "drive",
        "worktree",
        "checks",
        "agents",
        "help",
    ] {
        assert!(!listed.iter().any(|name| name == hidden), "{hidden}");
    }
}

#[test]
fn with_an_agent_role_the_agents_circle_comes_first() {
    let repo = Repo::new();
    for role in ["author", "coder", "reviewer", "fixer"] {
        let run = run_as(&repo.path, role, &["--help"]);
        assert_eq!(run.code, 0, "{role}: {}", run.stderr);
        let all = headings(&run.stdout);
        assert_eq!(
            all,
            ["Agent:", "Work:", "Read:", "Options:", "Exit codes:"],
            "{role}: {all:?}"
        );
        assert_eq!(
            under(&run.stdout, "Agent"),
            [
                "start",
                "finish",
                "instructions",
                "milestone",
                "review",
                "fix",
                "question",
                "report",
                "drive"
            ],
            "{role}"
        );
    }
}

#[test]
fn the_help_ends_with_the_exit_codes() {
    let repo = Repo::new();
    let run = repo.run(&["--help"]);
    let tail: Vec<&str> = run.stdout.trim_end().lines().rev().take(5).collect();
    for (line, code) in tail.iter().rev().zip(["0", "1", "2", "3", "124"]) {
        assert_eq!(line.split_whitespace().next(), Some(code), "{line}");
    }
}

#[test]
fn a_hidden_command_still_answers_help_by_name() {
    let repo = Repo::new();
    for args in [
        &["instructions", "--help"][..],
        &["milestone", "--help"],
        &["review", "--help"],
        &["fix", "--help"],
        &["question", "--help"],
        &["question", "ask", "--help"],
        &["drive", "--help"],
        &["drive", "save", "--help"],
        &["drive", "create", "--help"],
        &["drive", "caps", "--help"],
        &["drive", "clean", "--help"],
        &["worktree", "--help"],
        &["checks", "--help"],
        &["agents", "--help"],
    ] {
        let run = repo.run(args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
        assert!(run.stdout.contains("Usage:"), "{args:?}: {}", run.stdout);
    }
}

#[test]
fn a_hidden_command_still_runs() {
    let repo = Repo::new();
    let run = repo.run(&["instructions", "coder"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(!run.stdout.is_empty());
    // `agents --check` reads and says whether the file is current: no file, exit 1.
    let run = repo.run(&["agents", "file", "--check"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
}

#[test]
fn a_usage_error_exits_2() {
    let repo = Repo::new();
    for args in [
        &["frobnicate"][..],
        &["run"],
        &["answer", "QST-0001"],
        &["list"],
        &["mission", "frobnicate"],
    ] {
        let run = repo.run(args);
        assert_eq!(run.code, 2, "{args:?}: {}{}", run.stdout, run.stderr);
        assert_eq!(run.stdout, "", "{args:?}");
    }
}

#[test]
fn the_help_says_anyone_answers_an_open_question_blocking_or_not() {
    let repo = Repo::new();
    let run = repo.run(&["--help"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let line = run
        .stdout
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("answer "))
        .unwrap();
    assert_eq!(
        line.strip_prefix("answer").unwrap().trim(),
        "Answer an open question, blocking or not"
    );
}

#[test]
fn an_unknown_command_or_option_is_still_a_usage_error() {
    let repo = Repo::new();
    for args in [&["no-such-command"][..], &["--no-such-option"]] {
        let run = repo.run(args);
        assert_eq!(run.code, 2, "{args:?}: {}", run.stdout);
        assert_eq!(run.stdout, "", "{args:?}");
        let line = run.assert_usage_error();
        assert!(line.contains("invalid command line"), "{line}");
        assert!(line.contains("minifactory --help"), "{line}");
    }
}

#[test]
fn the_help_of_instructions_names_five_roles_and_init_names_what_it_sets_up() {
    let repo = Repo::new();
    let run = repo.run(&["instructions", "--help"]);
    assert!(run.stdout.contains("triage"), "{}", run.stdout);
    let init = repo.run(&["init", "--help"]);
    assert_eq!(init.code, 0, "{}", init.stderr);
    for word in ["project drive", "rules.toml"] {
        assert!(init.stdout.contains(word), "{word}: {}", init.stdout);
    }
    let top = repo.run(&["--help"]);
    let line = top
        .stdout
        .lines()
        .find(|line| line.trim_start().starts_with("init "))
        .unwrap();
    assert!(line.contains("project drive"), "{line}");
}
