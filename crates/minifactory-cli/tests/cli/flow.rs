//! MIS-0007 milestone 5: whole missions through the compiled binary only, on clones of
//! a bare authority, each command run as the role that owns it.

use serde_json::json;

use crate::common::*;

fn as_role(dir: &std::path::Path, role: &str, args: &[&str]) -> serde_json::Value {
    let mut args = args.to_vec();
    args.push("--json");
    step_as(dir, role, &args).json()
}

fn human(dir: &std::path::Path, args: &[&str]) -> serde_json::Value {
    let mut args = args.to_vec();
    args.push("--json");
    step(dir, &args).json()
}

/// A decision and a mission with two milestones, created, accepted and validated by
/// the human in `dir`.
fn planned(pair: &Pair) {
    let dir = &pair.a;
    human(dir, &["init"]);
    let decision = human(
        dir,
        &["decision", "propose", "--title", "One flow", "--body", BODY],
    );
    assert_eq!(decision["id"], "DEC-0001");
    let outside = pair.authority.parent().unwrap();
    let plan = plan_file(outside, "flow", &plan_text("Whole flow", &["DEC-0001"]));
    let mission = human(dir, &["mission", "new", "--from", &plan]);
    assert_eq!(mission["milestones"], json!(["MIL-0001", "MIL-0002"]));
    human(dir, &["decision", "accept", "DEC-0001"]);
    let ready = human(dir, &["mission", "ready", "MIS-0001"]);
    assert_eq!(ready["state"], "ready");
}

/// The coder runs a milestone, writing `tests` into its test file first.
fn coded(dir: &std::path::Path, milestone: &str, tests: &str) -> String {
    write_file(dir, "tests/flow.rs", tests);
    write_file(dir, "src/flow.rs", &format!("// {milestone}\n"));
    as_role(dir, "coder", &["milestone", "start", milestone]);
    commit_tests(dir);
    let written = as_role(
        dir,
        "coder",
        &["milestone", "tests-written", milestone, "--files", "tests"],
    );
    as_role(
        dir,
        "coder",
        &[
            "milestone",
            "implementation-done",
            milestone,
            "--files",
            "src",
            "tests",
        ],
    );
    as_role(dir, "coder", &["milestone", "done", milestone]);
    written["hash"].as_str().unwrap().to_owned()
}

/// Every board, list and log the binary prints in `dir`, as text and as JSON.
fn views(dir: &std::path::Path) -> Vec<String> {
    let mut views = Vec::new();
    for args in [
        vec!["show", "MIS-0001"],
        vec!["list", "missions"],
        vec!["list", "milestones"],
        vec!["list", "fixes"],
        vec!["list", "decisions"],
        vec!["log"],
        vec!["status"],
    ] {
        let text = run(dir, &args);
        assert_eq!(text.code, 0, "{args:?}: {}", text.stderr);
        views.push(text.stdout);
        let mut json = args.clone();
        json.push("--json");
        views.push(run(dir, &json).stdout);
    }
    views
}

#[test]
fn a_whole_mission_reaches_done_through_the_binary() {
    let pair = Pair::new();
    planned(&pair);
    let dir = &pair.a;

    // The same test file, changed between the two milestones: the hash is read from it.
    let first = coded(dir, "MIL-0001", "#[test] fn first() {}\n");
    let second = coded(
        dir,
        "MIL-0002",
        "#[test] fn first() {}\n#[test] fn second() {}\n",
    );
    assert_ne!(first, second);
    assert_eq!(
        run(dir, &["show", "MIS-0001", "--json"]).json()["state"],
        "review"
    );

    let refused = as_role(
        dir,
        "reviewer",
        &[
            "review",
            "not-valid",
            "MIS-0001",
            "--finding",
            "First finding",
            "--finding",
            "Second finding",
        ],
    );
    assert_eq!(refused["fixes"], json!(["FIX-0001", "FIX-0002"]));
    for item in ["FIX-0001", "FIX-0002"] {
        as_role(dir, "fixer", &["fix", "start", item]);
        as_role(dir, "fixer", &["fix", "done", item]);
    }
    let valid = as_role(dir, "reviewer", &["review", "valid", "MIS-0001"]);
    assert_eq!(valid["mission_state"], "done");

    let board = run(dir, &["show", "MIS-0001", "--json"]).json();
    assert_eq!(board["mission"]["state"], "done");
    assert_eq!(board["mission"]["round"], 1);
    for milestone in board["milestones"].as_array().unwrap() {
        assert_eq!(milestone["state"], "done");
    }
    assert_eq!(
        run(dir, &["show", "MIL-0001", "--json"]).json()["snapshot"]["tests"],
        first.as_str()
    );
    assert_eq!(
        run(dir, &["show", "MIL-0002", "--json"]).json()["snapshot"]["tests"],
        second.as_str()
    );
    assert_eq!(run(dir, &["status", "--json"]).json()["items"], json!([]));
}

#[test]
fn three_refusals_end_in_problem_through_the_binary() {
    let pair = Pair::new();
    planned(&pair);
    let dir = &pair.a;
    coded(dir, "MIL-0001", "// one\n");
    coded(dir, "MIL-0002", "// two\n");
    for round in 1..=3_u8 {
        let finding = format!("Still wrong in round {round}");
        let refused = as_role(
            dir,
            "reviewer",
            &["review", "not-valid", "MIS-0001", "--finding", &finding],
        );
        assert_eq!(refused["round"], round);
        let item = refused["fixes"][0].as_str().unwrap().to_owned();
        as_role(dir, "fixer", &["fix", "start", &item]);
        as_role(dir, "fixer", &["fix", "done", &item]);
    }
    let last = as_role(
        dir,
        "reviewer",
        &[
            "review",
            "not-valid",
            "MIS-0001",
            "--finding",
            "Still wrong",
        ],
    );
    assert_eq!(last["mission_state"], "problem");
    assert_eq!(last["fixes"], json!([]));
    let inbox = run(dir, &["status", "--json"]).json();
    assert_eq!(inbox["items"][0]["id"], "MIS-0001");
    assert_eq!(inbox["items"][0]["waits_for"], "a decision on what to do");
}

#[test]
fn every_gate_is_refused_to_every_role_and_sync_carries_the_whole_history() {
    let pair = Pair::new();
    planned(&pair);
    let dir = &pair.a;
    human(
        dir,
        &["decision", "propose", "--title", "Open", "--body", BODY],
    );
    let before = refs(dir);
    let gates: [&[&str]; 5] = [
        &["decision", "accept", "DEC-0002"],
        &["decision", "reject", "DEC-0002"],
        &["decision", "supersede", "DEC-0001", "--by", "DEC-0002"],
        &["mission", "ready", "MIS-0001"],
        &["mission", "resolve", "MIS-0001", "done"],
    ];
    for role in ["author", "coder", "reviewer", "fixer"] {
        for args in gates {
            let run = run_as(dir, role, args);
            let line = run.assert_one_line_refusal();
            assert!(line.contains(&format!("agent:{role}")), "{line}");
            assert!(line.contains("human gate"), "{line}");
        }
    }
    assert_eq!(refs(dir), before);

    coded(dir, "MIL-0001", "// one\n");
    coded(dir, "MIL-0002", "// two\n");
    as_role(
        dir,
        "reviewer",
        &["review", "not-valid", "MIS-0001", "--finding", "Fix it"],
    );
    as_role(dir, "fixer", &["fix", "start", "FIX-0001"]);
    as_role(dir, "fixer", &["fix", "done", "FIX-0001"]);
    as_role(dir, "reviewer", &["review", "valid", "MIS-0001"]);

    human(dir, &["sync"]);
    assert_eq!(refs(&pair.authority), refs(dir));
    human(&pair.b, &["init"]);
    let synced = run(&pair.b, &["sync", "--json"]).json();
    assert_eq!(synced["diverged"], json!([]));
    assert_eq!(synced["tampered"], json!([]));
    assert_eq!(synced["boards"], json!([]));
    assert_eq!(
        refs(&pair.b),
        refs(dir),
        "every ref, with its whole history"
    );
    assert_eq!(views(&pair.b), views(dir));
    let log = run(&pair.b, &["log", "MIS-0001", "--json"]).json();
    let events: Vec<&str> = log
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["event"].as_str().unwrap())
        .collect();
    assert_eq!(
        events,
        [
            "created",
            "validated",
            "started",
            "review_requested",
            "verdict",
            "review_requested",
            "verdict"
        ]
    );
}
