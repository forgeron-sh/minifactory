//! `minifactory doctor`: the exit code, and that it changes nothing.

use std::path::{Path, PathBuf};

use minifactory_model::schedule::{Account, Billing, Isolation, Offer, Pool};
use minifactory_protocol::Claim;

use crate::common::*;

const MACHINE: &str = r#"
name = "laptop"

[[project]]
url = "http://127.0.0.1/p/demo"
priority = 10

[[pool]]
name = "main"
kind = "local"
agent = "claude"
models = ["opus"]
slots = 1
"#;

const AGENT: &str = "[agents.claude]\ncommand = [\"sh\"]\nprompt = \"{prompt}\"\n";

fn tree(dir: &Path, into: &mut Vec<(PathBuf, Vec<u8>)>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            tree(&path, into);
        } else {
            into.push((path.clone(), std::fs::read(&path).unwrap()));
        }
    }
}

fn snapshot(dirs: &[&Path]) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    for dir in dirs {
        tree(dir, &mut all);
    }
    all
}

fn doctor(repo: &Repo, xdg: &Path, extra: &[&str]) -> Run {
    let output = minifactory(&repo.path)
        .arg("doctor")
        .args(extra)
        .env("XDG_CONFIG_HOME", xdg)
        .env("HOME", xdg)
        .output()
        .unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn status_of(run: &Run, name: &str) -> String {
    let json = run.json();
    json["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|check| check["name"] == name)
        .unwrap_or_else(|| panic!("no check {name} in {json}"))["status"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn a_machine_with_no_file_and_no_runner_exits_1_and_says_what_to_fix() {
    let repo = Repo::new();
    let xdg = tempfile::tempdir().unwrap();
    let run = doctor(&repo, xdg.path(), &["--json"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert_eq!(status_of(&run, "project"), "ok");
    assert_eq!(status_of(&run, "server"), "ok");
    assert_eq!(status_of(&run, "machine"), "fail");
    assert_eq!(status_of(&run, "runner"), "fail");
}

#[test]
fn a_repository_that_is_not_a_project_fails_on_the_project() {
    let repo = Repo::unconnected();
    let xdg = tempfile::tempdir().unwrap();
    let run = doctor(&repo, xdg.path(), &["--json"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert_eq!(status_of(&run, "project"), "fail");
}

#[test]
fn doctor_writes_nothing() {
    let repo = Repo::new();
    let xdg = tempfile::tempdir().unwrap();
    let before = snapshot(&[&repo.path.join(".git"), xdg.path()]);
    let run = doctor(&repo, xdg.path(), &[]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert_eq!(snapshot(&[&repo.path.join(".git"), xdg.path()]), before);
    let log = repo.served.client("demo", &repo.token).sync_id().unwrap();
    doctor(&repo, xdg.path(), &[]);
    assert_eq!(
        repo.served.client("demo", &repo.token).sync_id().unwrap(),
        log,
        "the server saw a write"
    );
}

/// Needs the `duckdb` command line on `PATH`, as the CI job installs it.
#[test]
fn a_machine_that_can_run_the_factory_exits_0() {
    let repo = Repo::new();
    let remote = repo.outside().join("remote.git");
    git(&repo.outside(), &["init", "-q", "--bare", "remote.git"]);
    git(
        &repo.path,
        &["remote", "add", "origin", remote.to_str().unwrap()],
    );
    git(
        &repo.path,
        &["commit", "-q", "--allow-empty", "-m", "first"],
    );
    git(&repo.path, &["push", "-q", "origin", "HEAD"]);
    let xdg = tempfile::tempdir().unwrap();
    let config = xdg.path().join("minifactory");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(config.join("machine.toml"), MACHINE).unwrap();
    std::fs::write(config.join("agent.toml"), AGENT).unwrap();
    let runner = repo.served.client("demo", &repo.runner_token());
    let claimed = runner
        .claim(&Claim {
            offer: Offer {
                agent_tools: vec!["claude".to_owned()],
                models: Vec::new(),
                builds: true,
                pools: vec![Pool {
                    name: "main".to_owned(),
                    agent: "claude".to_owned(),
                    account: Account {
                        name: "max".to_owned(),
                        billing: Billing::Subscription,
                        slots: Some(1),
                    },
                    models: Vec::new(),
                    isolation: Isolation::Worktree,
                    tags: Vec::new(),
                    builds: true,
                }],
            },
            host: "laptop".to_owned(),
        })
        .unwrap();
    assert!(claimed.is_none());
    let run = doctor(&repo, xdg.path(), &[]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
}
