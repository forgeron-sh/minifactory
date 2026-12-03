# Load runs: failures, causes, fixes

Each run is `cargo test -p minifactory-cli --test cli` with 4 (`nproc`) `yes > /dev/null` loops beside it; the loops were killed at the end of each run. The load average (1 minute) was under 3 before each series started (2.87, 2.77, 2.65, 2.82, in `load-N.txt`); the 5 and 15 minute averages, and the load during the runs, were higher because MIS-0094 built and tested on the same machine at the same time.

## Aborted first attempt (`aborted-run-sigint-ignored.txt`, not one of the three)
18 tests failed, all signal tests (INT): the series had been started as a background job of a non-interactive shell, which makes SIGINT ignored, and the ignore is inherited by the binary, whose tests then wait for an interrupt that is never delivered. A fault of how the load run was launched, not of a test or the product. The series scripts now reset INT before `cargo test`; runs 1 to 3 are made that way. Not a fix to any test: a test run from a shell that ignores INT fails by construction.

## Run 1: 1 failure
`pipe::version_into_a_closed_stdout_exits_1_without_a_panic` (exit 0, expected 1). This is NB-0324.

## Run 2: no failure

## Run 3: 1 failure
`pipe::help_into_a_closed_stdout_exits_1_without_a_panic` (exit 0, expected 1). Same cause as run 1, another test of the file.

## Cause of the two failures (NB-0324), not fixed here
`run_closed` of `tests/cli/pipe.rs` makes the pipe with `Command::spawn` and drops the read end afterwards. Another test's child, forked by a parallel test thread between the pipe's creation and its own `exec`, holds a copy of the read end until it execs, so the pipe is not closed when the binary writes: the write succeeds and the binary exits 0. Under load the window between fork and exec is long. It is a fault of the test, not of the product (`usage` and `output::print` of `main.rs` return a failed write as code 1).

Fix, shown to work: make the pipe with `std::io::pipe()`, drop the read end, and probe the write end until a write fails with a broken pipe, then give it to the child as its stdout or stderr. The patch is `pipe-fix.patch`; with it, a fourth run passes entirely (`run-4-with-pipe-patch.txt`, `load-4-with-pipe-patch.txt`).

`tests/cli/pipe.rs` is not in the `touches` of MIS-0113 and is not one of the twelve files, so the patch is not applied (CLAUDE.md: needing a file outside the touches is a reason to stop). Run 3 therefore does not pass entirely, and the mission reports that. The three deadlines and the two new tests are not involved in any failure.

## Failures of the twelve files
None in runs 1 to 3: the deadlines of milestone 1 are all the change for NB-0146 and NB-0183.

## Update: NB-0324 fixed, run 3 redone
The `pipe-fix.patch` was applied to `tests/cli/pipe.rs` once the human added the file to the touches (commit a38cc19). Run 3 was redone with every fix in place: `run-3.txt`, 992 passed, 0 failed (load before the series 2.88). The earlier run 3 is kept as `run-3-before-pipe-fix.txt`; `run-4-with-pipe-patch.txt` is the same code as the new run 3 and is not one of the three.
