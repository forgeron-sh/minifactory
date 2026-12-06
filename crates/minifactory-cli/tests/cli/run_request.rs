//! MIS-0167 milestone 1: `minifactory run` only asks the server to release a job and says
//! where it waits. It starts no process and writes no session on this machine.

use crate::common::*;

/// A repository with its store initialised and MIS-0001 ready.
fn repo_with_a_ready_mission() -> Repo {
    let repo = Repo::new();
    crate::drive::code_commit(&repo);
    step(&repo.path, &["init"]);
    ready_mission(&repo.path);
    repo
}

#[test]
fn run_says_where_the_job_of_a_ready_mission_waits_and_starts_nothing() {
    let repo = repo_with_a_ready_mission();
    let run = repo.run(&["run", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        run.stdout.trim_end(),
        "MIS-0001 coder job 1 queued: next for a runner"
    );
    let sessions = repo.run(&["list", "sessions"]);
    assert!(!sessions.stdout.contains("SES-"), "{}", sessions.stdout);
}

#[test]
fn under_manual_dispatch_run_is_what_releases_the_job() {
    let repo = Repo::new();
    crate::drive::code_commit(&repo);
    step(&repo.path, &["init"]);
    step(&repo.path, &["settings", "set", "dispatch", "manual"]);
    ready_mission(&repo.path);
    let shown = repo.run(&["settings", "show"]).stdout;
    assert!(shown.contains("dispatch manual"), "{shown}");
    let run = repo.run(&["run", "MIS-0001", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    assert_eq!(json["jobs"][0]["mission"], "MIS-0001");
    assert_eq!(json["jobs"][0]["state"], "queued");
    assert_eq!(json["jobs"][0]["ahead"], 0);
}

#[test]
fn dispatch_is_auto_or_manual() {
    let repo = Repo::new();
    crate::drive::code_commit(&repo);
    step(&repo.path, &["init"]);
    let shown = repo.run(&["settings", "show"]).stdout;
    assert!(shown.contains("dispatch auto"), "{shown}");
    let refused = repo.run(&["settings", "set", "dispatch", "sometimes"]);
    assert_ne!(refused.code, 0);
    assert!(refused.stderr.contains("auto"), "{}", refused.stderr);
}

#[test]
fn run_of_a_mission_the_flow_calls_nothing_for_is_refused_in_one_line() {
    let repo = repo_with_a_ready_mission();
    let run = repo.run(&["run", "MIS-0042"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0042"), "{line}");
    assert!(line.contains("no session"), "{line}");
}

#[test]
fn run_triage_with_no_triage_job_waiting_says_so() {
    let repo = repo_with_a_ready_mission();
    let run = repo.run(&["run", "--triage"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout.trim_end(), "no job waits for a runner");
}

#[test]
fn the_triage_settings_are_the_humans_and_run_triage_makes_and_releases_the_project_job() {
    let repo = repo_with_a_ready_mission();
    step(&repo.path, &["settings", "set", "triage", "manual"]);
    step(&repo.path, &["settings", "set", "triage-settle", "30"]);
    step(&repo.path, &["settings", "set", "triage-batch", "3"]);
    let shown = repo.run(&["settings", "show"]).stdout;
    for row in ["triage manual", "triage-settle 30", "triage-batch 3"] {
        assert!(shown.contains(row), "{row} in {shown}");
    }
    let refused = repo.run(&["settings", "set", "triage-batch", "0"]);
    assert_ne!(refused.code, 0);
    let refused = repo.run(&["settings", "set", "triage", "sometimes"]);
    assert_ne!(refused.code, 0);
    // A bug the reviewer's session wrote waits in triage.
    let store = repo.store();
    let reviewer = crate::questions::session(
        &store,
        minifactory_model::MissionId::new(1),
        minifactory_model::Role::Reviewer,
        &[],
    );
    let written = crate::questions::with(
        &repo.path,
        Some("reviewer"),
        Some(&reviewer.to_string()),
        &[
            "ticket",
            "new",
            "bug",
            "--title",
            "A defect",
            "--scope",
            "project",
            "--severity",
            "high",
            "--effort",
            "S",
            "--evidence",
            "reproduced",
            "--actor",
            "crafted",
        ],
    );
    assert_eq!(written.code, 0, "{}{}", written.stdout, written.stderr);
    // The job belongs to the project: it is made when the human asks, whatever the wait.
    let run = repo.run(&["run", "--triage", "--json"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let json = run.json();
    assert_eq!(json["jobs"][0]["role"], "triage");
    assert!(json["jobs"][0]["mission"].is_null(), "{json}");
    assert_eq!(json["jobs"][0]["state"], "queued");
}
