# MIS-0031 milestone 1 contract (store merge and move)

Rulings
- R1: `worktree.rs` is outside `touches`, so its private helpers (main root, porcelain parse, uncommitted) are re-done in `merge.rs`. Cost if wrong: duplication; a notebook candidate, not a stop (the base worktree is found through `git worktree list --porcelain`).
- R2: git in a temporary worktree needs `-C <dir>`; the store helper fixes `--git-dir`, so `merge.rs` has its own small runner with the same hardening flags. Cost: duplication.
- R3: merge commit identity is the user's; only when git has none, `Minifactory <minifactory@localhost>`.
- R4: the base is the branch of the store's own worktree (`git --git-dir <its gitdir> symbolic-ref HEAD`).
- R5: variants are new `StoreError` variants: MergeDetached, MergeOntoMissionBranch, MissionBranchMissing, MergeConflict, BaseDirty, BaseMoved.

| Requirement | Variants | Test (tests/store/merge.rs) |
|---|---|---|
| clean merge: merge commit, parents tip + branch, message `Merge MIS-NNNN into <base>`, in temp worktree at `.minifactory/worktrees/merge-MIS-NNNN/`, returns commit, tip, path | parents, message, path, tip, commit, base ref unchanged | `a_clean_merge_makes_a_merge_commit_in_a_temporary_worktree` |
| refused on detached HEAD | detached | `a_detached_head_is_refused` |
| refused when base is a `minifactory/` branch | base = minifactory/MIS-0099 | `a_base_that_is_a_mission_branch_is_refused` |
| refused when `minifactory/MIS-NNNN` missing | missing | `a_missing_mission_branch_is_refused` |
| already ancestor: "already merged", nothing done | ancestor, no temp worktree made | `an_already_merged_branch_is_reported_and_nothing_is_made` |
| conflict: abort, keep temp worktree, return paths, base unchanged | two conflicting paths, merge state aborted | `a_conflict_returns_its_paths_keeps_the_worktree_and_leaves_the_base` |
| leftover temp worktree removed and replaced | leftover with a stray file | `a_leftover_temporary_worktree_is_replaced` |
| move, base checked out nowhere: compare and swap | moves when tip matches | `a_base_checked_out_nowhere_moves_by_compare_and_swap` |
| move, base checked out nowhere, tip moved: refused | moved tip, ref unchanged | `a_base_checked_out_nowhere_whose_tip_moved_is_refused` |
| move in clean worktree: ff, files follow | files and HEAD | `a_clean_worktree_is_fast_forwarded_and_its_files_follow` |
| dirty worktree refused, untouched: modified file | modified tracked file | `a_worktree_with_a_modified_file_is_refused_and_untouched` |
| dirty worktree: untracked file | untracked file | `a_worktree_with_an_untracked_file_is_refused_and_untouched` |
| ignored files do not block | ignored file present | `an_ignored_file_does_not_block_the_move` |
| tip moved while checked out: refused, nothing changed, names tip and commit | worktree variant | `a_moved_tip_with_the_base_checked_out_is_refused` |
| refusal names worktree, paths, commit / moved tip | in the two tests above | assertions on text |
| exhaustive arms in cli files | six files | `cargo check` |
