# Review of MIS-0047

- Reviewed head: `5ccc9ebcbe283ffe29b1bf5e619b9ab3ae2a019f` (coder branch `claude/mis-0047-coder`), base `a59092ab5761e00312d0ee01acaf9e522e420e78`. The branch was not moving. Lane: `full`.
- Verdict: **valid**.
- Blocking findings: none.
- Chores: none. The report maps every checklist line to a test or a command.
- The coder's three points are judged below: all accepted. The mixed commit order of milestones 1 and 2 is a note.

## Commands (at the reviewed head)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: cli binary 404 passed, 1 ignored (as before); cli unit 270; store 226; others 1 and 2; 0 failed. The model crate's count was cut off by my output filter; no failure line appeared.
- `RUSTFLAGS="-D warnings" cargo check --workspace --target x86_64-pc-windows-gnu`: `Finished`, no warning. `ci.yml` ends with that step.
- `grep "pub name\|pub command\|pub timeout_seconds" checks.rs`: nothing. `grep "cannot wait for"`: `run.rs:1088`, `orchestrate.rs:757`. `grep "sleep 9" tests/cli/run.rs`: nothing.
- Every changed file is inside `touches`, plus the mission's own `report.md`. No `Cargo.toml` change: no dependency added.
- No `#[allow]`; the new lint attributes are `expect` with a reason. No `unwrap` outside tests in the diff.

## Checklist

| Line | Covering test | Fails before the code? |
| --- | --- | --- |
| `NotStarted` / `NotWaited` | unit `a_program_that_does_not_exist_is_not_started`, `a_poll_that_fails_after_the_spawn_is_not_waited` (`session.rs`) | do not compile at the base (`SessionError` is new) |
| `Lost`, next check not run, JSON `lost` | unit `a_check_whose_wait_fails_after_its_spawn_is_lost_and_the_next_does_not_run` | do not compile at the base |
| `not started` unchanged | `tests/cli/checks.rs::a_program_that_does_not_exist_is_not_started`, unchanged | passes at base and head |
| `Lost` in a merge is `Failed` | unit `a_lost_check_is_a_failure_and_the_base_does_not_move` | does not compile at the base; it is a guard once compiled (the coder says so) |
| `cannot launch` kept, one `cannot wait for` per file | existing tests of `run_sessions.rs`, `run_push.rs`, `run_questions.rs`; the two greps above | n/a |
| Windows check | the command above; `ci.yml` last step | n/a |
| Interrupted check keeps its code | binary `an_interrupted_check_that_exits_0_keeps_its_own_code_in_json_and_the_command_exits_130` | **fails at the base** |
| Stopped before it starts: no `code` | unit `a_check_is_not_started_once_the_stop_says_so_...` (`exited: None, code: 130`), `a_check_stopped_before_it_starts_has_no_code_in_the_report` | do not compile at the base |
| `[first, "../x"]` refused | unit `a_bad_name_refuses_the_run_before_any_check_runs_or_any_log_is_written`; the grep above | does not compile at the base (private fields) |
| Damaged mission ref is a stop | binary `a_mission_ref_damaged_by_the_coder_is_a_stop_that_keeps_the_coder_step`, `..._gives_a_stop_and_the_coder_step_in_json` | **fail at the base** |
| Plain file at the worktree path | binary `a_plain_file_at_the_worktree_path_is_a_stop_that_names_the_worktree_and_launches_nothing` | **fails at the base** |
| `MIS-0009` one error line | `a_mission_that_does_not_exist_is_refused`, unchanged | passes |
| Queue with a damaged MIS-0001 | binary `a_mission_whose_ref_the_coder_damaged_is_not_held_and_the_queue_goes_on`, `the_json_of_a_queue_with_a_damaged_mission_has_both_missions_and_not_held_first` | **fail at the base** |
| Tie test renamed | `orchestrate_queue.rs:127`, comment at lines 124-125 names the unit test | n/a |
| Planted configuration while running, once | binary `a_planted_config_is_warned_of_while_the_agent_still_runs_and_once` | **fails at the base** |
| Refused `.env` while running, once | binary `a_refused_save_is_warned_of_while_the_agent_still_runs_and_once` | **fails at the base** |
| Failed launch: `not saved by` once, before the failure | binary `a_save_refused_at_the_end_of_a_launch_that_failed_is_warned_of_once_before_the_failure`; `run_push::a_launch_failure_prints_the_push_warning_with_it` unchanged | guard: passes at the base (it is built to catch a double print) |
| Unreadable question | binary `an_unreadable_question_is_named_once_and_the_launch_goes_on` | **fails at the base** |
| `AGENT_SAVED` waits | all tests that use it pass; grep above | n/a |
| Help | binary `run_help_says_term_stops_a_backgrounded_run_and_the_top_level_help_does_not` | **fails at the base** |
| INT ignored, TERM ends | binary `a_run_started_with_int_ignored_ignores_int_and_ends_by_term_with_its_session_ended` | guard: passes at the base; it documents behaviour that does not change |
| Unsaved edits warned once, equal folder silent | binary `a_file_left_in_a_watched_folder_before_the_launch_is_warned_of_once_and_still_saved`, `the_warning_for_unsaved_files_names_the_first_three_and_counts_the_rest` (**fail at the base**), `a_watched_folder_equal_to_its_restore_gives_no_such_warning` (guard) | as stated |
| fmt, clippy, tests | above | n/a |
| Report maps the lines | `report.md` | n/a |

"At the base": I copied the head's `tests/cli/{checks,orchestrate,orchestrate_queue,run,run_questions,run_sessions}.rs` into a worktree of `a59092a` with its own build directory. 13 tests failed there: the ones marked above, plus `a_launch_that_fails_still_saves_the_drive_at_the_end` (its changed assertion, see below). Unit tests cannot compile against the old API, which is how they "fail before".

## What I tried to break

- A second `run` after a first one whose end save recorded a file (review focus, milestone 5): a scratch test, run in a worktree outside the repository, gave exit 0 and empty stderr on the second run. No false "never saved" warning for a folder the previous session saved.
- Launch that fails after the session exists (review focus, milestone 4): the unit of the warning is `warn_now`, called once per cause; the `not saved by` line is on stderr once, before `cannot launch`. The test above holds it.
- `orchestrate MIS-0009` (review focus, milestone 3): still the command's error, through the existing test. `read_once` is set only after `shown::read` succeeds.
- A wait error reported as `not started` (milestone 1): in `checks.rs` and `run.rs` the match is on the variant, with no `_`. The Unix `imp` wraps everything after `spawn` in `NotWaited`; the non-Unix `imp` does the same for the poll, the kill and the wait.
- Dead-code silencing changing the Unix build (milestone 1): every new attribute is `cfg_attr(not(unix), ...)`; the Unix build is warning-free under clippy `-D warnings`.
- A bypass of `valid_name` (full lane, step 4): the fields of `Check` are private, `parse` and `run_all` both validate, and `Outcome` is built only in `checks.rs`. None found.
- Timing, five runs in a row of the five timing-sensitive new tests (INT ignored, planted config, refused save while running, interrupted check, unreadable question): 5 passed each time, 8.2 s each.
- Each tests commit (`c104884`, `83a7ba8`, `ef35433`, `c040f64`, `557794c`) compiles alone with `cargo test --no-run`.

## Process checks and the coder's points

- Tests before code: yes for milestones 3, 4 and 5. Milestones 1 and 2 are mixed (note below). Each commit compiles.
- **Strays warned by `run`**: accepted. The mission's own test (a ref at an empty-tree commit) makes a stray of the listing, not an id whose read fails; the test cannot pass otherwise. The line names the ref and `minifactory list questions`.
- **`b.md` under `milestones/MIL-0001/`**: accepted. The mission's layout for a mission drive refuses a file at its root, so the end save could not hold `b.md`; the test still asserts the line, the exit code and the end save.
- **`a_launch_that_fails_still_saves_the_drive_at_the_end` now expects two stderr lines**: accepted, setup change, not a weakening. The test must leave a file before a launch that cannot be spawned, and milestone 5 says that file is warned of. The old `assert_one_line_error` was one line; the new check asserts exit 1, exactly two lines, the content of the first, then `cannot launch`. The drive-save assertion below it is unchanged. The test fails at the base for the new reason only. The mission text does not name it.
- Other changed existing tests: `a_refused_save_warns_once_and_keeps_the_agents_code` swaps `AGENT_SAVED` for `AGENT_PAUSE 9`, as milestone 4 asks, assertions unchanged; `a_check_is_not_started_once_the_stop_says_so_...` is made precise, as milestone 2 asks.

## Notebook candidates

```markdown
+++
id = "NB-NEXT-1"
status = "open"
source = "MIS-0047 review 1, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "5ccc9eb"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`const UNSAVED_SHOWN` was inserted between the doc comment of `struct Recorder` and the struct (`run.rs:1168-1171`). The last doc line of `Recorder` is now "How many unsaved paths the warning names." and the const carries the whole `Recorder` paragraph; `Recorder` has no doc. Found by reading the diff; it breaks no test and no lint. It does not make a mission line false, so it does not block.

A later mission moves the const above the doc comment (one hunk, cheap).
```

```markdown
+++
id = "NB-NEXT-2"
status = "open"
source = "MIS-0047 review 1, note 2"
file = "crates/minifactory-cli/src/checks.rs"
commit = "83aa2a6"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The tests of milestones 1 and 2 are not cleanly ordered: `83aa2a6`, the code commit of milestone 1, already reshapes `Verdict::Interrupted` and carries the milestone 2 unit tests; the binary test of milestone 2 (`83a7ba8`) and its code (`6d9d801`) follow. The coder says hunks of both milestones share three files. Each commit compiles, and the milestone 2 unit tests did fail at the code commit as the report says. Process only; nothing in the result is false.

If it recurs, the mission would put the shared type change in its own first milestone.
```

```markdown
+++
id = "NB-NEXT-3"
status = "open"
source = "MIS-0047 review 1, note 3"
file = "crates/minifactory-cli/src/session.rs"
commit = "83aa2a6"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The Unix `spawn_and_wait` wraps its post-spawn block in an immediately-called closure only to map its errors to `NotWaited`. The coder proposes the same. A named function returning `io::Result<Ended>` would read better and re-indent less.

A later mission could extract it (small, no behaviour change).
```

The coder's two candidates are kept: the second (strays are invisible to `orchestrate::questions_of`) is already a stated out-of-scope item of the mission, so I do not repeat it.

## Notebook upkeep

For the notes the mission says it settles, I checked the behaviour at `5ccc9eb`; the fixing commit is the one of the milestone named.

- NB-0101 (both halves): propose `fixed`, `83aa2a6` and `6d9d801`.
- NB-0102: propose `fixed`, `83aa2a6`.
- NB-0117, NB-0130: propose `fixed`, `e5e463c`.
- NB-0066, NB-0095 (first half), NB-0098, NB-0094: propose `fixed`, `821a2e6`. NB-0095's second half stays open, as the mission says.
- NB-0062, NB-0093: propose `fixed`, `eabc09f`.
- NB-0129: propose `fixed`, `ef35433`.
- NB-0087: propose `fixed`, `83aa2a6` (the CI step) and `a0df997` is not needed for it.

I did not open the note files to compare their text with the mission's list; the human confirms each id before changing it.
