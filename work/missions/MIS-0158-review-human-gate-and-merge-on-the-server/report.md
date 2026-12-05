# MIS-0158 report

## What was built

A mission that is `done` and has a change is now merged by the server. `merge_flow::merge_for` (in `crates/minifactory-server/src/merge_flow.rs`) reads the runs at the change's head through `CodeBackend::runs`, and merges by squash with `CodeBackend::merge` only when every gating run passed at that head. It then writes the new mission event `Merged`, so a done mission with a change is never merged twice. A change the host calls conflicting opens a merge round through the existing `Declaration::Conflict` (DEC-0042), with the host's base as the base the merge was tried on; the host does not say which paths conflict, so the list is empty. A change the host has not worked out yet waits. `merge_flow::watch` runs this at each write the project announces and, when the server polls, at each poll tick, because a run turning green is no write of this project.

The model gained three things. `Mission.human_gate` (written once at creation, read back as false from older snapshots) says that a human approves before the merge; the plan file takes `human_gate` and nothing else sets it, since gate policies are MIS-0128 and MIS-0181. A valid verdict then moves a mission in `review` to `human` instead of `done`, and `HumanApproved` moves it to `done`, which the server merges. A `not valid` verdict written by the human at `human` is the request for changes: it opens the next fix round like the reviewer's does, or sends the mission to `problem` after the last round. `MissionEvent::Merged` is valid only in `done` and leaves it there; only the server's token may write it, like the checks events.

The reviewer's instructions (4.0.0) say it is started only on a mission in `in review`, runs no build, no test and no `minifactory checks`, and takes its evidence from a test it reads or the host's log. The orchestrator already gave `checks` and `human` to no agent (`turn` in `run.rs`), so the reviewer starts on `review` only.

## Differences from the mission text

- Files outside the listed touches, now listed: `crates/minifactory-model/src/stored.rs` (the new event is not a human gate), `crates/minifactory-cli/src/plan.rs` (`human_gate` in a plan file), `crates/minifactory-cli/src/instructions.rs` (its tests follow the instructions version), `crates/minifactory-cli/src/view/ticket.rs` (one Activity sentence, the match is exhaustive) and `instructions/**` (version and changelog).
- The human's approve and request-changes need no new route: a human token already writes `HumanApproved` and a `not valid` declaration as a group, and the server tests do exactly that.
- Merge rounds are exhausted after `MAX_MERGE_ROUNDS`: the model refuses `Conflicted`, the server says it once per pass on stderr and leaves the mission done and unmerged for a human. The server cannot hold the mission, since a hold is the human's alone.
- If the host merges and the write of `Merged` then fails, the next pass asks the host to merge again and the host refuses; the mission stays done and the error is said on stderr. Nothing is merged twice.

## Code removed

After PR 147 removed `merge.rs`, `Command::Merge` and the orchestrator, this mission removes what was left of DEC-0093's local merge: `Step::Merge` of `next_step` (a done mission now stops with "the server merges the change"), and in `minifactory-store` `prepare_merge`, `move_base`, `remove_merge_worktree`, `Prepared`, `PreparedMerge` with their helpers and about 40 tests. `branch_merged`, `committed_text` and `is_tracked` stay: other commands read them.

## Checklist

- The reviewer starts only on a mission in `in review`, and its instructions say it runs no build or test: `run/tests.rs`, `the_turn_is_read_from_the_state_and_the_round` (checks and human give an agent no turn, review gives the reviewer) and `instructions.rs`, `the_reviewer_runs_no_build_or_test_and_never_runs_the_checks`, over `crates/minifactory-cli/instructions/reviewer.md`.
- A valid verdict with green checks merges by squash once and the mission is done: `tests/server/merge.rs`, `a_valid_verdict_with_green_checks_merges_by_squash_once`. A red or pending check, a verdict that is not valid, and a mission that asks for a human gate are not merged: `a_red_check_stops_the_merge_of_a_valid_verdict`, `a_verdict_that_is_not_valid_merges_nothing`, `a_mission_that_asks_for_a_human_waits_and_the_approval_merges_it`. At `human`, approve merges (same test, which also shows the reviewer's token cannot approve) and request changes returns the mission to `running`: `a_request_for_changes_at_the_human_gate_returns_the_mission_to_the_coder`. Only the server writes a merge: `only_the_server_writes_a_merge`. The model side is `a_valid_review_of_a_mission_that_asks_for_a_human_waits_at_human`, `a_request_for_changes_at_the_human_gate_opens_the_next_round`, `a_mission_with_no_human_gate_goes_from_a_valid_review_to_done` and `a_merge_is_only_of_a_done_mission_and_leaves_it_done`.
- A conflict the host reports is a merge round: `a_conflict_the_host_reports_is_a_merge_round_not_a_merge`, and a change the host has not worked out waits: `a_change_the_host_has_not_worked_out_waits`.
- The local merge symbols hit nothing in `crates/`: `git grep -n "prepare_merge\|move_base\|PreparedMerge\|Step::Merge\b\|remove_merge_worktree" crates` prints nothing.
- One real run on a scratch repository: not done here, since this session has no GitHub App and no scratch repository. No test calls GitHub.
- Gates run here: `cargo fmt`, and `cargo test` for `minifactory-model` (894 passed), `minifactory-protocol`, `minifactory-store`, `minifactory-server` (all pass except the warehouse tests, which need `duckdb` on PATH) and the `minifactory-store` and the `minifactory-cli` binary (643 passed, 1 failing for the same reason: `every_builtin_view_answers_on_an_empty_warehouse`). Clippy and the full workspace suite are left to CI.

## Tests removed

Each asserted the local merge of `minifactory-store`, which the server's merge replaces (DEC-0064). The reason is on each line.

- `merge::a_base_checked_out_nowhere_moves_by_compare_and_swap`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_base_checked_out_nowhere_whose_tip_moved_is_refused`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_base_that_is_a_mission_branch_is_refused`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_clean_merge_makes_a_merge_commit_in_a_temporary_worktree`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_clean_worktree_is_fast_forwarded_and_its_files_follow`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_configuration_that_signs_with_a_failing_program_neither_blocks_nor_signs_the_merge`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_conflict_returns_its_paths_keeps_the_worktree_and_leaves_the_base`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_detached_head_is_refused`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_done_mission_after_a_review_merges`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_done_mission_merges`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_leftover_temporary_worktree_is_replaced`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_merge_that_could_fast_forward_still_makes_a_merge_commit`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_missing_mission_branch_is_refused`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_moved_tip_with_the_base_checked_out_is_refused`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_remove_of_the_temporary_worktree_deletes_it_and_leaves_the_branch`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_staged_change_is_refused`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_store_opened_in_a_linked_worktree_merges_into_that_worktrees_branch`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_tracked_change_with_an_untracked_file_elsewhere_is_refused_naming_only_the_tracked_one`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::a_worktree_with_a_modified_file_is_refused_and_untouched`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::an_already_merged_branch_is_reported_and_nothing_is_made`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::an_ignored_file_does_not_block_the_move`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::an_untracked_file_elsewhere_does_not_stop_the_move_and_stays`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::an_untracked_file_the_merge_would_overwrite_is_refused_and_kept`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::an_untracked_file_under_a_path_the_merge_adds_as_a_file_is_refused`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::an_untracked_file_where_the_merge_adds_a_folder_is_refused`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::the_base_move_runs_no_hook_of_the_repository`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::the_base_move_runs_no_reference_transaction_hook`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree
- `merge::the_fast_forward_runs_no_hook_of_the_repository`: DEC-0064: the server merges the change, so the store no longer merges, moves the base or removes a merge worktree

## Dependencies

None added.

## Not proven here

- The real App: a squash merge on a scratch repository is still to do.
