# Fix brief 1: MIS-0070

Mission MIS-0070, reviewed commit `93e2cc7` (base `b440b52`), round 1 of 3.

Items in working order: 1.1 only. Everything not listed here is a note in `review.md` and is not to be touched in this round. Keep every existing assertion.

### Item 1.1: A branch that was never merged is not treated as merged

- **Blocks because:** the objective says "Once the mission branch is merged, removing its worktree ignores untracked files there"; before that, an untracked file keeps the worktree. `merged_into_main_base` (`crates/minifactory-store/src/worktree.rs`) answers "merged" for any branch that has no commit the base lacks and is not at the base's tip. A mission branch that never got a commit, while the base moved on (another mission merged), satisfies both. Its worktree is then removed with `--force`, and its untracked files are lost with no warning.
- **Evidence:** at `93e2cc7`, a scratch store test (not committed):
  ```
  let repo = repo_with_commit();
  let added = repo.store().add_mission_worktree(mis()).unwrap();
  commit_in(&repo.path, "other.txt");              // the base moves, the branch does not
  std::fs::write(added.path.join("draft.txt"), "wip\n").unwrap();
  repo.store().remove_mission_worktree(mis())      // Ok(Removal { removed: true, .. })
  ```
  `cargo test -p minifactory-store --test store zz_probe` fails with `removed silently: Ok(Removal { path: ".../worktrees/MIS-0030", removed: true })`. Old code refused it (`WorktreeDirty`). The coder's `a_fresh_worktree_at_the_bases_tip_with_a_draft_is_kept` covers only a branch still at the tip.
- **Actor:** the human or `run` removing (`minifactory worktree remove`) the worktree of a mission whose coder wrote files but did not commit, after another mission of the queue merged into the base. Normal use of a queue.
- **Expected:** `remove_mission_worktree` ignores untracked files only when the mission's branch tip was merged into the main worktree's base, that is, the base's history contains a merge of that tip. For every other branch (at the tip, behind the base with no commit, ahead of it, diverged), an untracked file keeps the worktree as before; a tracked change keeps it in every case.
- **Scope:** `crates/minifactory-store/src/worktree.rs`, `crates/minifactory-store/tests/store/worktree.rs`.
- **Proof of done:** tests first, failing at `93e2cc7`: (a) branch with no commit, base moved, untracked draft: refused with `WorktreeDirty`, file stays; (b) the same with the branch ahead of the base by an unmerged commit (already covered, keep it); (c) a really merged branch (the existing merged tests) still removes with an untracked `Cargo.lock` and still keeps for a tracked change. Commands: `cargo test -p minifactory-store --test store worktree`, then `cargo clippy --workspace --all-targets -- -D warnings`.
- **Non-goals:** the held wording and the title (see notes in `review.md`).
- **Suggestion:** ask for "a merge commit reachable from the base whose non-first parent is the branch tip" (`git rev-list --merges --parents HEAD`), which replaces both the "no commit ahead" and the "not at the tip" tests.
- **Depends on:** none.
