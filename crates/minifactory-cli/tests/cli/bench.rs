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
