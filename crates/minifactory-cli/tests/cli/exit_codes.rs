//! MIS-0062 milestone 2: the exit codes of DEC-0041, one case for each. The 124 of a
//! session that timed out is `run.rs`'s `a_session_that_times_out_exits_124`-style cases
//! (the asserts on `run.code, 124`), not repeated here.

use crate::common::*;

#[test]
fn done_exits_0() {
    let repo = Repo::new();
    assert_eq!(repo.run(&["list", "decisions"]).code, 0);
}

#[test]
fn a_failure_exits_1() {
    let repo = Repo::new();
    let run = repo.run(&["show", "DEC-0099"]);
    assert_eq!(run.code, 1, "{}", run.stderr);
}

#[test]
fn wrong_usage_exits_2() {
    let repo = Repo::new();
    assert_eq!(repo.run(&["--no-such-option"]).code, 2);
    assert_eq!(repo.run(&["no-such-command"]).code, 2);
}

#[test]
fn a_human_gate_run_by_an_agent_is_refused_with_3() {
    let repo = Repo::new();
    step(
        &repo.path,
        &["decision", "propose", "--title", "T", "--body", BODY],
    );
    for role in ["author", "coder", "reviewer", "fixer"] {
        let run = run_as(&repo.path, role, &["decision", "accept", "DEC-0001"]);
        assert_eq!(run.code, 3, "{role}: {}", run.stderr);
    }
}

#[test]
fn a_step_of_another_role_is_refused_with_3() {
    let repo = Repo::new();
    let run = run_as(&repo.path, "reviewer", &["milestone", "start", "MIL-0001"]);
    assert_eq!(run.code, 3, "{}", run.stderr);
    let run = run_as(&repo.path, "coder", &["review", "valid", "MIS-0001"]);
    assert_eq!(run.code, 3, "{}", run.stderr);
    let run = run_as(&repo.path, "coder", &["fix", "start", "FIX-0001"]);
    assert_eq!(run.code, 3, "{}", run.stderr);
}

#[test]
fn a_malformed_role_marker_is_refused_with_3() {
    let repo = Repo::new();
    let run = run_as(
        &repo.path,
        "orchestrator",
        &["decision", "propose", "--title", "T", "--body", BODY],
    );
    assert_eq!(run.code, 3, "{}", run.stderr);
}

#[test]
fn a_role_whose_turn_it_is_not_is_refused_with_3() {
    let repo = Repo::new();
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Draft", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    // A draft is the author's turn, then the human's `ready`: the reviewer has none.
    let run = repo.run(&["run", "MIS-0001", "--launch", "reviewer"]);
    assert_eq!(run.code, 3, "{}", run.stderr);
}

#[test]
fn launching_a_session_for_none_or_several_missions_is_a_usage_error_exit_2() {
    let repo = Repo::new();
    for args in [
        &["run", "MIS-0001", "MIS-0002", "--launch", "coder"][..],
        &["run", "--launch", "coder"],
    ] {
        let before = refs(&repo.path);
        let run = repo.run(args);
        run.assert_one_line_with_code(2);
        assert_eq!(run.stdout, "", "{args:?}");
        assert_eq!(refs(&repo.path), before, "{args:?} wrote something");
    }
    let run = repo.run(&["run", "MIS-0001", "MIS-0002", "--launch", "coder"]);
    assert!(run.stderr.contains("exactly one mission"), "{}", run.stderr);
    // The same in the human form.
    let human = run_form(&repo.path, "human", &["run", "A", "B", "--launch", "coder"]);
    assert_eq!(human.code, 2, "{}", human.stderr);
}

/// DEC-0053 (NB-0199): a malformed identifier is a usage error, a missing one a failure.
#[test]
fn a_malformed_identifier_exits_2_and_a_missing_one_exits_1() {
    let repo = Repo::new();
    let before = state_of(&repo.path);
    for args in [
        &["show", "nonsense"][..],
        &["show", "MIS-9"],
        &["log", "nonsense"],
        &["logs", "nonsense"],
        &["diff", "nonsense"],
        &["worktree", "nonsense"],
        &["run", "nonsense"],
        &["run", "MIS-9"],
        &["list", "sessions", "--mission", "nonsense"],
    ] {
        let run = repo.run(args);
        let line = run.assert_usage_error();
        assert!(line.contains("fix:"), "{args:?}: {line}");
        assert_eq!(run.stdout, "", "{args:?}");
    }
    let run = repo.run(&["show", "MIS-0042"]);
    run.assert_one_line_error();
    let run = repo.run(&["list", "sessions", "--mission", "MIS-0042"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0042"), "{line}");
    assert_eq!(run.stdout, "", "no `none sessions` for a missing mission");
    assert_eq!(state_of(&repo.path), before);
}

#[test]
fn a_missing_argument_names_itself() {
    let repo = Repo::new();
    let run = repo.run(&["run"]);
    let line = run.assert_usage_error();
    assert!(line.contains("<MIS-ID>"), "{line}");
    let run = repo.run(&["show"]);
    let line = run.assert_usage_error();
    assert!(line.contains('<'), "{line}");
}
