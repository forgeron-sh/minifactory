//! MIS-0031 milestone 1: merging a mission's branch into the base in a temporary
//! worktree, and moving the base (DEC-0022, DEC-0024).

use std::path::{Path, PathBuf};

use minifactory_model::MissionId;
use minifactory_store::{Prepared, PreparedMerge, Store, StoreError};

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

fn temp_path(repo: &Repo) -> PathBuf {
    repo.path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees/merge-MIS-0031")
}

fn same(left: &Path, right: &Path) -> bool {
    left.canonicalize().unwrap() == right.canonicalize().unwrap()
}

fn ready(prepared: Prepared) -> PreparedMerge {
    match prepared {
        Prepared::Ready(merge) => merge,
        Prepared::AlreadyMerged => panic!("expected a merge, got already merged"),
    }
}

/// Leaves the base checked out nowhere: the main worktree goes to a detached HEAD.
fn detach(repo: &Repo) {
    repo.git(&["checkout", "-q", "--detach"]);
}

#[test]
fn a_clean_merge_makes_a_merge_commit_in_a_temporary_worktree() {
    let repo = repo_with_mission();
    let tip = repo.git(&["rev-parse", "HEAD"]);
    let branch = repo.ref_target(BRANCH).unwrap();
    // The base moves on too, so the merge is not a fast-forward.
    write_and_commit(&repo.path, "later.txt", "later\n");
    let tip_later = repo.git(&["rev-parse", "HEAD"]);
    assert_ne!(tip, tip_later);
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    assert_eq!(merge.base, base(&repo));
    assert_eq!(merge.tip.to_string(), tip_later);
    assert!(same(&merge.path, &temp_path(&repo)), "{:?}", merge.path);
    let commit = merge.commit.to_string();
    assert_eq!(
        repo.git(&["rev-list", "--parents", "-n", "1", &commit]),
        format!("{commit} {tip_later} {branch}"),
        "the parents are the base's tip, then the mission's branch"
    );
    assert_eq!(
        repo.git(&["log", "-1", "--format=%s", &commit]),
        format!("Merge MIS-0031 into {}", base(&repo))
    );
    assert_eq!(git(&merge.path, &["rev-parse", "HEAD"]), commit);
    assert!(merge.path.join("work.txt").is_file());
    assert!(merge.path.join("later.txt").is_file());
    assert_eq!(
        repo.git(&["rev-parse", &base_ref(&repo)]),
        tip_later,
        "preparing does not move the base"
    );
}

/// The merge commit is the store's, not a person's act: a configuration that signs with a
/// program that fails must neither fail it nor sign it (NB-0132). The configuration is
/// set in the repository's own file, because the store runs git in this process's
/// environment and a test cannot change that without `unsafe`; `-c` outranks every file
/// scope alike.
#[test]
fn a_configuration_that_signs_with_a_failing_program_neither_blocks_nor_signs_the_merge() {
    let repo = repo_with_mission();
    write_and_commit(&repo.path, "later.txt", "later\n");
    repo.git(&["config", "commit.gpgsign", "true"]);
    repo.git(&["config", "gpg.program", "false"]);
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    let raw = repo.git(&["cat-file", "commit", &merge.commit.to_string()]);
    assert!(!raw.contains("gpgsig"), "the merge commit is signed: {raw}");
    assert_eq!(
        repo.git(&[
            "rev-list",
            "--parents",
            "-n",
            "1",
            &merge.commit.to_string()
        ])
        .split(' ')
        .count(),
        3,
        "a merge commit with two parents"
    );
}

#[test]
fn a_merge_that_could_fast_forward_still_makes_a_merge_commit() {
    let repo = repo_with_mission();
    let tip = repo.git(&["rev-parse", "HEAD"]);
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    let parents = repo.git(&[
        "rev-list",
        "--parents",
        "-n",
        "1",
        &merge.commit.to_string(),
    ]);
    assert_eq!(parents.split(' ').count(), 3, "{parents}");
    assert!(parents.contains(&tip));
}

#[test]
fn an_already_merged_branch_is_reported_and_nothing_is_made() {
    let repo = repo_with_mission();
    repo.git(&["merge", "-q", "--no-edit", BRANCH]);
    let tip = repo.git(&["rev-parse", "HEAD"]);
    let prepared = repo.store().prepare_merge(mission()).unwrap();
    assert_eq!(prepared, Prepared::AlreadyMerged);
    assert!(!temp_path(&repo).exists());
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), tip);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn a_conflict_returns_its_paths_keeps_the_worktree_and_leaves_the_base() {
    let repo = repo_with_mission();
    let added = repo.store().add_mission_worktree(mission()).unwrap();
    write_and_commit(&added.path, "README.md", "from the mission\n");
    write_and_commit(&added.path, "other.txt", "mission\n");
    repo.store().remove_mission_worktree(mission()).unwrap();
    write_and_commit(&repo.path, "README.md", "from the base\n");
    write_and_commit(&repo.path, "other.txt", "base\n");
    let tip = repo.git(&["rev-parse", "HEAD"]);
    let err = repo.store().prepare_merge(mission()).unwrap_err();
    let StoreError::MergeConflict {
        path,
        paths,
        base,
        tip: conflict_tip,
    } = &err
    else {
        panic!("expected a conflict: {err}");
    };
    // The base commit the merge was tried on, for the merge round's item (DEC-0042).
    assert_eq!(*base, self::base(&repo));
    assert_eq!(conflict_tip.to_string(), tip);
    assert!(same(path, &temp_path(&repo)));
    let mut paths = paths.clone();
    paths.sort();
    assert_eq!(paths, ["README.md", "other.txt"]);
    let text = err.to_string();
    assert!(
        text.contains("README.md") && text.contains("other.txt"),
        "{text}"
    );
    assert!(temp_path(&repo).is_dir(), "the worktree is kept");
    assert_eq!(
        git(&temp_path(&repo), &["status", "--porcelain"]),
        "",
        "the merge was aborted"
    );
    assert_eq!(repo.git(&["rev-parse", &base_ref(&repo)]), tip);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn a_detached_head_is_refused() {
    let repo = repo_with_mission();
    detach(&repo);
    let err = repo.store().prepare_merge(mission()).unwrap_err();
    assert!(matches!(err, StoreError::MergeDetached), "{err}");
    assert!(!temp_path(&repo).exists());
}

#[test]
fn a_base_that_is_a_mission_branch_is_refused() {
    let repo = repo_with_mission();
    repo.git(&["checkout", "-q", "-b", "minifactory/MIS-0099"]);
    let tip = repo.git(&["rev-parse", "HEAD"]);
    let err = repo.store().prepare_merge(mission()).unwrap_err();
    assert!(
        matches!(&err, StoreError::MergeOntoMissionBranch { branch } if branch == "minifactory/MIS-0099"),
        "{err}"
    );
    assert!(!temp_path(&repo).exists());
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), tip);
}

#[test]
fn a_missing_mission_branch_is_refused() {
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    let tip = repo.git(&["rev-parse", "HEAD"]);
    let err = repo.store().prepare_merge(mission()).unwrap_err();
    assert!(
        matches!(&err, StoreError::MissionBranchMissing { branch } if branch == "minifactory/MIS-0031"),
        "{err}"
    );
    assert!(!temp_path(&repo).exists());
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), tip);
}

#[test]
fn a_leftover_temporary_worktree_is_replaced() {
    let repo = repo_with_mission();
    let first = ready(repo.store().prepare_merge(mission()).unwrap());
    std::fs::write(first.path.join("stray.txt"), "left\n").unwrap();
    let second = ready(repo.store().prepare_merge(mission()).unwrap());
    assert!(same(&second.path, &first.path));
    assert!(!second.path.join("stray.txt").exists());
    assert_eq!(
        git(&second.path, &["rev-parse", "HEAD"]),
        second.commit.to_string()
    );
    let listing = repo.git(&["worktree", "list", "--porcelain"]);
    assert_eq!(listing.matches("merge-MIS-0031").count(), 1, "{listing}");
}

/// Prepares a merge, then leaves the base checked out nowhere, as a human who switched
/// away in the meantime would.
fn prepared_then_detached(repo: &Repo) -> PreparedMerge {
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    detach(repo);
    merge
}

#[test]
fn a_base_checked_out_nowhere_moves_by_compare_and_swap() {
    let repo = repo_with_mission();
    let merge = prepared_then_detached(&repo);
    repo.store().move_base(&merge).unwrap();
    assert_eq!(
        repo.git(&["rev-parse", &format!("refs/heads/{}", merge.base)]),
        merge.commit.to_string()
    );
}

/// A hook of the repository at `repo` that leaves a trace in `<git dir>/<name>.ran` and
/// fails, as a receive-side or merge hook with a side effect would.
fn failing_hook(repo: &Repo, hook: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let hooks = repo.path.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let trace = repo.path.join(".git").join(format!("{hook}.ran"));
    let script = hooks.join(hook);
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\ncat >/dev/null\necho ran >> '{}'\necho refused by a test >&2\nexit 1\n",
            trace.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    trace
}

#[test]
fn the_base_move_runs_no_hook_of_the_repository() {
    let repo = repo_with_mission();
    let merge = prepared_then_detached(&repo);
    let traces: Vec<PathBuf> = ["pre-receive", "update", "post-receive", "post-update"]
        .iter()
        .map(|hook| failing_hook(&repo, hook))
        .collect();
    repo.store().move_base(&merge).unwrap();
    assert_eq!(
        repo.git(&["rev-parse", &format!("refs/heads/{}", merge.base)]),
        merge.commit.to_string()
    );
    for trace in traces {
        assert!(!trace.exists(), "{} ran", trace.display());
    }
}

#[test]
fn the_base_move_runs_no_reference_transaction_hook() {
    let repo = repo_with_mission();
    let merge = prepared_then_detached(&repo);
    // `git update-ref` runs this hook unless the store's isolation turns hooks off.
    let trace = failing_hook(&repo, "reference-transaction");
    repo.store().move_base(&merge).unwrap();
    assert_eq!(
        repo.git(&["rev-parse", &format!("refs/heads/{}", merge.base)]),
        merge.commit.to_string()
    );
    assert!(!trace.exists(), "{} ran", trace.display());
}

#[test]
fn the_fast_forward_runs_no_hook_of_the_repository() {
    let repo = repo_with_mission();
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    let traces: Vec<PathBuf> = ["post-merge", "pre-merge-commit", "reference-transaction"]
        .iter()
        .map(|hook| failing_hook(&repo, hook))
        .collect();
    repo.store().move_base(&merge).unwrap();
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), merge.commit.to_string());
    for trace in traces {
        assert!(!trace.exists(), "{} ran", trace.display());
    }
}

#[test]
fn a_base_checked_out_nowhere_whose_tip_moved_is_refused() {
    let repo = repo_with_mission();
    let merge = prepared_then_detached(&repo);
    let name = format!("refs/heads/{}", merge.base);
    // Another process moves the base after the merge was made.
    let moved = repo.git(&[
        "commit-tree",
        "-p",
        &merge.tip.to_string(),
        "-m",
        "moved",
        "HEAD^{tree}",
    ]);
    repo.git(&["update-ref", &name, &moved]);
    // Hooks that would fail a write must not change the answer: the refusal is the
    // compare-and-swap's, not a hook's.
    let traces: Vec<PathBuf> = ["pre-receive", "reference-transaction"]
        .iter()
        .map(|hook| failing_hook(&repo, hook))
        .collect();
    let err = repo.store().move_base(&merge).unwrap_err();
    assert!(matches!(err, StoreError::BaseMoved { .. }), "{err}");
    for trace in traces {
        assert!(!trace.exists(), "{} ran", trace.display());
    }
    let text = err.to_string();
    assert!(
        text.contains(&moved) && text.contains(&merge.commit.to_string()),
        "{text}"
    );
    assert_eq!(
        repo.git(&["rev-parse", &name]),
        moved,
        "the ref is as it was"
    );
}

#[test]
fn a_clean_worktree_is_fast_forwarded_and_its_files_follow() {
    let repo = repo_with_mission();
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    assert!(!repo.path.join("work.txt").exists());
    repo.store().move_base(&merge).unwrap();
    let commit = merge.commit.to_string();
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), commit);
    assert_eq!(repo.git(&["rev-parse", &base_ref(&repo)]), commit);
    assert_eq!(
        std::fs::read(repo.path.join("work.txt")).unwrap(),
        b"work\n"
    );
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn a_worktree_with_a_modified_file_is_refused_and_untouched() {
    let repo = repo_with_mission();
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    std::fs::write(repo.path.join("README.md"), "my edit\n").unwrap();
    let err = repo.store().move_base(&merge).unwrap_err();
    assert!(matches!(err, StoreError::BaseDirty { .. }), "{err}");
    let text = err.to_string();
    assert!(
        text.contains("README.md") && text.contains(&merge.commit.to_string()),
        "{text}"
    );
    assert!(
        text.contains(repo.path.file_name().unwrap().to_str().unwrap()),
        "{text}"
    );
    assert_eq!(
        std::fs::read(repo.path.join("README.md")).unwrap(),
        b"my edit\n"
    );
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), merge.tip.to_string());
    assert_eq!(
        repo.git(&["rev-parse", &base_ref(&repo)]),
        merge.tip.to_string()
    );
    assert!(!repo.path.join("work.txt").exists());
}

#[test]
fn an_untracked_file_elsewhere_does_not_stop_the_move_and_stays() {
    let repo = repo_with_mission();
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    std::fs::write(repo.path.join("notes.txt"), "mine\n").unwrap();
    std::fs::create_dir(repo.path.join("plans")).unwrap();
    std::fs::write(repo.path.join("plans/p1.toml"), "plan\n").unwrap();
    repo.store().move_base(&merge).unwrap();
    assert_eq!(
        repo.git(&["rev-parse", &base_ref(&repo)]),
        merge.commit.to_string()
    );
    assert_eq!(
        std::fs::read(repo.path.join("notes.txt")).unwrap(),
        b"mine\n"
    );
    assert_eq!(
        std::fs::read(repo.path.join("plans/p1.toml")).unwrap(),
        b"plan\n"
    );
    assert_eq!(
        std::fs::read(repo.path.join("work.txt")).unwrap(),
        b"work\n"
    );
}

#[test]
fn a_tracked_change_with_an_untracked_file_elsewhere_is_refused_naming_only_the_tracked_one() {
    let repo = repo_with_mission();
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    std::fs::write(repo.path.join("notes.txt"), "mine\n").unwrap();
    std::fs::write(repo.path.join("README.md"), "my edit\n").unwrap();
    let err = repo.store().move_base(&merge).unwrap_err();
    assert!(matches!(err, StoreError::BaseDirty { .. }), "{err}");
    let text = err.to_string();
    assert!(
        text.contains("README.md") && !text.contains("notes.txt"),
        "{text}"
    );
    assert_eq!(
        repo.git(&["rev-parse", &base_ref(&repo)]),
        merge.tip.to_string()
    );
}

#[test]
fn a_staged_change_is_refused() {
    let repo = repo_with_mission();
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    std::fs::write(repo.path.join("staged.txt"), "new\n").unwrap();
    repo.git(&["add", "staged.txt"]);
    let err = repo.store().move_base(&merge).unwrap_err();
    assert!(matches!(err, StoreError::BaseDirty { .. }), "{err}");
    assert!(err.to_string().contains("staged.txt"), "{err}");
}

#[test]
fn an_untracked_file_under_a_path_the_merge_adds_as_a_file_is_refused() {
    // The branch adds `dir`, a file; the base has an untracked folder `dir`.
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    let added = repo.store().add_mission_worktree(mission()).unwrap();
    write_and_commit(&added.path, "dir", "a file\n");
    repo.store().remove_mission_worktree(mission()).unwrap();
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    std::fs::create_dir(repo.path.join("dir")).unwrap();
    std::fs::write(repo.path.join("dir/mine.txt"), "mine\n").unwrap();
    let err = repo.store().move_base(&merge).unwrap_err();
    assert!(matches!(err, StoreError::BaseDirty { .. }), "{err}");
    assert!(err.to_string().contains("dir/mine.txt"), "{err}");
    assert_eq!(
        std::fs::read(repo.path.join("dir/mine.txt")).unwrap(),
        b"mine\n"
    );
}

#[test]
fn an_untracked_file_where_the_merge_adds_a_folder_is_refused() {
    // The branch adds `dir/inner.txt`; the base has an untracked file `dir`.
    let repo = Repo::new();
    write_and_commit(&repo.path, "README.md", "code\n");
    let added = repo.store().add_mission_worktree(mission()).unwrap();
    std::fs::create_dir(added.path.join("dir")).unwrap();
    write_and_commit(&added.path, "dir/inner.txt", "inner\n");
    repo.store().remove_mission_worktree(mission()).unwrap();
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    std::fs::write(repo.path.join("dir"), "mine\n").unwrap();
    let err = repo.store().move_base(&merge).unwrap_err();
    assert!(matches!(err, StoreError::BaseDirty { .. }), "{err}");
    assert!(err.to_string().contains("dir"), "{err}");
    assert_eq!(std::fs::read(repo.path.join("dir")).unwrap(), b"mine\n");
}

#[test]
fn an_untracked_file_the_merge_would_overwrite_is_refused_and_kept() {
    let repo = repo_with_mission();
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    std::fs::write(repo.path.join("work.txt"), "mine, not the mission's\n").unwrap();
    let err = repo.store().move_base(&merge).unwrap_err();
    assert!(matches!(err, StoreError::BaseDirty { .. }), "{err}");
    assert!(err.to_string().contains("work.txt"), "{err}");
    assert_eq!(
        std::fs::read(repo.path.join("work.txt")).unwrap(),
        b"mine, not the mission's\n"
    );
}

#[test]
fn an_ignored_file_does_not_block_the_move() {
    let repo = repo_with_mission();
    write_and_commit(&repo.path, ".gitignore", "*.log\n");
    // The ignore file is a commit on the base after the mission branch was made, so the
    // merge is prepared after it.
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    std::fs::write(repo.path.join("build.log"), "noise\n").unwrap();
    repo.store().move_base(&merge).unwrap();
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), merge.commit.to_string());
    assert_eq!(
        std::fs::read(repo.path.join("build.log")).unwrap(),
        b"noise\n"
    );
}

#[test]
fn a_moved_tip_with_the_base_checked_out_is_refused() {
    let repo = repo_with_mission();
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    write_and_commit(&repo.path, "later.txt", "later\n");
    let moved = repo.git(&["rev-parse", "HEAD"]);
    let err = repo.store().move_base(&merge).unwrap_err();
    assert!(matches!(err, StoreError::BaseMoved { .. }), "{err}");
    let text = err.to_string();
    assert!(
        text.contains(&moved) && text.contains(&merge.commit.to_string()),
        "{text}"
    );
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), moved);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert!(!repo.path.join("work.txt").exists());
}

#[test]
fn a_remove_of_the_temporary_worktree_deletes_it_and_leaves_the_branch() {
    let repo = repo_with_mission();
    let merge = ready(repo.store().prepare_merge(mission()).unwrap());
    // Check logs and other ignored output do not stop the removal.
    std::fs::create_dir_all(merge.path.join(".minifactory/checks")).unwrap();
    std::fs::write(merge.path.join(".minifactory/checks/x.log"), "log\n").unwrap();
    let removal = repo.store().remove_merge_worktree(mission()).unwrap();
    assert!(removal.removed);
    assert!(!merge.path.exists());
    assert!(repo.ref_target(BRANCH).is_some());
    let again = repo.store().remove_merge_worktree(mission()).unwrap();
    assert!(!again.removed);
}

#[test]
fn a_store_opened_in_a_linked_worktree_merges_into_that_worktrees_branch() {
    let repo = repo_with_mission();
    let linked = repo.path.parent().unwrap().join("linked");
    repo.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "side",
        linked.to_str().unwrap(),
    ]);
    let inside = Store::discover(&linked).unwrap();
    let merge = ready(inside.prepare_merge(mission()).unwrap());
    assert_eq!(merge.base, "side");
    assert!(same(&merge.path, &temp_path(&repo)), "under the main root");
    inside.move_base(&merge).unwrap();
    assert_eq!(
        git(&linked, &["rev-parse", "HEAD"]),
        merge.commit.to_string()
    );
    assert!(linked.join("work.txt").is_file());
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
    let merge = ready(store.prepare_merge(mission()).unwrap());
    assert!(!store.branch_merged(mission()).unwrap(), "before the move");
    store.move_base(&merge).unwrap();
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
    detach(&repo);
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
