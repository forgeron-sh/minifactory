Complete: 15 of 15 checklist lines covered; format, lint and tests pass on f95ae05 (765 tests, 0 failed).

## What was built

**Milestone 1.** `crates/minifactory-cli/src/checks.rs` holds `Check` and `parse(text, file)`. It reads the whole file with `deny_unknown_fields` and returns one `Failure` line naming the file, so nothing runs from a refused file. The name rule (1 to 40 of `a-z`, `0-9`, `-`, not starting with `-`) is `valid_name`; duplicates, empty commands, a timeout outside 1 to 86400 and non-TOML are refused. Tests are in `checks/tests.rs`.

**Milestone 2.** `run_all(root, checks, ignored)` is the function the orchestrator will reuse: it starts each check with `session::spawn_and_wait` in `root`, stdin null, stdout and stderr to `.minifactory/checks/<name>.log`, and stops at the first `Verdict` other than `Passed`. `run()` is the command: `Store::discover`, `workdir`, read the file, `parse`, `run_all`, `report` (text, `--json`, exit code). `Command::Checks` is in `cli.rs` and `main.rs`. `.minifactory/checks.toml` here has `fmt`, `clippy`, `test`, tracked with `git add -f`.

## Checklist

All end-to-end tests are in `tests/cli/checks.rs`; unit tests in `src/checks/tests.rs`. Each new test failed before the code (12 of 12 unit tests, 14 of 14 end-to-end tests, in the tests commits).

| Line | Tests | Evidence |
| --- | --- | --- |
| Three valid checks parse in order with timeouts | `three_checks_are_read_in_file_order_with_their_timeouts`, `a_name_of_forty_characters_is_accepted` | pass |
| Each refusal, one line naming the file | one test per case: unknown key (top, check), no check, duplicate, bad names (`../x`, `a/b`, `A`, `-x`, 41 chars, empty, space, `.`), empty command, timeout 0, -1, 86401, not TOML, bad check after good ones | pass |
| Three passing checks, exit 0, lines in order | `three_passing_checks_exit_0_with_a_line_each_in_order` | pass |
| Second exits 3: exit 1, `failed` code 3, log tail and path, third never starts | `a_failing_check_stops_the_run_and_shows_its_log` (marker file) | pass |
| 25 lines, last 20 shown | `a_failing_check_shows_exactly_the_last_20_lines_of_its_log` (lines 6 to 25 shown, 1 to 5 not, log whole) | pass |
| Timeout 1, child sleeping 30 s | `a_check_past_its_timeout_is_stopped_with_its_children` (under 5 s, `timed out`, pid not alive) | pass |
| INT to `checks` alone | `an_interrupt_during_a_check_ends_the_run_with_the_checks_code` (`interrupted`, exit 130, no later check) | pass |
| Missing program | `a_program_that_does_not_exist_is_not_started` | pass |
| Missing and refused file, no log | `a_missing_file_says_how_to_add_it_and_runs_nothing`, `a_refused_file_runs_nothing_and_writes_no_log` | pass |
| Logs overwritten by the next run | `the_log_is_overwritten_by_the_next_run` | pass |
| `--json` | `json_for_a_passing_run`, `json_for_a_failing_run_lists_only_the_checks_that_ran`, `json_for_a_timeout_has_no_code` | pass |
| Subdirectory | `from_a_subdirectory_the_checks_run_in_the_root` | pass |
| Repository's own `checks.toml` tracked and passing | `git ls-files .minifactory/checks.toml` names it; `minifactory checks` run on this repository: fmt, clippy and test all `passed`, exit 0 | the reviewer should rerun both |
| `run`'s existing tests unchanged | no existing test or `run.rs` touched | full suite passes |
| fmt, clippy, tests; `checks` tests five times | `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (through `minifactory checks`, 765 passed); five runs of `cargo test -p minifactory-cli --test cli checks::`: 14 passed each | pass |

## Commands on the final commit (f95ae05)

- `./target/debug/minifactory checks` in this repository: exit 0, `fmt passed (0.5s)`, `clippy passed (0.3s)`, `test passed (120.1s)`.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.

## Decisions where the mission left room

- An `interrupted` check that exited 0 gives `checks` exit code 1, not 0 (the review focus says an interrupt must not exit 0); otherwise the check's code as `session::exit_code` computes it. Cost if wrong: a caller expecting `run`'s exact 0 gets 1.
- Any error from `spawn_and_wait` is `not started` with its cause, since it cannot be told from a wait error without changing `session.rs` (outside touches). Cost: a rare wait failure is reported as not started.
- A check's stdin is null, so one that reads the terminal does not hang the run.
- `code` appears in JSON only for a check that exited (`passed`, `failed`, `interrupted`); a failed run adds no `error` value to the JSON.
- A check that fails prints its log tail and `log: <absolute path>` after its line; the log path in JSON is absolute.

## Assumptions that turned out false

None.

## Not done

Nothing from the checklist. Out-of-scope items were left alone as listed.

## Notebook candidates

- In a repository where `minifactory init` was not run, `/.minifactory/` is not excluded, so `.minifactory/checks/` shows as untracked after a run (`git status` in this repository after the full run). `init` excludes it; the repository's own `.gitignore` could too (outside touches).
