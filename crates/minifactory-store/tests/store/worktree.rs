//! MIS-0030 milestone 1: a mission's branch and worktree, added and removed by the store
//! through `git worktree`, under the main worktree's root.

use std::path::{Path, PathBuf};

use minifactory_model::MissionId;
use minifactory_store::{Store, StoreError};

use crate::common::*;

const BRANCH: &str = "refs/heads/minifactory/MIS-0030";

fn mis() -> MissionId {
    MissionId::new(30)
}

/// A repository with one commit on its branch.
fn repo_with_commit() -> Repo {
    let repo = Repo::new();
    std::fs::write(repo.path.join("README.md"), "code\n").unwrap();
    repo.git(&["add", "README.md"]);
    repo.git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-q",
        "-m",
        "code",
    ]);
    repo
}

fn commit_in(dir: &Path, name: &str) {
    std::fs::write(dir.join(name), "x\n").unwrap();
    git(dir, &["add", name]);
    git(
        dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            name,
        ],
    );
}

/// What the main worktree shows: its status, its HEAD and its branch.
fn main_state(repo: &Repo) -> (String, String, String) {
    (
        repo.git(&["status", "--porcelain"]),
        repo.git(&["rev-parse", "HEAD"]),
        repo.git(&["symbolic-ref", "HEAD"]),
    )
}

fn worktree_path(repo: &Repo) -> PathBuf {
    repo.path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees/MIS-0030")
}

fn same(left: &Path, right: &Path) -> bool {
    left.canonicalize().unwrap() == right.canonicalize().unwrap()
}

#[test]
fn a_first_add_creates_the_branch_at_the_base_and_the_worktree() {
    let repo = repo_with_commit();
    let before = main_state(&repo);
    let base = repo.git(&["symbolic-ref", "HEAD"]);
    let base_commit = repo.git(&["rev-parse", "HEAD"]);
    let added = repo.store().add_mission_worktree(mis()).unwrap();
    assert!(added.created);
    assert!(same(&added.path, &worktree_path(&repo)), "{:?}", added.path);
    assert_eq!(
        repo.ref_target(BRANCH).as_deref(),
        Some(base_commit.as_str())
    );
    assert_eq!(repo.git(&["rev-parse", &base]), base_commit);
    assert_eq!(
        git(&added.path, &["symbolic-ref", "HEAD"]),
        BRANCH,
        "the worktree is on the mission's branch"
    );
    assert!(added.path.join("README.md").is_file());
    assert_eq!(main_state(&repo), before);
}

#[test]
fn a_second_add_returns_the_same_path_and_changes_nothing() {
    let repo = repo_with_commit();
    let first = repo.store().add_mission_worktree(mis()).unwrap();
    commit_in(&first.path, "work.txt");
    let branch = repo.ref_target(BRANCH);
    let before = main_state(&repo);
    let second = repo.store().add_mission_worktree(mis()).unwrap();
    assert!(!second.created);
    assert_eq!(second.path, first.path);
    assert_eq!(repo.ref_target(BRANCH), branch);
    assert_eq!(main_state(&repo), before);
}

#[test]
fn an_add_after_the_branch_moved_keeps_the_branch_where_it_is() {
    let repo = repo_with_commit();
    let first = repo.store().add_mission_worktree(mis()).unwrap();
    commit_in(&first.path, "work.txt");
    repo.store().remove_mission_worktree(mis()).unwrap();
    // The base moves on, and the branch holds a commit of its own.
    commit_in(&repo.path, "later.txt");
    let branch = repo.ref_target(BRANCH);
    assert!(branch.is_some(), "the branch survives the removal");
    let again = repo.store().add_mission_worktree(mis()).unwrap();
    assert!(again.created);
    assert_eq!(repo.ref_target(BRANCH), branch, "the branch was moved");
    assert!(again.path.join("work.txt").is_file());
    assert!(!again.path.join("later.txt").exists());
}

#[test]
fn an_add_from_a_detached_head_is_refused_and_makes_nothing() {
    let repo = repo_with_commit();
    repo.git(&["checkout", "-q", "--detach"]);
    let before = main_state_detached(&repo);
    let err = repo.store().add_mission_worktree(mis()).unwrap_err();
    assert!(matches!(err, StoreError::WorktreeHeld { .. }), "{err}");
    assert!(err.to_string().contains("detached"), "{err}");
    assert_eq!(repo.ref_target(BRANCH), None);
    assert!(!worktree_path(&repo).exists());
    assert_eq!(main_state_detached(&repo), before);
}

fn main_state_detached(repo: &Repo) -> (String, String) {
    (
        repo.git(&["status", "--porcelain"]),
        repo.git(&["rev-parse", "HEAD"]),
    )
}

#[test]
fn an_add_from_inside_a_mission_worktree_lands_under_the_main_root_from_its_branch() {
    let repo = repo_with_commit();
    let first = repo.store().add_mission_worktree(mis()).unwrap();
    commit_in(&first.path, "work.txt");
    let inside = Store::discover(&first.path).unwrap();
    let other = inside.add_mission_worktree(MissionId::new(31)).unwrap();
    let expected = repo
        .path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees/MIS-0031");
    assert!(same(&other.path, &expected), "{:?}", other.path);
    assert_eq!(
        repo.ref_target("refs/heads/minifactory/MIS-0031"),
        repo.ref_target(BRANCH),
        "from the branch of the worktree it ran in"
    );
    assert!(
        !first.path.join(".minifactory/worktrees").exists(),
        "nothing nested in the mission worktree"
    );
}

#[test]
fn a_path_held_by_a_plain_folder_is_refused_naming_the_path() {
    let repo = repo_with_commit();
    let path = worktree_path(&repo);
    std::fs::create_dir_all(&path).unwrap();
    std::fs::write(path.join("mine.txt"), "mine\n").unwrap();
    let before = main_state(&repo);
    let err = repo.store().add_mission_worktree(mis()).unwrap_err();
    assert!(matches!(err, StoreError::WorktreeHeld { .. }), "{err}");
    assert!(err.to_string().contains("MIS-0030"), "{err}");
    assert_eq!(repo.ref_target(BRANCH), None, "no branch was made");
    assert_eq!(std::fs::read(path.join("mine.txt")).unwrap(), b"mine\n");
    assert_eq!(main_state(&repo), before);
}

#[test]
fn a_path_held_by_a_worktree_on_another_branch_is_refused() {
    let repo = repo_with_commit();
    let path = worktree_path(&repo);
    repo.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "other",
        path.to_str().unwrap(),
    ]);
    let err = repo.store().add_mission_worktree(mis()).unwrap_err();
    assert!(matches!(err, StoreError::WorktreeHeld { .. }), "{err}");
    assert_eq!(repo.ref_target(BRANCH), None);
}

#[test]
fn an_add_excludes_the_local_folder_from_the_main_status() {
    let repo = repo_with_commit();
    repo.store().add_mission_worktree(mis()).unwrap();
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    let exclude = std::fs::read_to_string(repo.path.join(".git/info/exclude")).unwrap();
    assert!(exclude.lines().any(|line| line == "/.minifactory/"));
}

#[test]
fn a_remove_with_an_uncommitted_file_is_refused_and_leaves_the_file() {
    let repo = repo_with_commit();
    let added = repo.store().add_mission_worktree(mis()).unwrap();
    std::fs::write(added.path.join("draft.txt"), "wip\n").unwrap();
    std::fs::write(added.path.join("README.md"), "changed\n").unwrap();
    let err = repo.store().remove_mission_worktree(mis()).unwrap_err();
    assert!(matches!(err, StoreError::WorktreeDirty { .. }), "{err}");
    let text = err.to_string();
    assert!(
        text.contains("draft.txt") && text.contains("README.md"),
        "{text}"
    );
    assert_eq!(
        std::fs::read(added.path.join("draft.txt")).unwrap(),
        b"wip\n"
    );
    assert!(repo.ref_target(BRANCH).is_some());
}

#[test]
fn a_clean_remove_deletes_the_worktree_and_keeps_the_branch() {
    let repo = repo_with_commit();
    let added = repo.store().add_mission_worktree(mis()).unwrap();
    commit_in(&added.path, "work.txt");
    let branch = repo.ref_target(BRANCH);
    let before = main_state(&repo);
    let removal = repo.store().remove_mission_worktree(mis()).unwrap();
    assert!(removal.removed);
    assert_eq!(removal.path, added.path);
    assert!(!added.path.exists());
    assert_eq!(repo.ref_target(BRANCH), branch);
    assert_eq!(main_state(&repo), before);
    assert!(
        !repo
            .git(&["worktree", "list", "--porcelain"])
            .contains("MIS-0030")
    );
}

#[test]
fn a_remove_deletes_a_worktree_that_holds_a_read_only_drive_and_keeps_the_branch() {
    // Tests that run as root pass whatever the permissions: the read-only drive stops
    // `git worktree remove` only for an owner who cannot write.
    let repo = repo_with_commit();
    let store = repo.store();
    let added = store.add_mission_worktree(mis()).unwrap();
    commit_in(&added.path, "work.txt");
    let restored = added.path.join(".minifactory/drives/DRV-0001");
    std::fs::create_dir_all(restored.join("notes")).unwrap();
    std::fs::write(restored.join("notes/a.md"), b"a\n").unwrap();
    std::fs::write(restored.join("b.md"), b"b\n").unwrap();
    minifactory_store::fit_folder(&restored, true).unwrap();
    assert!(
        std::fs::metadata(restored.join("notes/a.md"))
            .unwrap()
            .permissions()
            .readonly()
    );
    let branch = repo.ref_target(BRANCH);
    let removal = store.remove_mission_worktree(mis()).unwrap();
    assert!(removal.removed);
    assert!(!added.path.exists());
    assert_eq!(repo.ref_target(BRANCH), branch);
}

#[test]
fn a_remove_with_no_worktree_succeeds_and_says_so() {
    let repo = repo_with_commit();
    let before = main_state(&repo);
    let removal = repo.store().remove_mission_worktree(mis()).unwrap();
    assert!(!removal.removed);
    assert_eq!(main_state(&repo), before);
}

#[test]
fn a_listed_worktree_is_found_and_a_plain_folder_is_not() {
    let repo = repo_with_commit();
    assert_eq!(repo.store().mission_worktree(mis()).unwrap(), None);
    let path = worktree_path(&repo);
    std::fs::create_dir_all(&path).unwrap();
    assert_eq!(
        repo.store().mission_worktree(mis()).unwrap(),
        None,
        "a plain folder is no worktree"
    );
    std::fs::remove_dir(&path).unwrap();
    let added = repo.store().add_mission_worktree(mis()).unwrap();
    assert_eq!(
        repo.store().mission_worktree(mis()).unwrap(),
        Some(added.path)
    );
}

/// A mission with a commit of its own, merged into the base: its worktree is removed and
/// added again on the merged branch.
fn merged_mission_worktree() -> (Repo, PathBuf) {
    let repo = repo_with_commit();
    let added = repo.store().add_mission_worktree(mis()).unwrap();
    commit_in(&added.path, "work.txt");
    repo.store().remove_mission_worktree(mis()).unwrap();
    repo.git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "merge",
        "minifactory/MIS-0030",
    ]);
    let again = repo.store().add_mission_worktree(mis()).unwrap();
    (repo, again.path)
}

#[test]
fn a_merged_missions_worktree_with_an_untracked_file_is_removed() {
    let (repo, path) = merged_mission_worktree();
    std::fs::write(path.join("Cargo.lock"), "generated\n").unwrap();
    let removal = repo.store().remove_mission_worktree(mis()).unwrap();
    assert!(removal.removed);
    assert!(!path.exists());
    assert!(repo.ref_target(BRANCH).is_some());
}

#[test]
fn a_merged_missions_worktree_with_a_tracked_change_is_kept() {
    let (repo, path) = merged_mission_worktree();
    std::fs::write(path.join("Cargo.lock"), "generated\n").unwrap();
    std::fs::write(path.join("README.md"), "changed\n").unwrap();
    let err = repo.store().remove_mission_worktree(mis()).unwrap_err();
    assert!(matches!(err, StoreError::WorktreeDirty { .. }), "{err}");
    let text = err.to_string();
    assert!(
        text.contains("README.md") && !text.contains("Cargo.lock"),
        "{text}"
    );
    assert!(path.join("README.md").exists());
}

#[test]
fn a_merged_missions_worktree_with_a_staged_file_is_kept() {
    let (repo, path) = merged_mission_worktree();
    std::fs::write(path.join("staged.txt"), "new\n").unwrap();
    git(&path, &["add", "staged.txt"]);
    let err = repo.store().remove_mission_worktree(mis()).unwrap_err();
    assert!(matches!(err, StoreError::WorktreeDirty { .. }), "{err}");
    assert!(path.join("staged.txt").exists());
}

#[test]
fn an_unmerged_missions_worktree_with_an_untracked_file_is_still_kept() {
    let repo = repo_with_commit();
    let added = repo.store().add_mission_worktree(mis()).unwrap();
    commit_in(&added.path, "work.txt");
    std::fs::write(added.path.join("Cargo.lock"), "generated\n").unwrap();
    let err = repo.store().remove_mission_worktree(mis()).unwrap_err();
    assert!(matches!(err, StoreError::WorktreeDirty { .. }), "{err}");
    assert!(added.path.join("Cargo.lock").exists());
}

#[test]
fn a_fresh_worktree_at_the_bases_tip_with_a_draft_is_kept() {
    let repo = repo_with_commit();
    let added = repo.store().add_mission_worktree(mis()).unwrap();
    std::fs::write(added.path.join("draft.txt"), "wip\n").unwrap();
    let err = repo.store().remove_mission_worktree(mis()).unwrap_err();
    assert!(matches!(err, StoreError::WorktreeDirty { .. }), "{err}");
    assert!(added.path.join("draft.txt").exists());
}

/// Fix 1.1: a branch that never got a commit, behind a base that moved, was never merged.
#[test]
fn a_branch_with_no_commit_behind_a_moved_base_with_a_draft_is_kept() {
    let repo = repo_with_commit();
    let added = repo.store().add_mission_worktree(mis()).unwrap();
    commit_in(&repo.path, "other.txt");
    std::fs::write(added.path.join("draft.txt"), "wip\n").unwrap();
    let err = repo.store().remove_mission_worktree(mis()).unwrap_err();
    assert!(matches!(err, StoreError::WorktreeDirty { .. }), "{err}");
    assert!(added.path.join("draft.txt").exists());
}

/// A branch whose tip was merged, then moved on by a commit that was not merged, is
/// not merged: its untracked files stay.
#[test]
fn a_merged_branch_with_a_later_unmerged_commit_and_a_draft_is_kept() {
    let (repo, path) = merged_mission_worktree();
    commit_in(&path, "later.txt");
    std::fs::write(path.join("draft.txt"), "wip\n").unwrap();
    let err = repo.store().remove_mission_worktree(mis()).unwrap_err();
    assert!(matches!(err, StoreError::WorktreeDirty { .. }), "{err}");
    assert!(path.join("draft.txt").exists());
}

const BRANCH_31: &str = "refs/heads/minifactory/MIS-0031";

fn mission31() -> MissionId {
    MissionId::new(31)
}

fn write_and_commit(dir: &Path, name: &str, text: &str) {
    std::fs::write(dir.join(name), text).unwrap();
    git(dir, &["add", name]);
    git(dir, &["commit", "-q", "-m", name]);
}

/// A repository with one commit on its base and a mission branch with a commit of its
/// own, `work.txt`, whose worktree is removed.
fn repo_with_mission31() -> Repo {
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    let added = repo.store().add_mission_worktree(mission31()).unwrap();
    write_and_commit(&added.path, "work.txt", "work\n");
    repo.store().remove_mission_worktree(mission31()).unwrap();
    repo
}

fn base(repo: &Repo) -> String {
    repo.git(&["symbolic-ref", "--short", "HEAD"])
}

fn base_ref(repo: &Repo) -> String {
    format!("refs/heads/{}", base(repo))
}

fn detach(repo: &Repo) {
    repo.git(&["checkout", "-q", "--detach"]);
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
    let repo = repo_with_mission31();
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
        git(&bare, &["rev-parse", BRANCH_31]),
        repo.ref_target(BRANCH_31).unwrap()
    );
}

#[test]
fn a_branch_that_does_not_move_forward_is_refused_and_left_unchanged() {
    let (repo, bare) = with_authority();
    // The remote holds a branch of that name that the local one does not lead from.
    let tree = git(&bare, &["hash-object", "-t", "tree", "-w", "--stdin"]);
    let other = git(&bare, &["commit-tree", &tree, "-m", "another history"]);
    git(&bare, &["update-ref", BRANCH_31, &other]);
    let before = git(&bare, &["rev-parse", BRANCH_31]);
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
    assert_eq!(git(&bare, &["rev-parse", BRANCH_31]), before);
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
    assert!(!repo.store().branch_merged(mission31()).unwrap());
}

#[test]
fn a_branch_with_a_commit_the_base_lacks_is_not_merged() {
    let repo = repo_with_mission31();
    assert!(!repo.store().branch_merged(mission31()).unwrap());
}

#[test]
fn a_branch_with_no_commit_of_its_own_is_merged() {
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    repo.store().add_mission_worktree(mission31()).unwrap();
    repo.store().remove_mission_worktree(mission31()).unwrap();
    assert!(repo.store().branch_merged(mission31()).unwrap());
}

#[test]
fn on_a_detached_head_or_a_mission_branch_there_is_no_base_and_nothing_is_merged() {
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    repo.store().add_mission_worktree(mission31()).unwrap();
    repo.store().remove_mission_worktree(mission31()).unwrap();
    repo.git(&["checkout", "-q", "minifactory/MIS-0031"]);
    assert!(
        !repo.store().branch_merged(mission31()).unwrap(),
        "on its branch"
    );
    detach(&repo);
    assert!(
        !repo.store().branch_merged(mission31()).unwrap(),
        "detached"
    );
}

#[test]
fn an_unborn_base_is_not_merged_and_is_no_error() {
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    repo.store().add_mission_worktree(mission31()).unwrap();
    repo.store().remove_mission_worktree(mission31()).unwrap();
    // The mission's branch exists and HEAD names a branch with no commit.
    repo.git(&["checkout", "-q", "--orphan", "unborn"]);
    assert!(!repo.store().branch_merged(mission31()).unwrap());
}

#[test]
fn a_branch_is_merged_once_the_base_moved_to_include_it() {
    let repo = repo_with_mission31();
    let store = repo.store();
    assert!(
        !store.branch_merged(mission31()).unwrap(),
        "before the merge"
    );
    repo.git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "merge",
        "minifactory/MIS-0031",
    ]);
    assert!(store.branch_merged(mission31()).unwrap(), "after the merge");
}
