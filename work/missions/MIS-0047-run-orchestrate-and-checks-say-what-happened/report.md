# MIS-0047 report

Complete: 25 of 25 checklist lines covered; format, lint and tests pass on a0df997 (the report commit adds only this file). Five deviations from the mission text are in sections 6 to 8.

## What was built

1. `session.rs` has `SessionError { NotStarted, NotWaited }` with a hand-written `Display`; both `imp` modules and both public functions use it. `checks.rs` maps them to `Verdict::NotStarted` and a new `Verdict::Lost`; `merge.rs` gives `Lost` its arms (a failed check). `run.rs` and `orchestrate.rs` say `cannot launch` or `cannot wait for`. A `#[cfg(test)]` seam, `fail_next_poll`, fails the first poll after a spawn. CI has a last step: the Windows target with `-D warnings`; the three dead-code warnings are removed with `cfg_attr(not(unix), expect(...))`.
2. `Verdict::Interrupted { exited: Option<u8>, code: u8 }`. The JSON `code` of `checks` and `merge` is `exited` (via `Verdict::code`, now shared by `merge::entry`); the process exit code stays `code`. `Check` fields are private, `Outcome` fields are `pub(crate)`, and `run_all` refuses a bad name before creating the log folder.
3. `orchestrate <MIS-ID>`: `Live` remembers whether the first read happened (`read_once`); an error after it is a stop through `stop_of` (the interrupt stop when the watch saw a signal). `carry` turns a store that cannot be opened or read after a stop into `Fate::NotHeld`. The fake agent has the mode `corrupt`.
4. `output::warn_now` writes `minifactory: <line>` at once. `Recorder` uses it for `not watched`, `not saved by` and `cannot record`; `run` uses it for the planted configuration, `cannot read the questions` and the new unreadable-question line, all after the dry-run branch. `Recorder.warnings` now holds only the push warning of `finish`. `AGENT_SAVED` polls for the ref.
5. The `Run` doc comment has the TERM paragraph. `Recorder::warn_unsaved` compares each watched folder with its restore at the start of the watch.

## Checklist

| Line | Test | Evidence |
| --- | --- | --- |
| `NotStarted` / `NotWaited` | `session::tests::a_program_that_does_not_exist_is_not_started`, `a_poll_that_fails_after_the_spawn_is_not_waited` | fail at c104884 (`NotStarted` returned for the poll), pass after |
| `Lost`, next check not run, JSON `"lost"`, no code | `checks::tests::a_check_whose_wait_fails_after_its_spawn_is_lost_and_the_next_does_not_run` | fails at c104884, passes |
| `not started` unchanged | `a_program_that_does_not_exist_is_not_started` (`tests/cli/checks.rs`) | unchanged, passes |
| `Lost` in a merge gives `Failed` | `merge::tests::a_lost_check_is_a_failure_and_the_base_does_not_move` | passes at once (see 5) |
| `run` still says `cannot launch`; one `cannot wait for` per file | existing `run_sessions.rs`, `run_push.rs`, `run_questions.rs` tests | `grep -n "cannot wait for"` prints run.rs:1088 and orchestrate.rs:757 |
| Windows check | `RUSTFLAGS="-D warnings" cargo check --workspace --target x86_64-pc-windows-gnu` | `Finished`, no warning; `ci.yml` last step |
| Interrupted check keeps its code | `tests/cli/checks.rs::an_interrupted_check_that_exits_0_keeps_its_own_code_in_json_and_the_command_exits_130`; `checks::tests::an_interrupted_check_shows_its_own_exit_code_...` | binary test fails before (`code` 130, wanted 0), passes; exit 130 asserted |
| Stopped before it starts: `exited: None`, no `code` | `a_check_is_not_started_once_the_stop_says_so_...` (updated), `a_check_stopped_before_it_starts_has_no_code_in_the_report` | fails before, passes |
| `[first, "../x"]` refused, nothing runs or is written; no `pub` fields | `a_bad_name_refuses_the_run_before_any_check_runs_or_any_log_is_written` | fails before; `grep "pub name\|pub command\|pub timeout_seconds"` prints nothing |
| Damaged mission ref is a stop, text and JSON | `orchestrate::a_mission_ref_damaged_by_the_coder_is_a_stop_that_keeps_the_coder_step`, `..._gives_a_stop_and_the_coder_step_in_json` | fail before (error, no `stopped:`), pass |
| Plain file at the worktree path | `orchestrate::a_plain_file_at_the_worktree_path_is_a_stop_that_names_the_worktree_and_launches_nothing` | fails before, passes; no session launched, no session recorded |
| `MIS-0009` still one error line | `a_mission_that_does_not_exist_is_refused` | unchanged, passes |
| Queue with a damaged MIS-0001 | `orchestrate_queue::a_mission_whose_ref_the_coder_damaged_is_not_held_and_the_queue_goes_on`, `the_json_of_a_queue_with_a_damaged_mission_has_both_missions_and_not_held_first` | fail before, pass: exit 1, two summary lines, `missions[0].result == "not_held"` |
| Tie test renamed | `missions_validated_in_number_order_merge_in_number_order` | old name gone, comment names the unit test |
| Planted configuration while the agent runs, once | `run::a_planted_config_is_warned_of_while_the_agent_still_runs_and_once` | fails before (no line while running), passes |
| Refused `.env` while the agent runs, once | `run_sessions::a_refused_save_is_warned_of_while_the_agent_still_runs_and_once` | fails before, passes |
| Failed launch: `not saved by` once, before the failure | `run_sessions::a_save_refused_at_the_end_of_a_launch_that_failed_is_warned_of_once_before_the_failure`; `run_push::a_launch_failure_prints_the_push_warning_with_it` unchanged | passes before and after: a guard against printing twice |
| Unreadable question | `run_questions::an_unreadable_question_is_named_once_and_the_launch_goes_on` | fails before, passes: agent's exit code 4, one line naming QST-0001 and `minifactory list questions` |
| `AGENT_SAVED` waits | all `AGENT_SAVED` tests; `a_refused_save_warns_once_and_keeps_the_agents_code` uses `AGENT_PAUSE` 9 | `grep -n "sleep 9" tests/cli/run.rs` prints nothing |
| Help | `run::run_help_says_term_stops_a_backgrounded_run_and_the_top_level_help_does_not` | fails before, passes |
| INT ignored, TERM ends it | `run::a_run_started_with_int_ignored_ignores_int_and_ends_by_term_with_its_session_ended` | passes before and after (it guards the documented behaviour): alive 1 s after INT, exit 143 within 10 s of TERM, session `Ended` |
| Unsaved edits warned once; equal folder silent | `run_sessions::a_file_left_in_a_watched_folder_before_the_launch_is_warned_of_once_and_still_saved`, `the_warning_for_unsaved_files_names_the_first_three_and_counts_the_rest`, `a_watched_folder_equal_to_its_restore_gives_no_such_warning` | first and second fail before; the end save holds the file |
| fmt, clippy, tests | below | pass |
| This report | | |

## Commands on the final commit

- `cargo fmt --all -- --check`: ok.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: 281 (model), 404 passed and 1 ignored (cli binary tests), 270, 226, 1, 2 passed; 0 failed. Run twice: the first run had one failure, fixed in the last commit (section 6).
- `RUSTFLAGS="-D warnings" cargo check --workspace --target x86_64-pc-windows-gnu`: `Finished`.

## Tests against the code before the change

Each tests commit was run before its code commit: c104884 (milestone 1), 83a7ba8 and the unit tests of 83aa2a6 (milestone 2), ef35433 (milestone 3), c040f64 (milestone 4), 557794c (milestone 5). The failures are those named in the table. Passing at once, as expected: `a_lost_check_is_a_failure_...` (`Lost` is declared as a failed verdict; the test keeps it so), `a_save_refused_at_the_end_of_a_launch_that_failed_...`, `a_run_started_with_int_ignored_...`, `a_watched_folder_equal_to_its_restore_...` (guards).

## Commits that changed tests

- `a_check_is_not_started_once_the_stop_says_so_...`: assertion made precise (`Interrupted { exited: None, code: 130 }`), as the mission asks.
- `a_refused_save_warns_once_and_keeps_the_agents_code`: `AGENT_SAVED` replaced by `AGENT_PAUSE` 9, as the mission asks; its assertions are unchanged.
- `a_launch_that_fails_still_saves_the_drive_at_the_end`: it left a file in the folder before the launch, which the new warning is for. `assert_one_line_error` became: exit 1, two lines, the warning, then `cannot launch`. The old assertion could not hold with milestone 5; the new one is stricter on content. Not in the mission text.
- `a_tie_...` renamed, comment added. `AGENT_SAVED` in the fake agent: wait, not sleep.

## Decisions where the mission left room

- **Unreadable question is a stray.** The mission says "an id whose read fails". An empty-tree ref is not listed as an id but as a stray of the listing (`list questions` says `stray ...: it holds no entity`). `questions` warns for both: a stray (named by its ref, which holds QST-0001) and an id whose read fails. Cost if wrong: one more line for a stray ref that is not a question.
- **`b.md` is `milestones/MIL-0001/b.md`.** A file at the root of a mission drive is refused by its imposed layout, so the end save could not hold it. Cost: none.
- **Fate on a signal in `carry`.** Literal: `NotHeld` whenever the store cannot be read, signal or not. The queue loop sees the signal on its next turn.
- **`AGENT_SLEEP` 30 for the two long-running tests** (`exec sleep`) instead of `AGENT_PAUSE` 30: TERM then reaches the agent itself, and no orphan sleep holds the stderr pipe.
- **`Outcome` fields are `pub(crate)`**, so that `grep "pub name"` prints nothing; `Outcome` was not named by the mission.
- **Commit order of milestones 1 and 2 is not clean.** `checks.rs`, `merge.rs` and `checks/tests.rs` hold hunks of both milestones, and hunks cannot be split here. The milestone 1 code commit (83aa2a6) already reshapes `Verdict::Interrupted` and holds the milestone 2 unit tests; 83a7ba8 (binary test) and 6d9d801 (code) follow. Each commit compiles; the unit tests of milestone 2 failed at 83aa2a6 as intended.
- The milestone 1 `io::Error` closure in the Unix `spawn_and_wait` is an immediately-called closure; clippy accepts it.

## Assumptions that turned out false

- A damaged question ref is not an id with a failing read but a stray (above).
- A file at the root of a mission drive cannot be saved (above).
- Windows: `cargo check --target x86_64-pc-windows-gnu` needed one more unused-import removal (`use std::io` in the non-Unix `imp`), beyond the three warnings.

## Not done, and why

- No test for the `cannot tell whether <DRV> holds changes never saved` line, nor for a drive the role may not save: the first cannot be reached from outside without damaging the marker file, and the second `continue`s before the check. Neither is reached from a test.
- The two wait-error arms of `run` and `orchestrate` have no binary test (accepted in the mission).
- The fate of MIS-0002 in the damaged queue is not asserted, as asked; only its summary line. MIS-0002 was carried: no stop for it was needed.
- No pull request, as the launch message says.

## Notebook candidates

- `crates/minifactory-cli/src/session.rs`: the Unix `spawn_and_wait` wraps its post-spawn block in a closure only to map its errors; a named function would read better (a0 commit 83aa2a6).
- `list questions` strays are invisible to `orchestrate::questions_of` as well, as the mission notes; same cause as above.
