# MIS-0031 milestone 2 contract (`minifactory merge`)

Rulings
- R1: `checks.rs` and `worktree.rs` (cli) are outside `touches`: `checks::parse`, `run_all`, `Outcome`, `Verdict::passed` are reused; the log tail, the verdict names and the file name are re-done in `merge.rs`; the removal of the mission's worktree calls `worktree::run(id, true)`, whose refusal becomes the warning.
- R2: a failed check returns an `Output` with the check lines and log tail on stdout, then `Failure` on stderr, exit 1 (as `sync` does); every failure after the prepare step keeps the temporary worktree.
- R3: a missing `checks.toml` is looked up in the temporary worktree (the merged result) and refused with the words of `minifactory checks`.
- R4: JSON success: mission, base, commit, tip, checks[], worktree_removed. JSON failure: mission, merged=false, checks[] (ran so far), error.

| Requirement | Variants | Test (tests/cli/merge.rs) |
|---|---|---|
| done mission + passing check: base advances to merge commit with the mission commit; temp and mission worktrees removed; output names base, commit, check result, removal | base ref, parents, file in tree, both paths gone, branch kept | `a_done_mission_with_a_passing_check_is_merged_and_both_worktrees_are_removed` |
| failing check: base unchanged, check, result, log lines, log path shown, temp worktree kept | stdout, stderr one line, kept log file | `a_failing_check_leaves_the_base_and_keeps_the_worktree_and_its_log` |
| missing checks.toml: refused, base unchanged | | `a_missing_checks_file_is_refused_and_the_base_is_unchanged` |
| conflict: refused with paths, base unchanged | | `a_conflict_is_refused_with_its_paths_and_the_base_is_unchanged` |
| dirty base worktree: refused, base and files unchanged | untracked file; modified file | `a_dirty_base_worktree_is_refused_*` (two tests) |
| not done, shown for review: refused before any git step, no temp worktree | review; also draft/running not required (mission says "shown for review") ; unknown mission | `a_mission_in_review_is_refused_before_any_git_step`, `a_mission_that_does_not_exist_is_refused` |
| agent role: refused | each of four roles | `an_agent_role_is_refused` |
| unsaved drive file: merge succeeds, one warning, worktree kept | stderr one line naming drive | `an_unsaved_drive_file_keeps_the_mission_worktree_with_one_warning` |
| already merged: exit 0, nothing changed | refs, worktrees, status | `an_already_merged_mission_exits_0_and_changes_nothing` |
| --json success / failing check | fields | `json_of_a_success_*`, `json_of_a_failing_check_*` |
| preserved: worktree, checks, store tests unchanged | | existing suites |
| unit: log tail shows last 20 lines | 25 lines; fewer | src/merge/tests.rs |
