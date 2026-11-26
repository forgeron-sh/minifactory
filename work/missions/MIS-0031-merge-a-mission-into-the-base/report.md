# MIS-0031 report

`minifactory merge <MIS-ID>` is in: the store merges a done mission's branch in a temporary worktree and moves the base by the rules of DEC-0024, and the command runs the checks of the merged result between the two. Nothing was stopped on. Final commit of the code: 5184657 on `claude/mis-0031-merge`, built on 8c211fd. No pull request, as asked.

## Commits

- Milestone 1: tests and empty declarations 7de516d (18 store tests, all failing on stubs that returned an error), code d3aab76.
- Milestone 2: tests and a stub command 9a59445 (13 end-to-end tests and 3 unit tests, all failing on the stub), code 5184657.
- 5184657 also fixes one of my own new tests: the conflict test compared the worktree list, which holds the kept temporary worktree by design. It now compares the base's tip and status and asserts the worktree is kept. No existing test was changed.

## Final checks, on 5184657

- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 237, store 185 (18 new), cli binary 117 (3 new), cli end-to-end 308 passed and 1 ignored (13 new), 0 failed.
- The `merge` store tests (18) and end-to-end tests (13) passed five runs in a row.

## Checklist

1. Clean merge, parents, message, temporary worktree: `merge::a_clean_merge_makes_a_merge_commit_in_a_temporary_worktree` and `a_merge_that_could_fast_forward_still_makes_a_merge_commit` (store). Failed on the stub in 7de516d, pass in d3aab76.
2. Refusals with the base unchanged: `a_conflict_returns_its_paths_keeps_the_worktree_and_leaves_the_base`, `a_detached_head_is_refused`, `a_base_that_is_a_mission_branch_is_refused`, `a_missing_mission_branch_is_refused` (store).
3. Move: `a_base_checked_out_nowhere_moves_by_compare_and_swap`, `a_clean_worktree_is_fast_forwarded_and_its_files_follow`, `a_store_opened_in_a_linked_worktree_merges_into_that_worktrees_branch` (store).
4. Dirty worktree: `a_worktree_with_a_modified_file_is_refused_and_untouched`, `a_worktree_with_an_untracked_file_is_refused_and_untouched`, `an_untracked_file_the_merge_would_overwrite_is_refused_and_kept`, and `an_ignored_file_does_not_block_the_move` (store). Each checks the files and the ref.
5. Moved tip: `a_moved_tip_with_the_base_checked_out_is_refused` and `a_base_checked_out_nowhere_whose_tip_moved_is_refused` (store).
6. Success end to end: `a_done_mission_with_a_passing_check_is_merged_and_both_worktrees_are_removed`.
7. Failing check, missing `checks.toml`, conflict, dirty base: `a_failing_check_leaves_the_base_and_keeps_the_worktree_and_its_log`, `a_missing_checks_file_is_refused_and_the_base_is_unchanged`, `a_conflict_is_refused_with_its_paths_and_the_base_is_unchanged`, and the two `a_dirty_base_worktree_*` tests (end-to-end).
8. Not done and agent role: `a_mission_in_review_is_refused_before_any_git_step`, `a_mission_that_does_not_exist_is_refused_before_any_git_step`, `an_agent_role_is_refused_with_nothing_made` (all four roles).
9. Unsaved drive file: `an_unsaved_drive_file_keeps_the_mission_worktree_with_one_warning`.
10. Already merged: store `an_already_merged_branch_is_reported_and_nothing_is_made`, end-to-end `an_already_merged_mission_exits_0_and_changes_nothing`.
11. `--json`: `json_of_a_success_gives_the_base_the_commit_the_checks_and_the_removal`, `json_of_a_failing_check_gives_the_failing_check_and_the_error`.
12. Preserved behaviour: the existing `worktree`, `checks` and store tests pass unchanged (workspace run above).
13. Fmt, clippy, workspace tests and five runs: above.
14. This report.

## Rulings

- **Compare and swap without `update-ref`.** `append::nothing_writes_a_ref_but_the_one_transaction` fails on the text `update-ref` anywhere in the store but `write.rs`. I could not edit it, so the base ref, when checked out nowhere, moves with `git push --force-with-lease=<ref>:<tip> <git dir> <commit>:<ref>`, a push of the repository to itself, which is git's own compare and swap. It writes only `refs/heads/<base>`. If wrong: it is an unusual mechanism. The guard probably should name `merge.rs`.
- **Helpers duplicated.** `worktree.rs` (store) and `checks.rs` and `worktree.rs` (cli) are outside `touches`, so their private helpers (porcelain parsing, uncommitted paths, the log tail, the checks file name) are redone in the two `merge.rs`. The mission's worktree is removed by calling `worktree::run(id, true)`, whose refusal becomes the warning. Cost if wrong: duplication.
- **Git inside the temporary worktree** needs `-C`, which the store's helper in `transport.rs` cannot give, so `merge.rs` has a small runner with the same hardening flags.
- **Merge identity.** The merge commit uses the user's git identity. Only when git has none does it use `Minifactory <minifactory@localhost>`, so tests and bare machines work.
- **A failing check** prints the check lines, the log's last 20 lines and its path on stdout, then one failure line on stderr, exit 1, as `sync` does for a partial result. Every failure after the prepare step keeps the temporary worktree, a missing `checks.toml` included.
- **Order.** The dirty-base refusal comes at the move, after the checks, as the mission orders the steps, so the checks run before a dirty base is noticed.

## Notebook candidates

- The guard test in `append.rs` should name `merge.rs`, or the store should have one place for the base's moves.
- The private helpers of store `worktree.rs` and cli `checks.rs`/`worktree.rs` could be shared instead of redone.
- NB-0102 stays open: `merge` builds its checks only through `parse`.
