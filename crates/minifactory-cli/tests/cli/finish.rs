//! MIS-0271 milestone 1: `minifactory finish` refuses with one reason a line and ends
//! the session when nothing is left (DEC-0117), through the binary and a real server.

use std::path::{Path, PathBuf};
use std::process::Output;

use minifactory_model::{Role, SessionId};

use crate::common::*;
use crate::sessions::{now, session};

struct Setup {
    repo: Repo,
    remote: PathBuf,
    id: SessionId,
}

/// A mission with a coder session, a free drive the coder writes, and a remote.
fn setup() -> Setup {
    let repo = Repo::new();
    let (mission, _) = self::mission(&repo.store(), "Finish", 1);
    step(
        &repo.path,
        &[
            "drive", "create", "--name", "notes", "--scope", "shared", "--layout", "free",
            "--writer", "coder",
        ],
    );
    let id = session(&repo.store(), mission, Role::Coder, "laptop", now(), &[]);
    git(&repo.path, &["config", "user.name", "test"]);
    git(&repo.path, &["config", "user.email", "test@localhost"]);
    git(
        &repo.path,
        &["commit", "-q", "--allow-empty", "-m", "start"],
    );
    let remote = repo.outside().join("remote.git");
    std::fs::create_dir(&remote).unwrap();
    git(&remote, &["init", "-q", "--bare"]);
    git(
        &repo.path,
        &["remote", "add", "origin", remote.to_str().unwrap()],
    );
    Setup { repo, remote, id }
}

fn push(setup: &Setup) {
    let branch = git(&setup.repo.path, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(
        &setup.repo.path,
        &["push", "-q", "origin", &format!("HEAD:refs/heads/{branch}")],
    );
}

fn session_command(dir: &Path, args: &[&str]) -> Output {
    minifactory(dir)
        .env("MINIFACTORY_SESSION", "SES-0001")
        .args(args)
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn start(setup: &Setup) {
    let output = session_command(&setup.repo.path, &["start", "MIS-0001"]);
    assert!(output.status.success(), "{}", stderr(&output));
}

fn drive_folder(dir: &Path) -> PathBuf {
    std::fs::read_dir(dir.join(".minifactory/drives"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.to_string_lossy().ends_with("-notes"))
        .unwrap()
}

fn ended(setup: &Setup) -> bool {
    let shown = setup
        .repo
        .run(&["show", &setup.id.to_string(), "--json"])
        .json();
    shown.to_string().contains("\"ended\"")
}

#[test]
fn a_branch_that_is_not_pushed_refuses_and_names_it_and_the_session_lives() {
    let setup = setup();
    start(&setup);
    let output = session_command(&setup.repo.path, &["finish"]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("is not pushed"),
        "{}",
        stderr(&output)
    );
    assert!(!ended(&setup));
}

#[test]
fn with_nothing_left_the_skill_is_removed_and_the_session_ends() {
    let setup = setup();
    start(&setup);
    push(&setup);
    let skills = setup.repo.path.join(".claude/skills");
    assert!(
        std::fs::read_dir(&skills).unwrap().next().is_some(),
        "start loaded a skill"
    );
    let output = session_command(&setup.repo.path, &["finish"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(std::fs::read_dir(&skills).unwrap().next().is_none());
    assert!(ended(&setup));
    let _ = &setup.remote;
}

#[test]
fn a_conflict_file_refuses_and_is_named_until_it_is_removed_and_synced() {
    let setup = setup();
    start(&setup);
    push(&setup);
    let copy = drive_folder(&setup.repo.path).join("plan.conflict-SES-0002.md");
    std::fs::write(&copy, "their side\n").unwrap();
    let output = session_command(&setup.repo.path, &["finish"]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("plan.conflict-SES-0002.md is a conflict copy"),
        "{}",
        stderr(&output)
    );
    std::fs::remove_file(&copy).unwrap();
    let output = session_command(&setup.repo.path, &["finish"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(ended(&setup));
}
