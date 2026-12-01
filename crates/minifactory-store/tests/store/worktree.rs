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
    let id = crate::drives::free_drive(&store);
    let folder = crate::drives::Folder::new();
    crate::drives::fill(&folder.path, &[("notes/a.md", b"a\n"), ("b.md", b"b\n")]);
    store
        .save_drive(id, &folder.path, crate::drives::HUMAN, None, "saved")
        .unwrap();
    let restored = added.path.join(".minifactory/drives/DRV-0001");
    store
        .restore_drive(id, &restored, crate::drives::HUMAN, true)
        .unwrap();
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
    match repo.store().prepare_merge(mis()).unwrap() {
        minifactory_store::Prepared::Ready(merge) => {
            repo.store().move_base(&merge).unwrap();
            repo.store().remove_merge_worktree(mis()).unwrap();
        }
        minifactory_store::Prepared::AlreadyMerged => panic!("expected a merge"),
    }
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
