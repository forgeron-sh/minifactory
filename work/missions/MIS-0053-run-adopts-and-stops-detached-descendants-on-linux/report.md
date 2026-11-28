# MIS-0053 report

On Linux, `run --timeout` (and `checks`, which share `spawn_and_wait`) now sets the process as a child subreaper before it spawns a timed session, stops the group as before, then stops and reaps every adopted child: TERM, the grace, KILL, scanning again until none is left. Without a deadline nothing is set. Final code commit: `54d167c219bb25381227abacfa3e9be62ac3035e` (the review fix, below); a report-only commit follows it. Nothing outside `touches` changed; `Cargo.toml`, `Cargo.lock` and `run.rs` are untouched.

## Checks on the final commit

- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: pass (305 + 413 + 270 + 247 + small suites, 0 failed; 1 ignored, pre-existing).
- The `children` tests run three times in a row: 16 passed each time.
- `cargo check -p minifactory-cli --target x86_64-pc-windows-gnu`: passes. It ran online: the target was not installed here, and `--offline` fails to resolve in this container, so I installed the target with `rustup target add`.

## Checklist, line by line

Each line names its test and the output observed on `54d167c`. Timed cases show the `say` line of the child process the test reads.

1. `/proc/<pid>/stat` parsing: `proc_stat_reads_state_parent_group_and_start_of_a_plain_name ... ok`, `proc_stat_reads_after_the_last_parenthesis_of_a_name_that_holds_some ... ok`, `proc_stat_reads_a_name_with_spaces_and_a_closing_parenthesis ... ok`, `proc_stat_gives_none_for_text_it_cannot_read ... ok`.
2. Subreaper while timed, not untimed, cleared after (`during` is read in `tick`, `after` once the call returned):
   - `Exited during=true after=false` (`a_timed_session_that_exits_in_time_*`);
   - `TimedOut during=true after=false` (`a_timed_session_that_times_out_*`);
   - `Exited during=false after=false` (`an_untimed_session_never_runs_under_a_subreaper`).
3. Failed set (`a_subreaper_that_cannot_be_set_*`): stderr is exactly `minifactory: cannot set the child subreaper, so a descendant of the session that leaves its group is not stopped at the timeout: Operation not permitted (os error 1)`; stdout `TimedOut group_gone=true after=false`.
4. `setsid` and `set -m` descendants, gone at once: `TimedOut gone=true ms=1052` and `TimedOut gone=true ms=1029`.
5. TERM ignored: `TimedOut gone=true ms=3067` (between 3000 and 8000). Nested: `TimedOut gone=true ms=1073`.
6. Orphan inside the group: `TimedOut gone=true ms=1034` (under 2500).
7. Other thread's child: `TimedOut wait=Ok(true)`.
8. No deadline: `Exited alive=true`.
9. Binary test `run_detached::the_timeout_stops_a_descendant_that_left_the_group ... ok` (`run` exit non-zero, one `timed out after 1 second` line, descendant gone within 5 s).
10. Help: `run_detached::the_help_of_the_timeout_says_where_a_detached_descendant_outlives_it ... ok`; `minifactory run --help` shows "On Linux a descendant that leaves the group is stopped too; on macOS and Windows such a descendant can outlive the timeout". `cli.rs` diff: +3/-1, the doc comment only.
11. Existing tests pass unchanged: `cargo test --workspace` passes, 0 failed. The only edit to an existing test helper is that `child` calls a new `child_with` that takes the stderr setting.
12. Windows check: passes (see above). Subreaper and `/proc` uses are under `cfg(target_os = "linux")`, apart from the pure parser (`any(linux, test)`).

## Review round 1, note 3: a non-Linux unix test build

The reviewer found three warnings on a non-Linux unix target: unused `Duration`, `Instant`, `CODER` and `PROMPT` in `tests/cli/run_detached.rs`, and an unused `fail_next_subreaper`. Fixed in `54d167c`: those imports are under `cfg(target_os = "linux")`, and `fail_next_subreaper` and its thread-local are under `cfg(all(test, target_os = "linux"))`. `cargo clippy -p minifactory-cli --all-targets --target x86_64-unknown-freebsd -- -D warnings` (target added with `rustup`) now ends with `Finished`, no warning. On Linux, clippy over the workspace is clean and `session::` (30) and `run_detached` (2) pass.

## Old-code run

- Unit tests: on the tests-only commit (`2c4b05d`), five of the milestone 3 tests failed: `setsid`, `set -m`, TERM ignored, nested, and the orphan test. The failures were `gone=false` or a time over 2.5 s.
- Binary test: in a separate worktree on the old `session.rs`, `the_timeout_stops_a_descendant_that_left_the_group` fails: the process stayed running, state `S`, same start time.
- Three tests pass on the old code by design: the other thread's child, the untimed session, and the untimed subreaper case. The two subreaper tests with a deadline and the failed-set test failed before milestone 2.
- The orphan test (e) also fails on the old code here, because init in this container reaps an orphan slowly (the call took 3.0 s). On a system whose init reaps at once, it passes on both.

## Rulings

- The warning is one line: `cannot set the child subreaper, so a descendant ... is not stopped at the timeout: <cause>`. A failure to clear it on drop is a second line of its own; it cannot be provoked on a real kernel and is untested.
- An adopted child that is still not reaped one grace after KILL is an error (`NotWaited`), not an endless wait. A process held by the kernel would otherwise hang `run`.
- The sweep excludes the session's own leader (`spawn_and_wait` waits for it), and takes any child whose group is not `run`'s own. A timed `checks` check that spawns another child of the process in its own group would be taken as adopted: accepted, as the mission says for one-at-a-time sessions.

## Notebook candidates

- The `git` of the push thread is protected only by its group. A future child of the process that starts its own group would be swept at a timeout.
