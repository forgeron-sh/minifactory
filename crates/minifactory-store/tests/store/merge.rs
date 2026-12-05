//! What a clone reads and pushes about a mission's branch (the server does the merge,
//! DEC-0064).

use std::path::{Path, PathBuf};

use minifactory_model::MissionId;
use minifactory_store::StoreError;

use crate::common::*;

const BRANCH: &str = "refs/heads/minifactory/MIS-0031";

fn mission() -> MissionId {
    MissionId::new(31)
}

fn write_and_commit(dir: &Path, name: &str, text: &str) {
    std::fs::write(dir.join(name), text).unwrap();
    git(dir, &["add", name]);
    git(dir, &["commit", "-q", "-m", name]);
}

/// A repository with one commit on its base, and the mission's worktree with one commit
/// of its own, `work.txt`, on `minifactory/MIS-0031`. The mission's worktree is removed,
/// so the base is the only worktree.
fn repo_with_mission() -> Repo {
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    let added = repo.store().add_mission_worktree(mission()).unwrap();
    write_and_commit(&added.path, "work.txt", "work\n");
    repo.store().remove_mission_worktree(mission()).unwrap();
    repo
}

fn base(repo: &Repo) -> String {
    repo.git(&["symbolic-ref", "--short", "HEAD"])
}

fn base_ref(repo: &Repo) -> String {
    format!("refs/heads/{}", base(repo))
}

/// A machine that signs commits with a program that fails must not fail a fixture commit
/// before the code under test runs (NB-0124).
#[test]
fn a_fixture_commit_ignores_a_global_configuration_that_signs() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("gitconfig");
    std::fs::write(
        &config,
        "[commit]\n\tgpgsign = true\n[gpg]\n\tprogram = false\n",
    )
    .unwrap();
    let work = dir.path().join("work");
    std::fs::create_dir(&work).unwrap();
    git(&work, &["init", "-q"]);
    std::fs::write(work.join("a.txt"), "a\n").unwrap();
    git(&work, &["add", "a.txt"]);
    let global = config.to_str().unwrap();
    git_with_env(
        &work,
        &["commit", "-q", "-m", "a"],
        &[],
        &[("GIT_CONFIG_GLOBAL", global)],
    );
}

// MIS-0056 milestone 2: the push of one branch and the read of the remote's default.

/// `repo_with_mission` with a bare authority at `../authority.git` as `origin`.
fn with_authority() -> (Repo, PathBuf) {
    let repo = repo_with_mission();
    let bare = repo.path.parent().unwrap().join("authority.git");
    std::fs::create_dir(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    repo.git(&["remote", "add", "origin", bare.to_str().unwrap()]);
    (repo, bare)
}

#[test]
fn a_branch_push_puts_the_branch_on_the_remote_at_the_local_commit() {
    let (repo, bare) = with_authority();
    repo.store()
        .push_branch("origin", "minifactory/MIS-0031")
        .unwrap();
    assert_eq!(
        git(&bare, &["rev-parse", BRANCH]),
        repo.ref_target(BRANCH).unwrap()
    );
}

#[test]
fn a_branch_that_does_not_move_forward_is_refused_and_left_unchanged() {
    let (repo, bare) = with_authority();
    // The remote holds a branch of that name that the local one does not lead from.
    let tree = git(&bare, &["hash-object", "-t", "tree", "-w", "--stdin"]);
    let other = git(&bare, &["commit-tree", &tree, "-m", "another history"]);
    git(&bare, &["update-ref", BRANCH, &other]);
    let before = git(&bare, &["rev-parse", BRANCH]);
    let err = repo
        .store()
        .push_branch("origin", "minifactory/MIS-0031")
        .unwrap_err();
    assert!(
        matches!(
            err,
            StoreError::Rejected {
                command: "push",
                ..
            }
        ),
        "{err:?}"
    );
    assert_eq!(git(&bare, &["rev-parse", BRANCH]), before);
}

#[test]
fn the_default_branch_of_a_remote_is_the_branch_its_head_names() {
    let (repo, bare) = with_authority();
    repo.git(&["push", "-q", "origin", &base_ref(&repo)]);
    git(&bare, &["symbolic-ref", "HEAD", &base_ref(&repo)]);
    assert_eq!(
        repo.store().remote_default_branch("origin").unwrap(),
        Some(base(&repo))
    );
    repo.git(&[
        "push",
        "-q",
        "origin",
        &format!("{}:refs/heads/trunk", base_ref(&repo)),
    ]);
    git(&bare, &["symbolic-ref", "HEAD", "refs/heads/trunk"]);
    assert_eq!(
        repo.store().remote_default_branch("origin").unwrap(),
        Some("trunk".to_owned())
    );
}

#[test]
fn the_default_branch_of_a_remote_whose_head_names_a_missing_branch_is_none() {
    let (repo, bare) = with_authority();
    git(&bare, &["symbolic-ref", "HEAD", "refs/heads/nothing"]);
    assert_eq!(repo.store().remote_default_branch("origin").unwrap(), None);
}

// MIS-0056 milestone 3: whether a mission's branch is merged into the base.

#[test]
fn a_mission_with_no_branch_is_not_merged() {
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    assert!(!repo.store().branch_merged(mission()).unwrap());
}

#[test]
fn a_branch_with_a_commit_the_base_lacks_is_not_merged() {
    let repo = repo_with_mission();
    assert!(!repo.store().branch_merged(mission()).unwrap());
}

#[test]
fn a_branch_with_no_commit_of_its_own_is_merged() {
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    repo.store().add_mission_worktree(mission()).unwrap();
    repo.store().remove_mission_worktree(mission()).unwrap();
    assert!(repo.store().branch_merged(mission()).unwrap());
}

#[test]
fn a_branch_is_merged_once_the_base_moved_to_include_it() {
    let repo = repo_with_mission();
    let store = repo.store();
    assert!(!store.branch_merged(mission()).unwrap(), "before the move");
    repo.git(&[
        "merge",
        "--no-ff",
        "-q",
        "-m",
        "merge",
        "minifactory/MIS-0031",
    ]);
    assert!(store.branch_merged(mission()).unwrap(), "after the move");
}

#[test]
fn on_a_detached_head_or_a_mission_branch_there_is_no_base_and_nothing_is_merged() {
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    repo.store().add_mission_worktree(mission()).unwrap();
    repo.store().remove_mission_worktree(mission()).unwrap();
    repo.git(&["checkout", "-q", "minifactory/MIS-0031"]);
    assert!(
        !repo.store().branch_merged(mission()).unwrap(),
        "on its branch"
    );
    repo.git(&["checkout", "-q", "--detach"]);
    assert!(!repo.store().branch_merged(mission()).unwrap(), "detached");
}

#[test]
fn an_unborn_base_is_not_merged_and_is_no_error() {
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    repo.store().add_mission_worktree(mission()).unwrap();
    repo.store().remove_mission_worktree(mission()).unwrap();
    // The mission's branch exists and HEAD names a branch with no commit.
    repo.git(&["checkout", "-q", "--orphan", "unborn"]);
    assert!(!repo.store().branch_merged(mission()).unwrap());
}
