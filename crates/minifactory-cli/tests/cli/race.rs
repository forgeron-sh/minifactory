//! MIS-0007 milestone 5: concurrent runs of the binary on one repository. Every write
//! is ordered by the server's writer, so two writers never both take a step.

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

// MIS-0090 milestone 2: two `init` at once create one project drive.

#[test]
fn two_init_at_once_leave_exactly_one_project_drive_and_one_says_kept() {
    {
        for _ in 0..3 {
            let repo = Repo::new();
            let dir = &repo.path;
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
        }
    }
}
