Complete: 6 of 6 checklist lines covered; format, lint and tests pass on e092c34 (see `notes/checks.md`). One caveat in "Assumptions": the whole-binary series under load is green for the target test, not for the binary.

## What was built

One test changed, in `crates/minifactory-cli/tests/cli/checks.rs`: `an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130`. It sends SIGINT with `rustix::process::kill_process` (no Cargo change). It loops until 5 rounds are counted (at most 200 rounds, 20 s). A round is skipped and counted apart when the second check's start marker existed before the signal was sent, or (ruling below) when the marker exists and the summary calls the second check interrupted. Counted rounds assert exit 130, `interrupted` on stdout, no second start and no later check. After the loop the test fails if fewer than 5 rounds were counted, with a message that names the count. Commits: b8d2c9b (in-process signal, skip by marker), e092c34 (skip by summary).

## Checklist

Load for every series: four busy loops (`for i in 1 2 3 4; do (while :; do :; done) & done`) plus the two other coders' builds (load average 5 to 16, shown by `uptime` before and after each series). Base is 89992d9, new is e092c34. "Alone" is the test binary run directly with the test name as filter, one test per process.

| line | proof | evidence |
|---|---|---|
| loaded series, alone, 20 runs | script `series.sh`, filter `checks::an_interrupt_just_after` | base: 2 failures of 20 (rounds 10 and 6, "check second interrupted", second=true); new: 0 of 20 (twice; once at b8d2c9b, once at e092c34); load 5.8 to 14 |
| loaded series, `checks::` module, 5 runs | same | base: 1 failure of 5 (run 2); new: 0 of 5 at e092c34, module 1.6 s |
| loaded series, whole `cli` binary, 3 runs | same | base: 3 failures of 3, each `an_interrupt_just_after...` (plus `run::a_run_stopped_right_after_its_end_has_already_kept_the_log` in 2 of them); new: 2 passes of 3, the third failed only on that `run::` test, not on the interrupt test. Load 6 to 16. |
| the test fails when the product starts a check after an INT | scratch copy, not committed, of `checks.rs` with both guards removed: `if !passed { break; }` of `run_all` turned off and `if let Some(code) = stop()` of `run_one` turned off | 4 rounds fail: `check first interrupted / check second passed 5.0s / check third passed`, exit 256, second=true later=true; test 20.4 s. Removing one guard alone does not fail it (spike), so the two were removed together. Scratch deleted. |
| fewer than 5 counted rounds fails with the count | scratch copy with `started_before_the_signal = true` | `only 0 rounds counted of 5: the second check had already started in 200 rounds, so the interrupt was not tested`, 8 s. Scratch deleted. |
| under 10 s alone | `finished in` | 0.15 s idle, 0.20 to 0.27 s loaded |
| fmt, clippy, workspace tests | `notes/checks.md` | all pass, 985 passed 1 ignored in `cli` |

## Decisions where the mission left room

Ruling: a round is also skipped when the marker exists after the run and the summary says `check second interrupted`. Why: with only the marker read, the first whole-binary run under heavier load (load 11) failed 2 of 5 rounds ("check second interrupted 5.1s" and "0.0s"): the test thread was descheduled between reading the marker and sending the signal, so the second check had started before the signal, which DEC-0026 allows. A second check reported interrupted was running when the signal reached `checks`. A second check that started after the signal is reported `passed` (shown by the guards-removed run), so the test still fails on it. Cost if wrong: a product that starts a check after the INT and then also reports it interrupted would go unnoticed; the product has no such path (a check started after the INT does not get the signal).

## Assumptions that turned out false

The whole-binary series is not a clean 3 of 3 for the binary: `run::a_run_stopped_right_after_its_end_has_already_kept_the_log` (`run.rs:2211`, left None, right Some("output\n")) failed in 1 of 3 new runs and 2 of 3 base runs under this load. It is outside this mission's touches.

## Not done

Nothing of the checklist. `notes` for the notebook note NB-0304 are left to the orchestrator.

## Notebook candidates

`crates/minifactory-cli/tests/cli/run.rs:2211`, `run::a_run_stopped_right_after_its_end_has_already_kept_the_log`: fails under load (3 of 6 whole-binary runs here), same family of timing flakes.
