//! MIS-0219 milestone 2: `bench new`, `list`, `show`, `drop`, and `agents bench run` with
//! an agent program that answers each stage from a script.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::common::*;

const AGENT: &str = r#"#!/bin/sh
cat > /dev/null
case "$1" in
  frame) echo '{"criteria":[{"name":"throughput","weight":"must"}],"script":"./measure.sh"}' ;;
  research) echo '{"candidates":[{"name":"alpha"}],"findings":[{"title":"About alpha","finding":"A queue.","kind":"survey","sources":[{"source":"web","url":"https://example.org/alpha"}]}]}' ;;
  try) test -f README.md || exit 3; echo '{"measures":[{"name":"jobs per second","value":"2000"}],"summary":"Done."}' ;;
  recommend) echo '{"option":"alpha","confidence":"high","evidence":"Best measure."}' ;;
  *) exit 2 ;;
esac
"#;

fn commit(path: &Path) {
    std::fs::write(path.join("README.md"), "demo\n").unwrap();
    git(path, &["add", "."]);
    git(path, &["commit", "-q", "-m", "first"]);
}

fn agent_file(dir: &Path) -> String {
    let file = dir.join("agent.sh");
    std::fs::write(&file, AGENT).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    file.to_string_lossy().into_owned()
}

fn run_stage(repo: &Repo, agent: &str) -> Run {
    let output = minifactory(&repo.path)
        .env("MINIFACTORY_BENCH_AGENT", agent)
        .args(["agents", "bench", "run", "BEN-0001"])
        .output()
        .unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn new_bench(repo: &Repo) -> Run {
    repo.run(&[
        "bench",
        "new",
        "Pick a queue",
        "--kind",
        "tech",
        "--problem",
        "Which queue carries the jobs?",
    ])
}

#[test]
fn a_bench_is_asked_listed_shown_and_dropped() {
    let repo = Repo::new();
    let asked = new_bench(&repo);
    assert_eq!(asked.code, 0, "{}", asked.stderr);
    assert!(
        asked.stdout.contains("BEN-0001 asked Pick a queue"),
        "{}",
        asked.stdout
    );
    let listed = repo.run(&["bench", "list"]);
    assert_eq!(listed.code, 0, "{}", listed.stderr);
    assert!(listed.stdout.contains("BEN-0001"), "{}", listed.stdout);
    let shown = repo.run(&["bench", "show", "BEN-0001"]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(shown.stdout.contains("kind: tech"), "{}", shown.stdout);
    let dropped = repo.run(&["bench", "drop", "BEN-0001", "--reason", "no longer needed"]);
    assert_eq!(dropped.code, 0, "{}", dropped.stderr);
    let after = repo.run(&["show", "BEN-0001", "--json"]).json();
    assert_eq!(after["state"], "dropped", "{after}");
    let again = repo.run(&["bench", "drop", "BEN-0001", "--reason", "twice"]);
    assert_ne!(again.code, 0);
}

#[test]
fn a_bench_with_a_blank_problem_is_refused_and_burns_no_number() {
    let repo = Repo::new();
    let refused = repo.run(&[
        "bench",
        "new",
        "A title",
        "--kind",
        "tech",
        "--problem",
        " ",
    ]);
    assert_ne!(refused.code, 0);
    assert_eq!(new_bench(&repo).code, 0);
    assert!(repo.run(&["bench", "list"]).stdout.contains("BEN-0001"));
}

#[test]
fn a_stage_run_by_the_agent_program_writes_its_result() {
    let repo = Repo::new();
    commit(&repo.path);
    let agent = agent_file(&repo.outside());
    assert_eq!(new_bench(&repo).code, 0);
    for stage in ["frame", "research", "try"] {
        let run = run_stage(&repo, &agent);
        assert_eq!(run.code, 0, "{stage}: {}", run.stderr);
        assert!(
            run.stdout.contains(&format!("{stage} stage done")),
            "{}",
            run.stdout
        );
    }
    let shown = repo.run(&["show", "BEN-0001", "--json"]).json();
    assert_eq!(shown["state"], "workshop", "{shown}");
    let waiting = run_stage(&repo, &agent);
    assert_eq!(waiting.code, 0, "{}", waiting.stderr);
    assert!(waiting.stdout.contains("is workshop"), "{}", waiting.stdout);
    let research = repo.run(&["show", "RES-0001"]);
    assert_eq!(research.code, 0, "{}", research.stderr);
    let worktrees = git(&repo.path, &["worktree", "list"]);
    assert_eq!(worktrees.lines().count(), 1, "{worktrees}");
}

#[test]
fn the_agent_without_a_program_or_a_bench_says_what_to_give() {
    let repo = Repo::new();
    assert_eq!(new_bench(&repo).code, 0);
    let output = minifactory(&repo.path)
        .env_remove("MINIFACTORY_BENCH_AGENT")
        .args(["agents", "bench", "run", "BEN-0001"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("MINIFACTORY_BENCH_AGENT"));
    let bare = repo.run(&["agents", "bench", "run"]);
    assert_ne!(bare.code, 0);
    assert!(bare.stderr.contains("<BEN-ID>"), "{}", bare.stderr);
}

// MIS-0220 milestone 1: the workshop and the decision.

/// A bench walked to the workshop by the agent program: framed, researched, tried.
fn in_workshop(repo: &Repo) -> String {
    commit(&repo.path);
    let agent = agent_file(&repo.outside());
    assert_eq!(new_bench(repo).code, 0);
    for _ in 0..3 {
        let run = run_stage(repo, &agent);
        assert_eq!(run.code, 0, "{}", run.stderr);
    }
    agent
}

#[test]
fn feedback_records_a_round_and_sends_the_bench_back_to_trying() {
    let repo = Repo::new();
    in_workshop(&repo);
    let fed = repo.run(&[
        "bench",
        "feedback",
        "BEN-0001",
        "Cost matters more.",
        "--changed",
        "cost is now high",
    ]);
    assert_eq!(fed.code, 0, "{}", fed.stderr);
    let shown = repo.run(&["show", "BEN-0001", "--json"]).json();
    assert_eq!(shown["state"], "trying", "{shown}");
    let round = &shown["snapshot"]["rounds"][0];
    assert_eq!(round["by"], "human", "{shown}");
    assert_eq!(round["place"], "feedback", "{shown}");
    assert_eq!(round["said"], "Cost matters more.", "{shown}");
    assert_eq!(round["changed"], "cost is now high", "{shown}");
}

#[test]
fn feedback_with_no_change_leaves_the_bench_in_the_workshop_for_the_recommendation() {
    let repo = Repo::new();
    let agent = in_workshop(&repo);
    let fed = repo.run(&["bench", "feedback", "BEN-0001", "Fine, go on."]);
    assert_eq!(fed.code, 0, "{}", fed.stderr);
    assert_eq!(
        repo.run(&["show", "BEN-0001", "--json"]).json()["state"],
        "workshop"
    );
    let recommended = run_stage(&repo, &agent);
    assert_eq!(recommended.code, 0, "{}", recommended.stderr);
    assert_eq!(
        repo.run(&["show", "BEN-0001", "--json"]).json()["state"],
        "recommended"
    );
}

#[test]
fn an_agent_role_cannot_answer_the_workshop_or_choose() {
    let repo = Repo::new();
    let agent = in_workshop(&repo);
    for role in ["steward", "coder"] {
        for args in [
            &["bench", "feedback", "BEN-0001", "Go on."][..],
            &["bench", "workshop", "BEN-0001"][..],
            &["bench", "workshop", "BEN-0001", "--said", "Go on."][..],
            &["bench", "choose", "BEN-0001"][..],
        ] {
            let refused = run_as(&repo.path, role, args);
            assert_ne!(refused.code, 0, "{role} {args:?}");
        }
    }
    let shown = repo.run(&["show", "BEN-0001", "--json"]).json();
    assert_eq!(shown["state"], "workshop", "{shown}");
    assert!(
        shown["snapshot"]["rounds"]
            .as_array()
            .is_none_or(Vec::is_empty),
        "{shown}"
    );
    drop(agent);
}

#[test]
fn workshop_prints_the_state_and_takes_the_humans_answer() {
    let repo = Repo::new();
    in_workshop(&repo);
    let pulled = repo.run(&["bench", "workshop", "BEN-0001"]);
    assert_eq!(pulled.code, 0, "{}", pulled.stderr);
    assert!(
        pulled.stdout.contains("bench BEN-0001 workshop"),
        "{}",
        pulled.stdout
    );
    assert!(
        pulled.stdout.contains("jobs per second 2000"),
        "{}",
        pulled.stdout
    );
    let pushed = repo.run(&["bench", "workshop", "BEN-0001", "--said", "Looks right."]);
    assert_eq!(pushed.code, 0, "{}", pushed.stderr);
    let shown = repo.run(&["show", "BEN-0001", "--json"]).json();
    assert_eq!(
        shown["snapshot"]["rounds"][0]["place"], "workshop",
        "{shown}"
    );
}

#[test]
fn choosing_a_recommended_bench_proposes_a_decision_that_adds_the_library() {
    let repo = Repo::new();
    let agent = in_workshop(&repo);
    assert_eq!(
        repo.run(&["bench", "feedback", "BEN-0001", "Go on."]).code,
        0
    );
    assert_eq!(run_stage(&repo, &agent).code, 0);
    let early = repo.run(&["bench", "choose", "BEN-0001", "--option", "missing"]);
    assert_ne!(early.code, 0);
    let chose = repo.run(&["bench", "choose", "BEN-0001"]);
    assert_eq!(chose.code, 0, "{}", chose.stderr);
    let bench = repo.run(&["show", "BEN-0001", "--json"]).json();
    assert_eq!(bench["state"], "decided", "{bench}");
    let decision = repo.run(&["show", "DEC-0001", "--json"]).json();
    assert_eq!(decision["state"], "proposed", "{decision}");
    assert!(
        decision["snapshot"]["template"]["gain"]
            .as_str()
            .unwrap()
            .contains("jobs per second 2000"),
        "{decision}"
    );
    assert_eq!(
        decision["snapshot"]["template"]["from"], "bench BEN-0001",
        "{decision}"
    );
    let library = &decision["snapshot"]["architecture_delta"][0]["content"];
    assert_eq!(library["entry"], "library", "{decision}");
    assert_eq!(library["name"], "alpha", "{decision}");
    assert_eq!(library["ring"], "adopt", "{decision}");
    let again = repo.run(&["bench", "choose", "BEN-0001"]);
    assert_ne!(again.code, 0);
    assert!(
        repo.run(&["show", "DEC-0002"]).code != 0,
        "a refused choice burns no decision number"
    );
}
