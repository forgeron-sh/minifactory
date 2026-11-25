Complete: 4 of 4 checklist lines with tests or commands, plus the report line; format, lint and tests pass on 8733fe9.

Started 2026-11-25T15:52Z, finished 2026-11-25T15:56Z.

## What was built

Milestone 1. In `main.rs`, `usage` writes through a locked stdout handle and returns 1 on a write error, 0 otherwise. `fail` writes its stderr line through a new helper `say` and, with `--json`, its value through a stdout handle; a write error on stdout returns 1, which is the code a failure already has. The warnings and failure line of `print` also go through `say`. `say` drops a stderr write error with `.ok()`. New end-to-end tests in `tests/cli/pipe.rs`, registered in `tests/cli/main.rs`.

## Checklist

| Line | Tests / command | Evidence |
| --- | --- | --- |
| help and --version, stdout closed, exit 1, no panic | `pipe::help_into_a_closed_stdout_exits_1_without_a_panic`, `pipe::version_into_a_closed_stdout_exits_1_without_a_panic` | fail on the old code with exit 101, pass after |
| failure with stderr closed; failure with --json and stdout closed | `pipe::a_failure_into_a_closed_stderr_exits_1_without_a_panic`, `pipe::a_json_failure_into_a_closed_stdout_exits_1_without_a_panic` | old code: 101 on both; now 1 |
| Preserved behaviour | `pipe::help_with_both_streams_open_exits_0_and_prints_the_help`; existing tests unchanged | exit 0, help text with Usage and subcommands, empty stderr. It passed on the old code, as a guard. The text itself is unchanged because only the write path changed. |
| no print macros in main.rs | `grep -nE '\b(e?print(ln)?!)' crates/minifactory-cli/src/main.rs` | prints nothing |
| fmt, clippy, tests | commands below | all pass |

## Commands on the final commit (8733fe9)

- `cargo fmt`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: all pass; the CLI binary's end-to-end suite has 145 tests, 5 of them new.

## Tests run against the code before the change

Tests commit 6f5d1cb run on the old `main.rs`: 4 new tests fail (exit 101 instead of 1), 1 passes (the preserved-behaviour guard). I ran them before writing the code, in the same tree, not in a separate worktree.

## Commits that changed tests

None changed an existing test. Only new tests and one new module line in `tests/cli/main.rs`.

## Decisions where the mission left room

- Closed pipe: a real pipe with the read end dropped before the binary runs. A shell (`sh -c 'read _; exec "$0" "$@"'`) holds the binary back until the test has dropped the read end, then execs it, so the test has no race. Closing the file descriptor instead would not do: Rust's stdout ignores EBADF. Cost if wrong: none beyond needing a POSIX shell; the module is not gated on `cfg(unix)`, like the other tests that spawn `git`, but `run.rs` is gated, so this may need the same gate on Windows.
- Closed stderr in a failure: exit 1, nothing reported, as the mission says.

## Assumptions that turned out false

None.

## Not done, and why

Nothing from the mission. NB-0057 is settled by this change; the reviewer proposes it `fixed`, I did not edit it.

## Notebook candidates

- `tests/cli/pipe.rs` needs a `cfg(unix)` gate if the suite is ever run on Windows, as `run.rs` has (commit 8733fe9).
