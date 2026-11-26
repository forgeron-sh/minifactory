# Review of MIS-0030

**Reviewed head:** `86cb763` (branch `claude/mis-0030-worktree`). Lane: full. First review.

**Verdict: not valid.** One blocking finding. Fix brief: `fix-brief-1.md`. No chores.

## Blocking finding

**The mission's own drive (`mission.drive`) is not restored in the worktree, nor checked by `--remove`.**
- Blocks because: DEC-0022 (listed as decided): "The mission's drives are restored there, so DEC-0020's saves work unchanged"; Objective: "with the mission's drives restored in that worktree". `run` watches `mission.drive` as well as `mission.drives` (`run.rs`, `watch`). The mission text and checklist name only `drives`; judged against DEC-0022, as the supervisor asked, the omission blocks. The coder flagged it in the report.
- Evidence (scratch repo, `86cb763`): own drive DRV-0001 saved with one file in the main tree; `worktree MIS-0001`; in the worktree `.minifactory/drives` is absent and `drive status DRV-0001` fails ("the folder ... does not exist"). After a session writes a file there, `drive save` fails ("moved since the folder was restored at nothing ... nothing was saved") and `drive restore` is refused because of that file. Earlier files of the drive are not in the worktree.
- Actor: the orchestrator or a human, `worktree` then `run` in the worktree; every `mission new` mission has an own drive.
- In scope: fix is in `cli/src/worktree.rs` and its tests, inside `touches`. No data loss was seen (the stale save is refused), which is why this is a wrong result rather than corruption.

## Commands at `86cb763`

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 113, cli end to end 288 passed and 1 ignored, cli unit 236, store 167, others 1 and 2; 0 failed.
- `worktree` tests five runs in a row: store 12 passed and cli 13 passed each time (0.65 to 0.78 s and 0.85 to 0.99 s).

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| First add, branch at base, main unchanged | store `a_first_add_creates_the_branch_at_the_base_and_the_worktree` | covered |
| Second add; add after branch moved | store `a_second_add_returns_the_same_path_and_changes_nothing`, `an_add_after_the_branch_moved_keeps_the_branch_where_it_is` | covered |
| Detached HEAD; plain folder | store `an_add_from_a_detached_head_is_refused_and_makes_nothing`, `a_path_held_by_a_plain_folder_is_refused_naming_the_path` | covered |
| Add from inside a mission worktree | store `an_add_from_inside_a_mission_worktree_lands_under_the_main_root_from_its_branch` | covered |
| Remove: dirty, clean, none | store `a_remove_with_an_uncommitted_file_is_refused_and_leaves_the_file`, `a_clean_remove_deletes_the_worktree_and_keeps_the_branch`, `a_remove_with_no_worktree_succeeds_and_says_so` | covered |
| Drives restored; cleaned skipped | cli `an_add_restores_each_drive_of_the_mission_in_the_worktree`, `a_cleaned_drive_is_skipped_with_one_warning_naming_it` | covered for `drives`; not for `mission.drive` (blocking finding) |
| Second add keeps drive files | cli `a_second_add_leaves_a_file_written_in_a_drive_folder_in_place` | covered for `drives` |
| `--remove` refused with unsaved drive | cli `remove_is_refused_while_a_drive_folder_holds_unsaved_changes` | covered for `drives` |
| Agent roles, missing mission | cli `an_agent_role_is_refused_with_nothing_made`, `an_agent_role_may_not_remove_an_existing_worktree`, `a_mission_that_does_not_exist_is_refused_with_nothing_made` | covered |
| `run --dry-run` in the worktree | cli `run_dry_run_started_in_the_worktree_plans_the_launch_of_the_repositorys_mission` | covered |
| `--json` add and remove | cli `json_prints_the_path_the_state_and_the_drives_for_an_add_and_the_removal_for_a_remove` | covered |
| `info/exclude` | store `an_add_excludes_the_local_folder_from_the_main_status` | covered |
| Preserved behaviour; fmt, clippy, tests | existing suites, unchanged assertions | pass |
| Report maps lines to tests | `report.md` | present |

## Full lane

- New tests on old code, in a worktree outside the repository with its own build directory. At `b31affb` (store tests, empty items): 9 of 11 store tests fail; the two path-refusal tests pass because empty items refuse every add. At `43b50cf` (cli tests, empty command): 12 of 13 cli tests fail; `outside_a_worktree...` is an existing test. Matches the report.
- Tests before code: `b31affb` before `f17e94c`, `43b50cf` before `b6d69ed`.
- Existing tests: none changed (`git diff a383448..86cb763` touches only new test files and the two `mod` lines).
- `touches`: all files inside. The six widened CLI files carry only the arms for `WorktreeHeld` and `WorktreeDirty`; `drive.rs` only the same arms plus `pub(crate)` on `marker`, `restored_at`, `record`, `unsaved`. No dependency added.
- Bypass reading: `git_output` is widened to `pub(crate)` only. The path and branch passed to git follow `--end-of-options`.
- Attempted breaks: the own-drive gap above (succeeded). Second add, branch moved, detached HEAD, add from a mission worktree, dirty and unsaved removal: held, covered by tests. The human's main tree, branch and index are unchanged in every store test.

## Notebook candidates

- kind `question`: `cli/src/worktree.rs` `addition`: a drive folder that exists is "kept" whatever its content, so a half-restored folder (crash between create and marker) is never repaired. Not reproduced.
- kind `refactor`: `cli/src/worktree.rs` repeats the folder and marker logic of `drive restore`; a shared function taking the store would avoid it (the coder's own candidate, commit `b6d69ed`).

## Notebook upkeep

No open note on a file this mission touched was checked.
