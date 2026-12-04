//! MIS-0007 milestone 5: concurrent runs of the binary on one repository. Every write
//! takes the store-wide lock for the whole command, so two writers never both take a
//! step, and a concurrent sync never pushes part of a command's writes.

use std::path::Path;
use std::process::{Child, Command as Process, Output, Stdio};

use crate::common::*;

/// Starts the binary in `dir` without waiting for it.
fn spawn(dir: &Path, role: Option<&str>, args: &[&str]) -> Child {
    let mut command = Process::new(assert_cmd::cargo::cargo_bin("minifactory"));
    command
        .current_dir(dir)
        .env_remove("MINIFACTORY_ROLE")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(role) = role {
        command.env("MINIFACTORY_ROLE", role);
    }
    command.spawn().unwrap()
}

fn finish(child: Child) -> Run {
    let Output {
        status,
        stdout,
        stderr,
    } = child.wait_with_output().unwrap();
    Run {
        code: status.code().unwrap_or(-1),
        stdout: String::from_utf8(stdout).unwrap(),
        stderr: String::from_utf8(stderr).unwrap(),
    }
}

/// Two runs of the same step at once: exactly one takes it, the other reports the
/// model's refusal, and the entity's ref replays to its snapshot.
fn race(dir: &Path, role: &str, args: &[&str], expected: &str) {
    let first = spawn(dir, Some(role), args);
    let second = spawn(dir, Some(role), args);
    let runs = [finish(first), finish(second)];
    let won: Vec<&Run> = runs.iter().filter(|run| run.code == 0).collect();
    assert_eq!(
        won.len(),
        1,
        "{args:?}: {:?}",
        runs.iter().map(|r| &r.stderr).collect::<Vec<_>>()
    );
    let lost = runs.iter().find(|run| run.code != 0).unwrap();
    let line = lost.assert_one_line_error();
    assert!(line.contains(expected), "{args:?}: {line}");
    assert!(!line.contains("corrupt"), "{line}");
}

#[test]
fn two_writers_racing_on_one_step_never_both_take_it() {
    for _ in 0..3 {
        let repo = Repo::new();
        ready_mission(&repo.path);
        write_file(&repo.path, "tests/a.rs", "");
        commit_tests(&repo.path);
        race(
            &repo.path,
            "coder",
            &["milestone", "start", "MIL-0001"],
            "MIL-0001",
        );
        race(
            &repo.path,
            "coder",
            &["milestone", "tests-written", "MIL-0001", "--files", "tests"],
            "MIL-0001",
        );
        let log = repo.run(&["log", "MIL-0001", "--json"]).json();
        let events: Vec<&str> = log
            .as_array()
            .unwrap()
            .iter()
            .map(|event| event["event"].as_str().unwrap())
            .collect();
        assert_eq!(events, ["created", "started", "tests_written"]);
        let store = repo.store();
        assert_eq!(
            store
                .verify::<minifactory_model::MilestoneSnapshot>(
                    minifactory_model::MilestoneId::new(1)
                )
                .unwrap(),
            None
        );
        store
            .read_board(minifactory_model::MissionId::new(1))
            .unwrap();
    }
}

#[test]
fn two_humans_racing_on_one_gate_never_both_pass_it() {
    for _ in 0..3 {
        let repo = Repo::new();
        step(
            &repo.path,
            &["decision", "propose", "--title", "Raced", "--body", BODY],
        );
        let accept = spawn(&repo.path, None, &["decision", "accept", "DEC-0001"]);
        let reject = spawn(&repo.path, None, &["decision", "reject", "DEC-0001"]);
        let runs = [finish(accept), finish(reject)];
        assert_eq!(runs.iter().filter(|run| run.code == 0).count(), 1);
        let lost = runs.iter().find(|run| run.code != 0).unwrap();
        let line = lost.assert_one_line_error();
        assert!(line.contains("DEC-0001"), "{line}");
        let log = repo.run(&["log", "DEC-0001", "--json"]).json();
        assert_eq!(log.as_array().unwrap().len(), 2);
    }
}

#[test]
fn concurrent_proposals_each_get_their_own_identifier() {
    let repo = Repo::new();
    let children: Vec<Child> = (0..4)
        .map(|n| {
            let title = format!("Proposal {n}");
            spawn(
                &repo.path,
                Some("author"),
                &["decision", "propose", "--title", &title, "--body", BODY],
            )
        })
        .collect();
    for child in children {
        let run = finish(child);
        assert_eq!(run.code, 0, "{}", run.stderr);
    }
    let listed = repo.run(&["list", "decisions", "--json"]).json_lines();
    let ids: Vec<&str> = listed
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["DEC-0001", "DEC-0002", "DEC-0003", "DEC-0004"]);
}

/// The milestones on the authority whose mission is not there: what a push of part of
/// a `mission new` would leave.
fn orphans_on(authority: &Path) -> Vec<String> {
    let refs = Pair::refs(authority);
    let mut orphans = Vec::new();
    for line in refs.iter().filter(|line| line.contains("/milestones/")) {
        let commit = line.split(' ').nth(1).unwrap();
        let state = git(authority, &["show", &format!("{commit}:state.json")]);
        let value: serde_json::Value = serde_json::from_str(&state).unwrap();
        let mission = value["milestone"]["mission"].as_str().unwrap();
        if !refs
            .iter()
            .any(|line| line.starts_with(&format!("refs/minifactory/missions/{mission} ")))
        {
            orphans.push(line.clone());
        }
    }
    orphans
}

#[test]
fn a_sync_never_pushes_part_of_a_mission_creation() {
    let pair = Pair::new();
    step(&pair.a, &["init"]);
    let outside = pair.authority.parent().unwrap();
    let text = plan_text("Raced", &[])
        + "\n[[milestones]]\nposition = 3\ntitle = \"Third\"\nbody = \"\"\n"
        + "\n[[milestones]]\nposition = 4\ntitle = \"Fourth\"\nbody = \"\"\n";
    let plan = plan_file(outside, "raced", &text);
    for _ in 0..4 {
        let new = spawn(&pair.a, None, &["mission", "new", "--from", &plan]);
        let syncs: Vec<Child> = (0..3).map(|_| spawn(&pair.a, None, &["sync"])).collect();
        let created = finish(new);
        assert_eq!(created.code, 0, "{}", created.stderr);
        for sync in syncs {
            let run = finish(sync);
            assert_eq!(run.code, 0, "{}", run.stderr);
            assert_eq!(orphans_on(&pair.authority), Vec::<String>::new());
        }
    }
    step(&pair.a, &["sync"]);
    assert_eq!(Pair::refs(&pair.authority), Pair::refs(&pair.a));
}

#[test]
fn every_write_command_waits_for_the_store_lock() {
    let repo = Repo::new();
    in_review(&repo.path);
    step(
        &repo.path,
        &["decision", "propose", "--title", "Locked", "--body", BODY],
    );
    step(
        &repo.path,
        &["initiative", "new", "--title", "Locked", "--goal", "G"],
    );
    let plan = plan_file(&repo.outside(), "locked", &plan_text("Locked", &[]));
    // The notebook `note import` reads, made before the lock is taken.
    step(
        &repo.path,
        &[
            "drive", "create", "--name", "notebook", "--scope", "shared", "--layout", "free",
            "--writer", "reviewer",
        ],
    );
    // A lock left by a writer that crashed: every write waits for it, then names it.
    let lock = repo.path.join(".git/minifactory.lock");
    std::fs::write(&lock, b"").unwrap();
    let before = refs(&repo.path);
    let commands: Vec<(Option<&str>, Vec<&str>)> = vec![
        (
            None,
            vec!["decision", "propose", "--title", "T", "--body", "B"],
        ),
        (None, vec!["decision", "accept", "DEC-0001"]),
        (None, vec!["decision", "reject", "DEC-0001"]),
        (
            None,
            vec!["decision", "supersede", "DEC-0001", "--by", "DEC-0001"],
        ),
        (
            None,
            vec!["initiative", "new", "--title", "T", "--goal", "G"],
        ),
        (None, vec!["initiative", "activate", "INI-0001"]),
        (None, vec!["initiative", "done", "INI-0001"]),
        (None, vec!["initiative", "abandon", "INI-0001"]),
        (None, vec!["mission", "new", "--from", &plan]),
        (None, vec!["mission", "ready", "MIS-0001"]),
        (None, vec!["mission", "resolve", "MIS-0001", "done"]),
        (Some("coder"), vec!["milestone", "start", "MIL-0001"]),
        (
            Some("coder"),
            vec!["milestone", "tests-written", "MIL-0001", "--files", "tests"],
        ),
        (
            Some("coder"),
            vec![
                "milestone",
                "implementation-done",
                "MIL-0001",
                "--files",
                "tests",
            ],
        ),
        (Some("coder"), vec!["milestone", "done", "MIL-0001"]),
        (Some("reviewer"), vec!["review", "valid", "MIS-0001"]),
        (
            Some("reviewer"),
            vec!["review", "not-valid", "MIS-0001", "--finding", "x"],
        ),
        (Some("fixer"), vec!["fix", "start", "FIX-0001"]),
        (Some("fixer"), vec!["fix", "done", "FIX-0001"]),
        (
            None,
            vec![
                "note", "write", "note", "--title", "T", "--scope", "project",
            ],
        ),
        (
            Some("coder"),
            vec!["note", "claim", "DBT-0001", "--link", "MIL-0001"],
        ),
        (Some("reviewer"), vec!["note", "fix", "DBT-0001"]),
        (Some("reviewer"), vec!["note", "mitigate", "RSK-0001"]),
        (
            Some("reviewer"),
            vec!["note", "obsolete", "DBT-0001", "gone"],
        ),
        (Some("reviewer"), vec!["note", "archive", "NTE-0001"]),
        (
            Some("reviewer"),
            vec!["note", "move-to-project", "DBT-0001"],
        ),
        (None, vec!["note", "accept", "RSK-0001"]),
        (None, vec!["note", "acknowledge", "ALR-0001"]),
        (None, vec!["note", "close", "ALR-0001"]),
        (None, vec!["note", "import"]),
    ];
    let children: Vec<(Vec<&str>, Child)> = commands
        .iter()
        .map(|(role, args)| (args.clone(), spawn(&repo.path, *role, args)))
        .collect();
    for (args, child) in children {
        let run = finish(child);
        let line = run.assert_one_line_error();
        assert!(line.contains("minifactory.lock"), "{args:?}: {line}");
    }
    assert_eq!(refs(&repo.path), before);
}

// MIS-0090 milestone 2: two `init` at once create one project drive.

#[test]
fn two_init_at_once_leave_exactly_one_project_drive_and_one_says_kept() {
    for with_authority in [false, true] {
        for _ in 0..3 {
            let pair = Pair::new();
            let repo = Repo::new();
            let dir = if with_authority { &pair.a } else { &repo.path };
            if with_authority {
                // Recorded beforehand: two `init` that both record it would race on the
                // configuration file, which is not what is under test.
                git(dir, &["config", "minifactory.authority", "origin"]);
            }
            let first = spawn(dir, None, &["init"]);
            let second = spawn(dir, None, &["init"]);
            let runs = [finish(first), finish(second)];
            for run in &runs {
                assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
            }
            let drive_lines: Vec<&str> = runs
                .iter()
                .flat_map(|run| run.stdout.lines())
                .filter(|line| line.starts_with("drive "))
                .collect();
            assert_eq!(drive_lines.len(), 2, "{drive_lines:?}");
            assert_eq!(
                drive_lines
                    .iter()
                    .filter(|line| line.starts_with("drive DRV-0001 created project "))
                    .count(),
                1,
                "{drive_lines:?}"
            );
            assert_eq!(
                drive_lines
                    .iter()
                    .filter(|line| **line == "drive DRV-0001 kept project project")
                    .count(),
                1,
                "{drive_lines:?}"
            );
            let listed = run(dir, &["--json", "list", "drives"]).json_lines();
            assert_eq!(listed.len(), 1, "{listed:?}");
            assert_eq!(listed[0]["id"], "DRV-0001");
            assert_eq!(
                git(dir, &["for-each-ref", "refs/minifactory/counters/drives"])
                    .lines()
                    .count(),
                1
            );
        }
    }
}
