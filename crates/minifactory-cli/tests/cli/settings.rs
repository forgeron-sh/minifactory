//! MIS-0239 milestone 1: `minifactory settings show` and `settings set` (DEC-0074). Only
//! the human sets; the server judges the values.

use crate::common::*;

/// A repository with its store initialised.
fn repo() -> Repo {
    let repo = Repo::new();
    crate::drive::code_commit(&repo);
    step(&repo.path, &["init"]);
    repo
}

#[test]
fn show_prints_every_key_with_its_default_value() {
    let repo = repo();
    let run = repo.run(&["settings", "show"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    for line in [
        "model.coder machine",
        "fix-rounds 3",
        "merge-method merge",
        "gating-workflow none",
        "pull-request-label minifactory",
        "sessions-at-once 1",
        "steward-every 10",
        "inspection-every 50",
        "monthly-budget none",
        "budget-warning 80",
        "transcript-days 90",
        "gate.start-delivery human",
        "gate.cut-release human (fixed)",
    ] {
        assert!(
            run.stdout.lines().any(|found| found == line),
            "{line:?} missing from\n{}",
            run.stdout
        );
    }
    let json = repo.run(&["settings", "show", "--json"]).json();
    assert_eq!(json["settings"]["fix-rounds"], "3");
}

#[test]
fn set_changes_a_key_and_show_reads_it_back() {
    let repo = repo();
    for (key, value) in [
        ("model.coder", &["sonnet"][..]),
        ("effort.reviewer", &["high"]),
        ("fix-rounds", &["2"]),
        ("merge-method", &["squash"]),
        ("gating-workflow", &["ci.yml"]),
        ("monthly-budget", &["5000"]),
        ("gate.merge-on-valid-review", &["veto", "2h"]),
        ("gate.triage-ticket", &["auto"]),
    ] {
        let mut args = vec!["settings", "set", key];
        args.extend_from_slice(value);
        step(&repo.path, &args);
    }
    let shown = repo.run(&["settings", "show"]).stdout;
    for line in [
        "model.coder sonnet",
        "effort.reviewer high",
        "fix-rounds 2",
        "merge-method squash",
        "gating-workflow ci.yml",
        "monthly-budget 5000",
        "gate.merge-on-valid-review veto 2h",
        "gate.triage-ticket auto",
    ] {
        assert!(
            shown.lines().any(|found| found == line),
            "{line:?}\n{shown}"
        );
    }
    step(&repo.path, &["settings", "set", "gating-workflow", "none"]);
    assert!(
        repo.run(&["settings", "show"])
            .stdout
            .lines()
            .any(|found| found == "gating-workflow none")
    );
}

#[test]
fn a_bad_key_or_value_is_refused_on_one_line_with_the_key_the_value_and_the_form() {
    let repo = repo();
    for (args, parts) in [
        (
            &["settings", "set", "colour", "red"][..],
            &["colour", "model.<role>"][..],
        ),
        (
            &["settings", "set", "model.cook", "opus"],
            &["model.cook", "author"],
        ),
        (
            &["settings", "set", "effort.coder", "extreme"],
            &["effort.coder", "extreme", "low"],
        ),
        (
            &["settings", "set", "fix-rounds", "many"],
            &["fix-rounds", "many", "number"],
        ),
        (
            &["settings", "set", "fix-rounds", "9"],
            &["fix-rounds", "9"],
        ),
        (
            &["settings", "set", "budget-warning", "0"],
            &["budget-warning", "0", "1 to 100"],
        ),
        (
            &["settings", "set", "sessions-at-once", "0"],
            &["sessions-at-once", "0"],
        ),
        (
            &["settings", "set", "merge-method", "fast"],
            &["merge-method", "fast", "squash"],
        ),
        (
            &["settings", "set", "gate.nowhere", "auto"],
            &["gate.nowhere", "start-delivery"],
        ),
        (
            &["settings", "set", "gate.triage-ticket", "sometimes"],
            &["gate.triage-ticket", "sometimes", "veto"],
        ),
    ] {
        let run = repo.run(args);
        // The form is checked by the CLI (usage, 2); the range by the server (1).
        let code = if args[2] == "fix-rounds" && args[3] == "9"
            || args[2] == "budget-warning"
            || args[2] == "sessions-at-once"
        {
            1
        } else {
            2
        };
        let line = run.assert_one_line_with_code(code);
        for part in parts {
            assert!(line.contains(part), "{args:?} {part:?}: {line}");
        }
    }
}

#[test]
fn a_fixed_gate_set_to_anything_but_human_is_refused_naming_the_gate() {
    let repo = repo();
    for args in [
        &["settings", "set", "gate.accept-decision", "auto"][..],
        &["settings", "set", "gate.cut-release", "auto"],
        &["settings", "set", "gate.accept-risk", "veto", "1d"],
    ] {
        let run = repo.run(args);
        let line = run.assert_one_line_error();
        assert!(line.contains("fixed"), "{args:?}: {line}");
        assert!(line.contains(&args[2]["gate.".len()..]), "{args:?}: {line}");
    }
    step(
        &repo.path,
        &["settings", "set", "gate.cut-release", "human"],
    );
    let shown = repo.run(&["settings", "show"]).stdout;
    assert!(
        shown
            .lines()
            .any(|line| line == "gate.accept-risk human (fixed)"),
        "{shown}"
    );
}

#[test]
fn an_agent_role_is_refused_and_nothing_is_written() {
    let repo = repo();
    for role in ["author", "coder", "reviewer", "fixer", "steward"] {
        let run = run_as(&repo.path, role, &["settings", "set", "fix-rounds", "1"]);
        let line = run.assert_one_line_refusal();
        assert!(line.contains("minifactory settings set"), "{role}: {line}");
        assert!(line.contains(&format!("agent:{role}")), "{role}: {line}");
    }
    let shown = repo.run(&["settings", "show"]).stdout;
    assert!(shown.lines().any(|line| line == "fix-rounds 3"), "{shown}");
}

#[test]
fn a_runner_token_is_refused_by_the_server_and_a_human_token_succeeds() {
    let repo = repo();
    let refused = minifactory(&repo.path)
        .env("MINIFACTORY_TOKEN", repo.runner_token())
        .args(["settings", "set", "fix-rounds", "1"])
        .output()
        .unwrap();
    assert_ne!(refused.status.code(), Some(0));
    let shown = repo.run(&["settings", "show"]).stdout;
    assert!(shown.lines().any(|line| line == "fix-rounds 3"), "{shown}");
    step(&repo.path, &["settings", "set", "fix-rounds", "1"]);
    let shown = repo.run(&["settings", "show"]).stdout;
    assert!(shown.lines().any(|line| line == "fix-rounds 1"), "{shown}");
}
