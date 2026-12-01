# Review 2: MIS-0070

**Reviewed head:** `6155b8e` (fix round 1 on `claude/mis-0070-coder`, merged here). **Verdict: valid.** No blocking finding, no chores.

## Item 1.1: fixed

The rule is now "the base holds a merge commit whose non-first parent is the branch tip" (`worktree.rs`, `merged_into_main_base`). My review-1 reproduction (worktree added, base gets a commit, untracked `draft.txt`, remove) is now the committed test `a_branch_with_no_commit_behind_a_moved_base_with_a_draft_is_kept`: it passes, the file stays, `WorktreeDirty`. It failed at `93e2cc7` (my probe returned `Ok(removed: true)`). The extra test `a_merged_branch_with_a_later_unmerged_commit_and_a_draft_is_kept` passes; the coder notes it passed at `93e2cc7` too (a guard of the new rule). The merged cases (untracked `Cargo.lock` removed, tracked and staged changes kept) and the CLI merge tests still pass.

## Checks at `6155b8e`

- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: cli unit 433, cli integration 640 (1 ignored), model 304, store 305, others 3; all pass.
- Commits since `93e2cc7`: `87e2105` (review 1), `aea9a66` (tests), `d269e49` (fix), `6155b8e` (round report). Code changes are only `worktree.rs` and its test file, inside item 1.1's scope. No assertion weakened or removed; tests committed before the fix.

## Notes (not blocking)

- The rule scans `git rev-list --merges --parents HEAD` for each removal, which grows with history. Cheap now; a note only.
- A branch merged by hand with `--ff` has no merge commit and counts as unmerged, so its untracked files keep the worktree. The safe direction; Minifactory merges are never fast-forwards.
- NB-0221 remains unreproduced (review 1, plus TERM=xterm-256color at 206x50 with `--timeout 1800`); the `--step` first sequence is untried. NB-0222 and NB-0223 stand.

## Notebook candidates

None new. Open candidates from review 1: NB-0222 (NB-0221 unreproduced, `Screen` erase miscounts if anything else writes between drawings) and NB-0223 (a failure carries one fix, so the held `→` line has both commands).

## Notebook upkeep

NB-0218, NB-0219, NB-0220: propose `fixed` (commits `b6d5da3`, `93e2cc7`, `d269e49`). NB-0221: stays `open`.
