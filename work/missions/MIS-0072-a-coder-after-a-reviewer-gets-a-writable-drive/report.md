# MIS-0072 report

## Cause (NB-0225)

The supervisor's hypothesis was wrong in its detail. A writer's `drive restore` does make the folder writable again (existing test `a_restore_asked_read_only_leaves_no_file_or_folder_writable` ends with exactly that case, and it passes). The writer never gets to restore: nothing in the session of a coder or fixer runs a restore. The reviewer's instructions tell it to run `minifactory drive restore`, which, for a role that may not save, leaves every file and folder of the drive read-only (DEC-0004). `worktree` restores as the human, once, when it makes the worktree and keeps a folder that exists. `run` only watched the drive. So the next session in the same worktree, the coder of a merge round or the fixer of a fix round, found the folder as the reviewer left it. The fixer of every ordinary round has the same exposure. Evidence: with a reviewer's restore followed by `run --launch coder`, the folder was still read-only after the run (test failed on the old code, `all_writable` false).

Note: the test runner runs as root here, which ignores write bits, so the tests assert the permission bits, not a refused write.

## Fix

- `minifactory-store/src/drive.rs`: `fit_folder(folder, read_only)` makes everything under a drive folder read-only, or owner-writable (files included: the existing `make_writable` skipped files, since a restore replaces them). Content and the restore marker are untouched, so unsaved changes stay.
- `minifactory-cli/src/run.rs`, `Recorder::watch`: at the start of each session, every drive of the mission whose folder exists is fitted to the session's role: writable if the role may save it, read-only otherwise. A failure is one warning.

Reverse case: a reader after a writer gets the folder read-only, tested in the store (`fitting_a_writable_folder_for_a_reader_takes_every_write_bit_away`).

## A stop said once

In the human form, `stopped <reason>` and `→` went to stdout, and `✗ run MIS stopped`, the reason and `→` to stderr. The existing suppression of stdout only held while the live screen was drawn (stderr on a terminal). With stderr not a terminal, or the form forced, both were printed. `stopped_output` now empties the human stdout lines for the whole human form. Plain and JSON are unchanged (tests with a long reason in the three forms).

## Additions from the supervisor (live.rs, human form only)

1. `with_pending` shows `○ reviewer` before `○ checks` and `○ merge` while the last phase is a coder or a fixer, running or done. A merge round coder shows it too. The existing test `the_phases_to_come_stay_after_the_phases_that_ran` changed its expected labels (a coder frame now has `reviewer`): that is the requirement itself, not a weakened assertion. The light lane is not special-cased: if a light mission has no review, its screen would show a reviewer that never comes (to check by a human).
2. When `run` ends, the screen keeps `checks` and `merge`: `✓ <duration>` on success, `✗` on the phase that failed, with a later phase left `○`; a stop draws that final frame before the failure is printed. One blank line, then the summary line (`Screen::finish`). The checks take the seconds their entries report and the merge the rest of the attempt (`ending_of` in orchestrate.rs, from the merge's own JSON, since `merge.rs` is outside the touches). A mission that was already merged has no checks entry, so it shows `✓ checks 0s`.
3. Tests: unit tests in live.rs (reviewer pending for coder and fixer, running and done, none after a reviewer, merge round, final screen on success, failing check, failing merge, blank line) and `ending_tests` in orchestrate.rs. The screen only exists on a terminal, so there is no integration test of the drawing itself; the plain and JSON forms are untouched. The `ending_of` tests were written together with the code, not before it.

## Tests

- Fail before the fix: `a_coder_launched_after_a_reviewer_gets_the_drive_writable_and_its_files_are_saved`, the two `fitting_*` store tests, `a_stop_with_a_long_reason_is_said_once_in_the_human_form`. The plain and JSON stop tests pass before and after: they guard preserved behaviour.
- Tests commits precede each code commit. Old-code runs were the failures seen on the tests commits themselves.
- Fixer after reviewer: covered by the same code path as the coder (the fit depends on `may_save` of the role); not launched through `run` as a fixer, which needs a fix round fixture. Ruling: the store test and the coder test cover both roles' access; cost if wrong: a role-specific path in `run` would not be seen.
- Final checks on the last commit: fmt clean, clippy `-D warnings` clean, workspace tests all pass (cli unit 461, cli integration 652 with 1 ignored that was already, model 306, store 307; re-run after the supervisor additions).

## Notebook candidates

- The reviewer's restore in the shared worktree turns the folder read-only for the next writer: with the fit at session start this holds, but a human editing the folder between sessions still meets a read-only folder after a reviewer.
