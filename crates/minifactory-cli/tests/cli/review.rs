//! MIS-0007 milestone 3: the reviewer's verdicts and the fixer's rounds through the
//! compiled binary, and the human's decision on a mission in problem.

use serde_json::json;

use crate::common::*;

fn reviewer(repo: &Repo, args: &[&str]) -> Run {
    step_as(&repo.path, "reviewer", args)
}

fn fixer(repo: &Repo, args: &[&str]) -> Run {
    step_as(&repo.path, "fixer", args)
}

fn ids(value: &serde_json::Value) -> Vec<String> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_reviewer_refuses_with_findings_and_the_fixer_handles_them() {
    let repo = Repo::new();
    in_review(&repo.path);
    let value = reviewer(
        &repo,
        &[
            "review",
            "not-valid",
            "MIS-0001",
            "--finding",
            "The parser panics\n\nOn an empty input.",
            "--finding",
            "A test is missing",
            "--json",
        ],
    )
    .json();
    assert_eq!(value["mission"], "MIS-0001");
    assert_eq!(value["mission_state"], "running");
    assert_eq!(value["round"], 1);
    assert_eq!(ids(&value["fixes"]), ["FIX-0001", "FIX-0002"]);
    assert_eq!(
        value["changed"],
        json!(["MIS-0001", "FIX-0001", "FIX-0002"])
    );
    let shown = repo.run(&["show", "FIX-0001", "--json"]).json();
    assert_eq!(shown["title"], "The parser panics");
    assert_eq!(shown["body"], "The parser panics\n\nOn an empty input.");
    assert_eq!(shown["state"], "pending");
    assert_eq!(shown["snapshot"]["item"]["round"], 1);

    let value = fixer(&repo, &["fix", "start", "FIX-0001", "--json"]).json();
    assert_eq!(value["id"], "FIX-0001");
    assert_eq!(value["state"], "started");
    fixer(&repo, &["fix", "done", "FIX-0001"]);
    fixer(&repo, &["fix", "start", "FIX-0002"]);
    let value = fixer(&repo, &["fix", "done", "FIX-0002", "--json"]).json();
    assert_eq!(value["state"], "done");
    assert_eq!(
        value["mission_state"], "review",
        "the last item requests the review"
    );
    assert_eq!(value["changed"], json!(["FIX-0002", "MIS-0001"]));

    let value = reviewer(&repo, &["review", "valid", "MIS-0001", "--json"]).json();
    assert_eq!(value["mission_state"], "done");
    let board = repo.run(&["show", "MIS-0001", "--json"]).json();
    assert_eq!(board["mission"]["state"], "done");
    assert_eq!(board["rounds"][0]["fixes"].as_array().unwrap().len(), 2);
}

#[test]
fn a_refusal_after_the_third_round_leaves_the_mission_in_problem() {
    let repo = Repo::new();
    in_review(&repo.path);
    for round in 1..=3 {
        let finding = format!("finding of round {round}");
        let value = reviewer(
            &repo,
            &[
                "review",
                "not-valid",
                "MIS-0001",
                "--finding",
                &finding,
                "--json",
            ],
        )
        .json();
        assert_eq!(value["round"], round);
        let fixes = ids(&value["fixes"]);
        let items: Vec<&str> = fixes.iter().map(String::as_str).collect();
        fix_all(&repo.path, &items);
    }
    let counters = refs(&repo.path)
        .into_iter()
        .filter(|line| line.contains("counters/fixes"))
        .collect::<Vec<_>>();
    let run = reviewer(
        &repo,
        &[
            "review",
            "not-valid",
            "MIS-0001",
            "--finding",
            "still wrong",
        ],
    );
    assert!(run.stdout.contains("problem"), "{}", run.stdout);
    assert_eq!(
        repo.run(&["show", "MIS-0001", "--json"]).json()["state"],
        "problem"
    );
    assert_eq!(
        refs(&repo.path)
            .into_iter()
            .filter(|line| line.contains("counters/fixes"))
            .collect::<Vec<_>>(),
        counters,
        "no fix item is allocated once no round opens"
    );
    let inbox = repo.run(&["status", "--json"]).json();
    assert_eq!(inbox["items"][0]["id"], "MIS-0001", "{inbox}");
    assert_eq!(inbox["items"][0]["state"], "problem");

    let value = step(
        &repo.path,
        &["mission", "resolve", "MIS-0001", "abandoned", "--json"],
    )
    .json();
    assert_eq!(value["mission_state"], "abandoned");
    assert_eq!(
        repo.run(&["show", "MIS-0001", "--json"]).json()["state"],
        "abandoned"
    );
    assert_eq!(repo.run(&["status", "--json"]).json()["items"], json!([]));
    let log = repo.run(&["log", "MIS-0001", "--json"]).json();
    assert_eq!(log.as_array().unwrap().last().unwrap()["event"], "resolved");
}

#[test]
fn a_mission_in_problem_can_also_be_resolved_as_done_and_only_one_in_problem() {
    let repo = Repo::new();
    in_review(&repo.path);
    let before = refs(&repo.path);
    for resolution in ["done", "abandoned"] {
        let line = repo
            .run(&["mission", "resolve", "MIS-0001", resolution])
            .assert_one_line_error()
            .to_owned();
        assert!(line.contains("review"), "{line}");
        assert_eq!(refs(&repo.path), before);
    }
    repo.run(&["mission", "resolve", "MIS-0001", "maybe"])
        .assert_usage_error();
    for round in 1..=3 {
        let finding = format!("round {round}");
        let value = reviewer(
            &repo,
            &[
                "review",
                "not-valid",
                "MIS-0001",
                "--finding",
                &finding,
                "--json",
            ],
        )
        .json();
        let fixes = ids(&value["fixes"]);
        fix_all(&repo.path, &[fixes[0].as_str()]);
    }
    reviewer(&repo, &["review", "not-valid", "MIS-0001"]);
    let value = step(
        &repo.path,
        &["mission", "resolve", "MIS-0001", "done", "--json"],
    )
    .json();
    assert_eq!(value["mission_state"], "done");
}

#[test]
fn a_review_or_fix_step_the_model_refuses_names_the_expected_step_and_writes_nothing() {
    let repo = Repo::new();
    ready_mission(&repo.path);
    let refused = |role: &str, args: &[&str], expected: &[&str]| {
        let before = refs(&repo.path);
        let run = run_as(&repo.path, role, args);
        let line = run.assert_one_line_error().to_owned();
        for text in expected {
            assert!(line.contains(text), "{args:?}: {line}");
        }
        assert_eq!(refs(&repo.path), before, "{args:?} wrote something");
    };
    // An identifier of another kind is a usage error, not a refusal of the model.
    let wrong_kind = |role: &str, args: &[&str], expected: &str| {
        let before = refs(&repo.path);
        let run = run_as(&repo.path, role, args);
        assert!(run.assert_usage_error().contains(expected), "{args:?}");
        assert_eq!(refs(&repo.path), before, "{args:?} wrote something");
    };
    // Not in review yet: the verdict waits for the review request.
    refused(
        "reviewer",
        &["review", "valid", "MIS-0001"],
        &["MIS-0001", "ready"],
    );
    refused(
        "reviewer",
        &["review", "not-valid", "MIS-0001", "--finding", "early"],
        &["MIS-0001", "ready"],
    );
    write_file(&repo.path, "tests/a.rs", "");
    run_milestone(&repo.path, "MIL-0001", "tests");
    run_milestone(&repo.path, "MIL-0002", "tests");
    // A refusal that opens a round needs a finding; no identifier is allocated for it.
    refused(
        "reviewer",
        &["review", "not-valid", "MIS-0001"],
        &["at least one"],
    );
    wrong_kind("reviewer", &["review", "valid", "MIL-0001"], "MIL-0001");
    refused("reviewer", &["review", "valid", "MIS-0009"], &["MIS-0009"]);
    reviewer(
        &repo,
        &[
            "review",
            "not-valid",
            "MIS-0001",
            "--finding",
            "one",
            "--finding",
            "two",
        ],
    );
    refused(
        "fixer",
        &["fix", "done", "FIX-0001"],
        &["FIX-0001", "review item started"],
    );
    fixer(&repo, &["fix", "start", "FIX-0001"]);
    refused(
        "fixer",
        &["fix", "start", "FIX-0002"],
        &["FIX-0001", "review item done"],
    );
    refused("fixer", &["fix", "start", "FIX-0001"], &["FIX-0001"]);
    refused("fixer", &["fix", "start", "FIX-0009"], &["FIX-0009"]);
    wrong_kind("fixer", &["fix", "start", "MIL-0001"], "MIL-0001");
    refused("reviewer", &["review", "valid", "MIS-0001"], &["running"]);
}

/// Puts a commit that holds no snapshot on top of a fix item's ref, with git alone.
fn break_latest(dir: &std::path::Path, reference: &str) {
    let head = git(dir, &["rev-parse", reference]);
    let blob = git(dir, &["hash-object", "-w", "--", "tests/a.rs"]);
    let tree = {
        let listing = format!("100644 blob {blob}\tstate.json\n");
        let mut child = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .arg("mktree")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), listing.as_bytes()).unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout)
            .unwrap()
            .trim()
            .to_owned()
    };
    let commit = git(dir, &["commit-tree", &tree, "-p", &head, "-m", "broken"]);
    git(dir, &["update-ref", reference, &commit]);
}

#[test]
fn nothing_advances_a_mission_while_one_of_its_fix_items_cannot_be_read() {
    let repo = Repo::new();
    in_review(&repo.path);
    reviewer(
        &repo,
        &[
            "review",
            "not-valid",
            "MIS-0001",
            "--finding",
            "one",
            "--finding",
            "two",
        ],
    );
    break_latest(&repo.path, "refs/minifactory/fixes/FIX-0002");
    fixer(&repo, &["fix", "start", "FIX-0001"]);
    // FIX-0001 looks like the round's last item: its done would request the review.
    let before = refs(&repo.path);
    let refused = run_as(&repo.path, "fixer", &["fix", "done", "FIX-0001"]);
    let line = refused.assert_one_line_error();
    assert!(line.contains("FIX-0002"), "{line}");
    assert_eq!(refs(&repo.path), before);
    assert_eq!(
        repo.run(&["show", "MIS-0001", "--json"]).json()["state"],
        "running"
    );
}

#[test]
fn a_valid_verdict_is_refused_while_a_fix_item_cannot_be_read() {
    let repo = Repo::new();
    in_review(&repo.path);
    reviewer(
        &repo,
        &[
            "review",
            "not-valid",
            "MIS-0001",
            "--finding",
            "one",
            "--finding",
            "two",
        ],
    );
    fix_all(&repo.path, &["FIX-0001", "FIX-0002"]);
    break_latest(&repo.path, "refs/minifactory/fixes/FIX-0002");
    let before = refs(&repo.path);
    let refused = run_as(&repo.path, "reviewer", &["review", "valid", "MIS-0001"]);
    let line = refused.assert_one_line_error();
    assert!(line.contains("FIX-0002"), "{line}");
    assert_eq!(refs(&repo.path), before);
}

/// DEC-0031: a round of two items, opened through the binary.
fn round_of_two(repo: &Repo) {
    in_review(&repo.path);
    reviewer(
        repo,
        &[
            "review",
            "not-valid",
            "MIS-0001",
            "--finding",
            "The parser panics\n\nOn an empty input.",
            "--finding",
            "A test is missing",
        ],
    );
}

#[test]
fn a_round_records_its_fix_items_in_the_verdict_and_the_snapshot() {
    let repo = Repo::new();
    round_of_two(&repo);
    let shown = repo.run(&["show", "MIS-0001", "--json"]).json();
    assert_eq!(
        shown["snapshot"]["round_fixes"],
        json!(["FIX-0001", "FIX-0002"])
    );
    let log = repo.run(&["log", "MIS-0001", "--json"]).json();
    let verdict = log
        .as_array()
        .unwrap()
        .iter()
        .find(|event| event["event"] == "verdict")
        .unwrap();
    let event = &verdict["record"]["event"]["verdict"];
    assert_eq!(event["fixes"], json!(["FIX-0001", "FIX-0002"]));
    assert!(event.get("findings").is_none(), "{event}");
}

#[test]
fn a_deleted_fix_item_stops_the_fixer_and_the_board_naming_it() {
    let repo = Repo::new();
    round_of_two(&repo);
    repo.git(&["update-ref", "-d", "refs/minifactory/fixes/FIX-0002"]);
    let before = refs(&repo.path);
    let args: [(&str, &[&str]); 2] = [
        ("fixer", &["fix", "start", "FIX-0001"]),
        ("fixer", &["show", "MIS-0001"]),
    ];
    for (role, args) in args {
        let run = run_as(&repo.path, role, args);
        let line = run.assert_one_line_error();
        assert!(line.contains("FIX-0002"), "{line}");
        assert_eq!(refs(&repo.path), before);
    }
}

#[test]
fn a_fix_item_deleted_after_the_review_was_requested_stops_the_verdict() {
    let repo = Repo::new();
    round_of_two(&repo);
    fix_all(&repo.path, &["FIX-0001", "FIX-0002"]);
    repo.git(&["update-ref", "-d", "refs/minifactory/fixes/FIX-0002"]);
    let before = refs(&repo.path);
    let run = run_as(&repo.path, "reviewer", &["review", "valid", "MIS-0001"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("FIX-0002"), "{line}");
    assert_eq!(refs(&repo.path), before);
}

#[test]
fn the_verdict_after_the_last_round_keeps_the_findings_for_log() {
    let repo = Repo::new();
    in_review(&repo.path);
    for round in 1..=3 {
        let finding = format!("finding of round {round}");
        let value = reviewer(
            &repo,
            &[
                "review",
                "not-valid",
                "MIS-0001",
                "--finding",
                &finding,
                "--json",
            ],
        )
        .json();
        let fixes = ids(&value["fixes"]);
        let items: Vec<&str> = fixes.iter().map(String::as_str).collect();
        fix_all(&repo.path, &items);
    }
    let counters = refs(&repo.path)
        .into_iter()
        .filter(|line| line.contains("counters/fixes"))
        .collect::<Vec<_>>();
    reviewer(
        &repo,
        &[
            "review",
            "not-valid",
            "MIS-0001",
            "--finding",
            "The parser panics\n\nOn an empty input.",
            "--finding",
            "A test is missing",
        ],
    );
    assert_eq!(
        repo.run(&["show", "MIS-0001", "--json"]).json()["state"],
        "problem"
    );
    assert_eq!(
        refs(&repo.path)
            .into_iter()
            .filter(|line| line.contains("counters/fixes"))
            .collect::<Vec<_>>(),
        counters
    );
    let text = repo.run(&["log", "MIS-0001"]).stdout;
    let lines: Vec<&str> = text.lines().collect();
    let first = lines
        .iter()
        .position(|line| *line == "finding 1 The parser panics")
        .unwrap_or_else(|| panic!("{text}"));
    assert_eq!(
        lines[first..],
        [
            "finding 1 The parser panics",
            "finding-body 1 The parser panics",
            "finding-body 1",
            "finding-body 1 On an empty input.",
            "finding 2 A test is missing",
            "finding-body 2 A test is missing",
        ]
    );
    let log = repo.run(&["log", "MIS-0001", "--json"]).json();
    let last = log.as_array().unwrap().last().unwrap();
    let verdict = &last["record"]["event"]["verdict"];
    assert_eq!(
        verdict["findings"],
        json!([
            {"title": "The parser panics", "body": "The parser panics\n\nOn an empty input."},
            {"title": "A test is missing", "body": "A test is missing"}
        ])
    );
    assert!(verdict.get("fixes").is_none(), "{verdict}");
    // Rounds 1 to 3 carry fixes and no findings.
    let verdicts: Vec<&serde_json::Value> = log
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event"] == "verdict")
        .map(|event| &event["record"]["event"]["verdict"])
        .collect();
    assert_eq!(verdicts.len(), 4);
    for round in &verdicts[..3] {
        assert!(round.get("fixes").is_some() && round.get("findings").is_none());
    }
}
