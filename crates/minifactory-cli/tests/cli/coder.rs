//! MIS-0007 milestone 2: the coder declares each step of a milestone from the command
//! line, and the CLI records the hashes from the files.

use serde_json::json;

use crate::common::*;

fn coder(repo: &Repo, args: &[&str]) -> Run {
    step_as(&repo.path, "coder", args)
}

#[test]
fn the_coder_runs_a_milestone_through_its_four_steps() {
    let repo = Repo::new();
    ready_mission(&repo.path);
    write_file(&repo.path, "tests/first.rs", "#[test] fn first() {}\n");
    write_file(&repo.path, "src/first.rs", "pub fn first() {}\n");

    let run = coder(&repo, &["milestone", "start", "MIL-0001"]);
    assert!(run.stdout.contains("MIL-0001"), "{}", run.stdout);
    let shown = repo.run(&["show", "MIL-0001", "--json"]).json();
    assert_eq!(shown["state"], "started");
    assert_eq!(
        repo.run(&["show", "MIS-0001", "--json"]).json()["state"],
        "running"
    );

    let value = coder(
        &repo,
        &[
            "milestone",
            "tests-written",
            "MIL-0001",
            "--files",
            "tests",
            "--json",
        ],
    )
    .json();
    assert_eq!(value["id"], "MIL-0001");
    assert_eq!(value["state"], "tests_written");
    assert_eq!(value["mission"], "MIS-0001");
    assert_eq!(value["mission_state"], "running");
    assert_eq!(value["changed"], json!(["MIL-0001"]));
    let tests = value["hash"].as_str().unwrap().to_owned();
    assert_eq!(tests, expected_hash(&repo.path, &["tests/first.rs"]));

    let value = coder(
        &repo,
        &[
            "milestone",
            "implementation-done",
            "MIL-0001",
            "--files",
            "src",
            "tests",
            "--json",
        ],
    )
    .json();
    assert_eq!(value["state"], "implementation_done");
    let tree = value["hash"].as_str().unwrap().to_owned();
    assert_eq!(
        tree,
        expected_hash(&repo.path, &["src/first.rs", "tests/first.rs"])
    );

    let value = coder(&repo, &["milestone", "done", "MIL-0001", "--json"]).json();
    assert_eq!(value["state"], "done");
    assert_eq!(value["mission_state"], "running", "one milestone is left");
    let shown = repo.run(&["show", "MIL-0001", "--json"]).json();
    assert_eq!(shown["snapshot"]["tests"], tests);
    assert_eq!(shown["snapshot"]["tree"], tree);
}

#[test]
fn the_first_start_starts_the_mission_in_the_same_group() {
    let repo = Repo::new();
    ready_mission(&repo.path);
    let value = coder(&repo, &["milestone", "start", "MIL-0001", "--json"]).json();
    assert_eq!(value["mission_state"], "running");
    assert_eq!(value["changed"], json!(["MIS-0001", "MIL-0001"]));
}

#[test]
fn the_recorded_test_hash_is_read_from_the_files_and_changes_with_them() {
    let repo = Repo::new();
    ready_mission(&repo.path);
    write_file(&repo.path, "tests/shared.rs", "assert_eq!(1, 1);\n");
    run_milestone(&repo.path, "MIL-0001", "tests/shared.rs");
    let first = repo.run(&["show", "MIL-0001", "--json"]).json()["snapshot"]["tests"].clone();
    assert_eq!(first, expected_hash(&repo.path, &["tests/shared.rs"]));

    // The same path, changed between two runs, records another hash.
    write_file(&repo.path, "tests/shared.rs", "assert_eq!(1, 2);\n");
    run_milestone(&repo.path, "MIL-0002", "tests/shared.rs");
    let second = repo.run(&["show", "MIL-0002", "--json"]).json()["snapshot"]["tests"].clone();
    assert_eq!(second, expected_hash(&repo.path, &["tests/shared.rs"]));
    assert_ne!(first, second);
    // The first milestone keeps the hash it recorded.
    assert_eq!(
        repo.run(&["show", "MIL-0001", "--json"]).json()["snapshot"]["tests"],
        first
    );
}

#[test]
fn the_last_done_requests_the_review_in_the_same_group() {
    let repo = Repo::new();
    ready_mission(&repo.path);
    write_file(&repo.path, "tests/a.rs", "");
    run_milestone(&repo.path, "MIL-0001", "tests");
    coder(&repo, &["milestone", "start", "MIL-0002"]);
    coder(
        &repo,
        &["milestone", "tests-written", "MIL-0002", "--files", "tests"],
    );
    coder(
        &repo,
        &[
            "milestone",
            "implementation-done",
            "MIL-0002",
            "--files",
            ".",
        ],
    );
    let value = coder(&repo, &["milestone", "done", "MIL-0002", "--json"]).json();
    assert_eq!(value["state"], "done");
    assert_eq!(value["mission_state"], "review");
    assert_eq!(value["changed"], json!(["MIL-0002", "MIS-0001"]));
    let log = repo.run(&["log", "MIS-0001", "--json"]).json();
    assert_eq!(
        log.as_array().unwrap().last().unwrap()["event"],
        "review_requested"
    );
    let board = repo.run(&["board", "MIS-0001", "--json"]).json();
    assert_eq!(board["mission"]["state"], "review");
    for milestone in board["milestones"].as_array().unwrap() {
        assert_eq!(milestone["state"], "done");
    }
}

#[test]
fn the_last_done_and_the_review_request_move_together_or_not_at_all() {
    let repo = Repo::new();
    ready_mission(&repo.path);
    write_file(&repo.path, "tests/a.rs", "");
    run_milestone(&repo.path, "MIL-0001", "tests");
    coder(&repo, &["milestone", "start", "MIL-0002"]);
    coder(
        &repo,
        &["milestone", "tests-written", "MIL-0002", "--files", "tests"],
    );
    coder(
        &repo,
        &[
            "milestone",
            "implementation-done",
            "MIL-0002",
            "--files",
            ".",
        ],
    );
    // A lock left on the mission's ref: the transaction cannot move it, so it must not
    // move the milestone either.
    let lock = repo
        .path
        .join(".git/refs/minifactory/missions/MIS-0001.lock");
    std::fs::write(&lock, b"").unwrap();
    let before = refs(&repo.path);
    let refused = run_as(&repo.path, "coder", &["milestone", "done", "MIL-0002"]);
    let line = refused.assert_one_line_error();
    assert!(line.contains("MIS-0001.lock"), "{line}");
    assert_eq!(refs(&repo.path), before, "neither ref moved");
    std::fs::remove_file(&lock).unwrap();
    let value = coder(&repo, &["milestone", "done", "MIL-0002", "--json"]).json();
    assert_eq!(value["mission_state"], "review");
}

#[test]
fn a_step_out_of_order_is_refused_naming_the_expected_step_and_writes_nothing() {
    let repo = Repo::new();
    ready_mission(&repo.path);
    write_file(&repo.path, "tests/a.rs", "");
    let refused = |args: &[&str], expected: &[&str]| {
        let before = refs(&repo.path);
        let run = run_as(&repo.path, "coder", args);
        let line = run.assert_one_line_error().to_owned();
        for text in expected {
            assert!(line.contains(text), "{args:?}: {line}");
        }
        assert_eq!(refs(&repo.path), before, "{args:?} wrote something");
    };
    refused(
        &["milestone", "tests-written", "MIL-0001", "--files", "tests"],
        &["MIL-0001", "milestone started"],
    );
    refused(&["milestone", "done", "MIL-0001"], &["milestone started"]);
    refused(&["milestone", "start", "MIL-0002"], &["MIL-0001"]);
    refused(&["milestone", "start", "MIL-0009"], &["MIL-0009"]);
    refused(&["milestone", "start", "MIS-0001"], &["MIS-0001"]);

    coder(&repo, &["milestone", "start", "MIL-0001"]);
    refused(
        &["milestone", "start", "MIL-0001"],
        &["MIL-0001", "tests written"],
    );
    refused(
        &[
            "milestone",
            "implementation-done",
            "MIL-0001",
            "--files",
            "tests",
        ],
        &["tests written"],
    );
    refused(
        &[
            "milestone",
            "tests-written",
            "MIL-0001",
            "--files",
            "missing.rs",
        ],
        &["missing.rs"],
    );
    refused(
        &["milestone", "tests-written", "MIL-0002", "--files", "tests"],
        &["MIL-0001"],
    );

    // A milestone of a mission that is not ready yet.
    let plan = plan_file(&repo.outside(), "draft", &plan_text("Draft", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    refused(&["milestone", "start", "MIL-0003"], &["MIS-0002", "draft"]);

    // The files are required.
    let run = run_as(
        &repo.path,
        "coder",
        &["milestone", "tests-written", "MIL-0001"],
    );
    run.assert_one_line_error();
}
