Complete: 14 of 14 checklist lines covered; format, lint and tests pass on the final commit (see Commands).

An earlier version of this report said the mission was blocked: the two new `StoreError` variants broke six exhaustive matches in `minifactory-cli`, five outside `touches`. The parent session answered "add one arm per new variant, no other change in those files", and widened `touches` at `ec2e7eb` (merged here at `e1b3117`) to `diff.rs`, `failure.rs`, `init.rs`, `notebook.rs` and `read.rs`. `d9c5991` adds the arms: `WorktreeHeld` and `WorktreeDirty` join the group of variants with no special answer in `diff.rs`, `drive.rs`, `init.rs`, `notebook.rs` and `read.rs`, and the group with no fix in `failure.rs`.

## What was built

**Milestone 1, store.** `crates/minifactory-store/src/worktree.rs` gives `Store::add_mission_worktree` (returns `MissionWorktree { path, created }`), `Store::remove_mission_worktree` (returns `Removal { path, removed }`) and `Store::mission_worktree` (the path when git lists a worktree there). It runs `git worktree`, `for-each-ref` and `rev-parse` through the store's git helper, widened to `pub(crate)` in `transport.rs`, and `git status --porcelain` inside the worktree for the removal check. The path is under the main worktree's root, found from the common git directory. `error.rs` gains `WorktreeHeld` and `WorktreeDirty` (first five files, then a count). `git worktree add` through the store's `--git-dir` from a linked worktree works, shown by the test that adds from inside a mission worktree.

**Milestone 2, CLI.** `crates/minifactory-cli/src/worktree.rs` and `Command::Worktree { id, remove }` in `cli.rs` and `main.rs`. It is a human gate. After an add it opens a store in the worktree and restores each drive of `mission.drives` as the human, with the folder and marker helpers of `drive.rs` (made `pub(crate)`: `marker`, `restored_at`, `record`, `unsaved`; nothing else changed there beyond the new arms). A folder that exists is left as it is. A cleaned, missing or unreadable drive gets one warning. `--remove` checks each drive's folder with the same `unsaved` check as `drive restore`, naming the drive and `minifactory drive save`, before the store's own check of uncommitted code.

## Checklist

| Line | Tests | Evidence |
| --- | --- | --- |
| First add: branch at the base's commit, worktree at the path, main files, index, HEAD unchanged | store `a_first_add_creates_the_branch_at_the_base_and_the_worktree` | failed on the empty items, passes |
| Second add same path; add after the branch moved keeps the branch | store `a_second_add_returns_the_same_path_and_changes_nothing`, `an_add_after_the_branch_moved_keeps_the_branch_where_it_is` | failed, passes |
| Detached HEAD and plain-folder path refused, nothing made | store `an_add_from_a_detached_head_is_refused_and_makes_nothing`, `a_path_held_by_a_plain_folder_is_refused_naming_the_path`, `a_path_held_by_a_worktree_on_another_branch_is_refused` | detached failed, then passes; the two path tests passed on the empty items, which refuse every add, and pass on the real code |
| Add from inside a mission worktree lands under the main root, from its branch | store `an_add_from_inside_a_mission_worktree_lands_under_the_main_root_from_its_branch` | failed, passes |
| Remove: dirty refused and file left; clean remove keeps the branch; none succeeds | store `a_remove_with_an_uncommitted_file_is_refused_and_leaves_the_file`, `a_clean_remove_deletes_the_worktree_and_keeps_the_branch`, `a_remove_with_no_worktree_succeeds_and_says_so` | failed, passes |
| Drives restored in the worktree (saved files present, never-saved an empty folder); cleaned drive skipped with one warning | cli `an_add_restores_each_drive_of_the_mission_in_the_worktree`, `a_cleaned_drive_is_skipped_with_one_warning_naming_it` | failed on the empty command, passes |
| Second add leaves a file in an existing drive folder | cli `a_second_add_leaves_a_file_written_in_a_drive_folder_in_place` (an unsaved file and an edited saved file) | failed, passes |
| `--remove` refused while a drive folder holds unsaved changes, naming the drive and `minifactory drive save` | cli `remove_is_refused_while_a_drive_folder_holds_unsaved_changes` | failed, passes |
| Refused for every agent role, and for a mission that does not exist, nothing created | cli `an_agent_role_is_refused_with_nothing_made` (four roles, add and remove), `an_agent_role_may_not_remove_an_existing_worktree`, `a_mission_that_does_not_exist_is_refused_with_nothing_made` | failed, passes |
| `run --dry-run` inside the worktree plans the launch | cli `run_dry_run_started_in_the_worktree_plans_the_launch_of_the_repositorys_mission` | passes; it needed no new code, as the mission says |
| `--json` for an add and a remove | cli `json_prints_the_path_the_state_and_the_drives_for_an_add_and_the_removal_for_a_remove` (add, second add, remove, remove with none) | failed, passes |
| `/.minifactory/` in `info/exclude`; main `git status` does not list the worktree | store `an_add_excludes_the_local_folder_from_the_main_status` | failed, passes |
| Preserved behaviour of `drive`, `run` and the store | the existing tests, assertions unchanged | all pass |
| fmt, clippy, workspace tests; the worktree tests five times in a row | see Commands | pass |

Also tested, beyond the lines: `remove_succeeds_once_the_drives_are_saved_and_keeps_the_branch` (the save made in the worktree reaches the shared content ref), `remove_is_refused_while_the_worktree_holds_uncommitted_code`, `remove_with_no_worktree_succeeds`, and store `a_listed_worktree_is_found_and_a_plain_folder_is_not`.

## Commands on the final commit (`b6d69ed`)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: model 113, cli unit 236, cli end to end 288 passed and 1 ignored (it was ignored before), store 167, the others 1 and 2; none failed.
- The `worktree` tests, five runs in a row: store 12 passed each time, cli 13 passed each time.

## Tests run against the code before the change

Tests commits: `b31affb` (store), `43b50cf` (cli). New tests that failed on the empty items: all but the two store path-refusal tests named above. The empty command refuses with "not implemented", so the agent-role and missing-mission tests fail on their assertions about the one-line cause. `a_listed_worktree_is_found_and_a_plain_folder_is_not` was written together with its code and never seen failing; it is covered end to end by the cli removal tests.

## Commits that changed tests

None changed an existing test. In my own first cli test, `an_add_restores_each_drive_of_the_mission_in_the_worktree`, the main worktree's state leaves untracked files out (commit `b6d69ed`): the main drive folders are untracked until the first add writes the exclude. That is setup; the exclusion itself is asserted in the store test.

## Decisions where the mission left room

- Only `mission.drives` are restored, as written. The mission's own drive (`mission.drive`) is not, although `run` watches it too and DEC-0022 says "the mission's drives". This looks like a gap: a session in the worktree would have no folder for the mission's own drive until `drive restore` is run there. If wrong: the orchestrator mission restores it, or a one-line change here adds `mission.drive` to the list.
- A drive that is missing, unreadable or cleaned is skipped with a warning, and is skipped by the `--remove` check. If wrong: a removal could drop a folder of a drive that was never saved there.
- Text output: `MIS-0030 worktree created|exists at <path>`, then `DRV-… restored in <folder>` or `kept in <folder>`.

## Assumptions that turned out false

The mission assumed the new variants fit inside `touches`; they needed arms in five more files. Resolved by the widening above.

## Not done

Nothing of the checklist. The merge, the push, and the check of the mission's state stay out, as the mission says.

## Notebook candidates

- `crates/minifactory-cli/src/drive.rs`, `restore`: the folder and marker logic is repeated by `worktree.rs` for a store opened elsewhere than the current directory; a shared function taking the store would avoid it (commit `b6d69ed`).
