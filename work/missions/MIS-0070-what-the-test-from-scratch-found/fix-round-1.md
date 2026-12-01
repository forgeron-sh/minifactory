# Fix round 1: MIS-0070

Reviewed head `93e2cc7`, fix brief 1, one item.

## Item 1.1: a branch that was never merged is not treated as merged

**What was wrong.** `merged_into_main_base` answered "merged" for any branch with no commit the base lacks and not at the base's tip. A mission branch with no commit of its own, behind a base another mission had moved, qualified. Its worktree was removed with `--force` and its untracked files were lost.

**What changed.** `crates/minifactory-store/src/worktree.rs`: a branch is merged only when the main worktree's branch holds a merge commit whose non-first parent is the branch's tip (`git rev-list --merges --parents HEAD`). This replaces both the "no commit ahead" and the "not at the tip" tests. A branch that does not exist is not merged.

**Tests** (`crates/minifactory-store/tests/store/worktree.rs`, commit before the fix):
- `a_branch_with_no_commit_behind_a_moved_base_with_a_draft_is_kept`: fails at `93e2cc7` (the draft was removed with `Ok(removed: true)`), passes now.
- `a_merged_branch_with_a_later_unmerged_commit_and_a_draft_is_kept`: passes at `93e2cc7` as well. It guards the new rule, since a merged branch that moved on is not merged.
- Kept: the branch ahead with an unmerged commit, and the branch at the tip with a draft. A really merged branch still removes with an untracked `Cargo.lock` and keeps for a tracked or staged change.

**Siblings checked:** at the tip, behind with no commit, ahead, diverged by merged-then-moved, merged. **Side effects:** the only caller of the rule is `remove_mission_worktree`, used by `worktree remove` and the merge. The CLI merge tests (`merge`, `worktree`, `orchestrate`: 120 tests) pass, so the post-merge removal still works. A merge made by hand with `--ff` leaves no merge commit, so its branch counts as unmerged. Minifactory merges are never fast-forwards.

**Commands.** `cargo test -p minifactory-store`: 305 + 1 + 2 pass. `cargo test -p minifactory-cli --test cli -- merge worktree orchestrate`: 120 pass. `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt`: clean.

**Commits since `93e2cc7`:** the merge of the review branch (`87e2105`), the tests commit, the fix commit.

**Not done:** NB-0221 stays a note.

## Notebook candidates

None.
