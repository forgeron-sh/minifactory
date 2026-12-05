# Report MIS-0257

## What was built

The store's local merge is gone: `merge.rs`, `prepare_merge`, `move_base`, `remove_merge_worktree`, `Prepared`, `PreparedMerge`, the `mod merge;` lines and the merge test file. `branch_merged`, `committed_text` and `is_tracked` were in `merge.rs` but the CLI still calls them (`mission.rs`, `orchestrate.rs`, `view/*`, `agents.rs`, `init.rs`), so they moved to `worktree.rs` with `commit_of` and `has_nothing_beyond` (used only by `branch_merged`). `untracked_files` was used only by the merge and was removed. `NAMED` and `Removal` stay: `remove_mission_worktree` uses them. The tests of `branch_merged`, `push_branch`, `remote_default_branch` and the fixture-commit test were not about the merge and moved to `tests/store/worktree.rs` with the helpers they need. The worktree test helper that merged through `prepare_merge` now runs `git merge --no-ff`.

One line outside the mission's touches: `crates/minifactory-cli/src/state.rs` re-exported `Prepared` and `PreparedMerge`, so the removal does not build without dropping them from that `pub use`.

Error variants only the merge produced (conflict, dirty base worktree) are public enum variants and were left, to keep the change small.

## Checklist

| Line | Evidence |
|---|---|
| No `prepare_merge`, `move_base`, `remove_merge_worktree`, `Prepared`, `PreparedMerge` | `grep -rn` over `crates/` finds none |
| No unused function left | `cargo check -p minifactory-store --all-targets` has no warning; clippy is left to CI |
| Tests removed listed | section below; `minifactory check mission` runs in CI |
| fmt and store tests | `cargo test -p minifactory-store`: 38 passed |

## Tests removed

- `a_clean_merge_makes_a_merge_commit_in_a_temporary_worktree`: the local merge it tests was removed, the server merges.
- `a_configuration_that_signs_with_a_failing_program_neither_blocks_nor_signs_the_merge`: the local merge it tests was removed, the server merges.
- `a_merge_that_could_fast_forward_still_makes_a_merge_commit`: the local merge it tests was removed, the server merges.
- `an_already_merged_branch_is_reported_and_nothing_is_made`: the local merge it tests was removed, the server merges.
- `a_conflict_returns_its_paths_keeps_the_worktree_and_leaves_the_base`: the local merge it tests was removed, the server merges.
- `a_detached_head_is_refused`: the local merge it tests was removed, the server merges.
- `a_base_that_is_a_mission_branch_is_refused`: the local merge it tests was removed, the server merges.
- `a_missing_mission_branch_is_refused`: the local merge it tests was removed, the server merges.
- `a_leftover_temporary_worktree_is_replaced`: the local merge it tests was removed, the server merges.
- `a_base_checked_out_nowhere_moves_by_compare_and_swap`: the local merge it tests was removed, the server merges.
- `the_base_move_runs_no_hook_of_the_repository`: the local merge it tests was removed, the server merges.
- `the_base_move_runs_no_reference_transaction_hook`: the local merge it tests was removed, the server merges.
- `the_fast_forward_runs_no_hook_of_the_repository`: the local merge it tests was removed, the server merges.
- `a_base_checked_out_nowhere_whose_tip_moved_is_refused`: the local merge it tests was removed, the server merges.
- `a_clean_worktree_is_fast_forwarded_and_its_files_follow`: the local merge it tests was removed, the server merges.
- `a_worktree_with_a_modified_file_is_refused_and_untouched`: the local merge it tests was removed, the server merges.
- `an_untracked_file_elsewhere_does_not_stop_the_move_and_stays`: the local merge it tests was removed, the server merges.
- `a_tracked_change_with_an_untracked_file_elsewhere_is_refused_naming_only_the_tracked_one`: the local merge it tests was removed, the server merges.
- `a_staged_change_is_refused`: the local merge it tests was removed, the server merges.
- `an_untracked_file_under_a_path_the_merge_adds_as_a_file_is_refused`: the local merge it tests was removed, the server merges.
- `an_untracked_file_where_the_merge_adds_a_folder_is_refused`: the local merge it tests was removed, the server merges.
- `an_untracked_file_the_merge_would_overwrite_is_refused_and_kept`: the local merge it tests was removed, the server merges.
- `an_ignored_file_does_not_block_the_move`: the local merge it tests was removed, the server merges.
- `a_moved_tip_with_the_base_checked_out_is_refused`: the local merge it tests was removed, the server merges.
- `a_remove_of_the_temporary_worktree_deletes_it_and_leaves_the_branch`: the local merge it tests was removed, the server merges.
- `a_store_opened_in_a_linked_worktree_merges_into_that_worktrees_branch`: the local merge it tests was removed, the server merges.
- `a_branch_is_merged_once_the_base_moved_to_include_it`: the local merge it tests was removed, the server merges.

## Dependencies

None.

## Decisions where the mission left room

Moved the non-merge functions and tests into `worktree.rs` instead of deleting them.
