# SPK-MIS-0106: slow transport set after init

Prototype: commit on `spike-0106-local` (diff `73763d5..HEAD`, 10 insertions, 4 deletions in run.rs, run_push.rs, run_sessions.rs). Every `with_ssh_authority`/`with_slow_authority`/inline setup: `core.sshCommand = false`, `init --authority origin`, then the slow transport.

## Tests, each run alone (`cargo test -p minifactory-cli --test cli -- --exact <name>`, `finished in`)

Load (1-min avg) at start of each run is 2.2-6.2 before and 3.2-6.2 after (two other spikes running); the times are sleep-bound so load barely matters.

| test | N | before | after | saved | expected 2xN | still fails when the 10 s bound is broken |
|---|---|---|---|---|---|---|
| run::a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code | 60 | 130.18 | 10.23 | 120 | 120 | yes (100.4 s, assert `started.elapsed() < 20 s` at run.rs:1694) |
| run_push::a_push_that_never_answers_holds_run_at_most_ten_seconds_at_the_end | 60 | 130.23 | 10.20 | 120 | 120 | yes (`run took 100.1s`, run_push.rs:213) |
| run_push::an_agent_hanging_under_a_timeout_gets_term_on_time_during_a_slow_push | 6 | 24.20 | 12.23 | 12 | 12 | not run |
| run_push::an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once | script (6) | 11.76 | 11.67 | 0.1 | n/a | not run |
| run_sessions::the_end_save_is_made_while_a_long_push_runs | 8 | 44.20 | 28.32 | 16 | 16 | not run |
| run_sessions::a_folder_is_saved_while_running_whatever_the_pusher_does | 3 | 24.44 | 18.46 | 6 | 6 | not run |
| run_sessions::a_slow_creation_push_does_not_time_out_an_agent_that_exits (MISSED) | 3 | 16.23 | 10.15 | 6 | 6 | not run |
| run_sessions::an_agent_that_exits_during_a_heartbeat_push_ends_exited (MISSED) | 3 | 17.81 | 11.63 | 6 | 6 | not run |
| run_sessions::a_slow_authority_still_lets_the_timeout_stop_a_hanging_agent (MISSED) | 3 | 18.31 | 12.13 | 6 | 6 | not run |

All nine pass after the change. Break used for the two 130 s tests: `LAST_PUSH` in crates/minifactory-cli/src/run.rs:46 from 10 s to 100 s (scratch, reverted, never committed). Both failed after 100 s, so each still proves the bound. (The breaking check was asked for the two only.)

## Whole `cli` binary (985 tests pass, 1 ignored), same binary built at base tests vs prototype tests

Run with `RUSTC_BOOTSTRAP=1 <bin> -Z unstable-options --report-time --format json` from `crates/minifactory-cli`. Wall is the suite event's `exec_time`, the same figure as the `finished in` of `cargo test`; I did not run a second plain `cargo test` pass. "CPU" below is the sum of the per-test `exec_time`, i.e. summed test time (sleep included), not process CPU.

| | before | after | change |
|---|---|---|---|
| wall (suite exec_time) | 256.7 s | 191.1 s | -65.6 s |
| sum of test times | 1023.9 s | 754.4 s | -269.5 s |
| tests >= 10 s | 17 | 17 | 0 |
| load avg 1/5/15 at start | 0.02 / 0.40 / 1.69 | 2.89 / 2.10 / 2.13 | |
| load avg at end | 2.89 / 2.10 / 2.13 | 3.48 / 3.25 / 2.62 | |

Sum of the nine tests: 416.1 s to 146.6 s. Measured saving 269.5 s over nine tests; predicted 2xN sum over the same nine is 292 s (the heartbeat test saves 0, below). The 22 s gap is test-time noise under load on tests that were in the same sums (each of the nine matches its 2xN to 0.1-0.3 s alone, see the table).

Note: the binary must be run with `CARGO_BIN_EXE_minifactory` and `CARGO_MANIFEST_DIR` set, and with SIGINT/SIGHUP not ignored (a plain `nohup`/`&` background run makes 19 signal tests fail: the shell sets SIGINT to ignored). Run it in the foreground or via `cargo test`.

## Verdict

The mission has the claimed effect on the two 130 s tests (130 s to 10.2 s, under its 20 s line) and on the savings it names: about 270 s measured of the "about 280 s". The whole binary's wall drops 65.6 s, because the two 130 s tests no longer set the floor; the saving is smaller than the sum because the tests ran in parallel on 4 cores. The mission is wrong or incomplete on four points:

1. **A wrong count: nine tests, not six.** `with_slow_authority` in run_sessions.rs (line 400, 3 s, used by three tests) has the same setup and is not covered by the grep `with_ssh_authority(&` or by `core.sshCommand` in run.rs alone. Its three tests are listed above. run_sessions.rs is already in touches, so only the wording and checklist change. The 'six' of the objective, milestone and fourth line should read nine, and milestone 1 should name three helpers (`with_ssh_authority` x2 and `with_slow_authority`) plus the inline run.rs setup.
2. **`run_push::an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once` saves nothing** (11.76 to 11.67 s). It uses a counter script as transport: only the first counted push is fast and `init` does one counted call, so `init` never waited. It still reaches `with_ssh_authority` (it is one of the five grep hits), so the checklist line 2 ("at least 2xN less" for each) cannot be proven for it. Say it is unchanged, or exclude it. It still passes with the pushes count `"2"` assertion unchanged.
3. **Checklist line 2 "3, 6 or 8 second" tests**: with the line corrected, the 8 s test remains at 28.3 s and the 6 s and 3 s ones at 11-18 s, so DEC-0096's "under 10 s" is not met by most of the nine. Only the 3 s `a_slow_creation_push...` (10.15 s) and the two 60 s ones (10.2 s) are near it. The mission does not claim 10 s except in the 20 s line, but the budget of DEC-0096 would be over for them; the review should name why (the run's own timeout/heartbeat is the behaviour) or MIS-0106 should shorten those transports as well.
4. **Line 4, breaking check, can be proven** for both 130 s tests with `LAST_PUSH` in src/run.rs:46 (note: a source file outside the mission's touches, edited only in a scratch copy as the line says). The term test fails on its `< 20 s` elapsed assertion after 100 s, not on a message, so the failure takes 100 s each to show. Say the scratch value (100 s) so the run is bounded. The line says "each of the six tests still fails when broken", but only the two are asked: the other seven are not checked here.

Also the claim "each take under 20 s ... by `--report-time` in the report": `--report-time` is a nightly flag; the coder needs `RUSTC_BOOTSTRAP=1` and the binary path from `cargo test --no-run`, and the env vars above. The `finished in` of `--exact` alone is simpler and gives the same figure.

## Other tests that wait on a fake authority's sleep in setup

None found. In `tests/cli/`, `sleep` inside a transport (`core.sshCommand`) occurs only in the nine above. `init --authority origin` elsewhere (clean.rs, logs.rs, merge.rs, orchestrate.rs, run_push.rs `logged_authority`, run.rs:2101, run_sessions.rs:316 and `with_authority`) uses a local bare repository or a path that does not exist, both fast. Authority hooks that sleep (run_sessions.rs:1157 `sleep 2` pre-receive, sync.rs:610 `sleep 3` update hook) are installed after `init`, inside the step under test.

## How the reviewer should measure

At the base and at the branch, build with `cargo test -p minifactory-cli --test cli --no-run`, then from `crates/minifactory-cli` run each named test alone (`cargo test -p minifactory-cli --test cli -- --exact <name>`) and compare `finished in`; do not run it detached with nohup. For the binary, run the printed path with `RUSTC_BOOTSTRAP=1 ... -Z unstable-options --report-time --format json` in the foreground, then sum `exec_time` of `ok` test events and read the suite event. Judge the sum (270 s expected), not the wall time, which depends on core count and the other long tests (wall moved 256.7 to 191.1 here, with other builds sharing the machine). Note the load at each measure.
