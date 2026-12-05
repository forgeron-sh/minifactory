//! MIS-0241: the last `milestone done` of a coder pushes the mission's branch, and only a
//! push that succeeded lets the step reach the server, which then opens the change.

use crate::common::*;

/// A mission with one milestone left to finish, on its branch, with a remote `origin`.
fn with_remote(repo: &Repo, remote: &std::path::Path) {
    ready_mission(&repo.path);
    git(&repo.path, &["config", "user.name", "test"]);
    git(&repo.path, &["config", "user.email", "test@localhost"]);
    git(
        &repo.path,
        &["checkout", "-q", "-b", "minifactory/MIS-0001"],
    );
    git(remote, &["init", "-q", "--bare"]);
    git(
        &repo.path,
        &["remote", "add", "origin", remote.to_str().unwrap()],
    );
    write_file(&repo.path, "tests/a.rs", "#[test] fn a() {}\n");
    run_milestone(&repo.path, "MIL-0001", "tests");
    step_as(&repo.path, "coder", &["milestone", "start", "MIL-0002"]);
    commit_tests(&repo.path);
    step_as(
        &repo.path,
        "coder",
        &["milestone", "tests-written", "MIL-0002", "--files", "tests"],
    );
    step_as(
        &repo.path,
        "coder",
        &[
            "milestone",
            "implementation-done",
            "MIL-0002",
            "--files",
            ".",
        ],
    );
}

fn mission_state(repo: &Repo) -> String {
    repo.run(&["show", "MIS-0001", "--json"]).json()["mission"]["state"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn the_last_done_pushes_the_mission_branch_before_it_requests_the_review() {
    let repo = Repo::new();
    let remote = repo.outside().join("remote.git");
    std::fs::create_dir(&remote).unwrap();
    with_remote(&repo, &remote);
    let head = git(&repo.path, &["rev-parse", "HEAD"]);

    step_as(&repo.path, "coder", &["milestone", "done", "MIL-0002"]);

    assert_eq!(mission_state(&repo), "review");
    assert_eq!(git(&remote, &["rev-parse", "minifactory/MIS-0001"]), head);
}

#[test]
fn a_milestone_that_is_not_the_last_pushes_nothing() {
    let repo = Repo::new();
    let remote = repo.outside().join("remote.git");
    std::fs::create_dir(&remote).unwrap();
    with_remote(&repo, &remote);
    // MIL-0001 is done already and nothing was pushed by it.
    assert_eq!(git(&remote, &["branch", "--list"]), "");
}

#[test]
fn a_remote_that_refuses_the_push_writes_no_step_and_says_why_in_one_line() {
    let repo = Repo::new();
    let remote = repo.outside().join("remote.git");
    std::fs::create_dir(&remote).unwrap();
    with_remote(&repo, &remote);
    let hook = remote.join("hooks/pre-receive");
    std::fs::write(&hook, "#!/bin/sh\necho refused >&2\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    let run = run_as(&repo.path, "coder", &["milestone", "done", "MIL-0002"]);

    run.assert_one_line_error();
    assert_eq!(mission_state(&repo), "running");
    assert_eq!(
        repo.run(&["show", "MIL-0002", "--json"]).json()["state"],
        "implementation_done"
    );
}

#[test]
fn a_repository_with_no_remote_has_nothing_to_push_and_the_review_is_requested() {
    let repo = Repo::new();
    ready_mission(&repo.path);
    write_file(&repo.path, "tests/a.rs", "#[test] fn a() {}\n");
    run_milestone(&repo.path, "MIL-0001", "tests");
    run_milestone(&repo.path, "MIL-0002", "tests");
    assert_eq!(mission_state(&repo), "review");
}
