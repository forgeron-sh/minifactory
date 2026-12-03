# Report, MIS-0113

Blocked: run 3 of the load runs does not pass entirely. `pipe::version_into_a_closed_stdout_exits_1_without_a_panic` (run 1) and `pipe::help_into_a_closed_stdout_exits_1_without_a_panic` (run 3) failed. The cause is in `tests/cli/pipe.rs` (NB-0324), which is outside the touches; the fix works (a fourth run passes entirely) and is in `load-runs/pipe-fix.patch`, not applied. Question: apply it (add `pipe.rs` to the touches), then run 3 is redone.

Final commit: d78bda9 on `mis-0113` (plus the commit that adds this report). Not pushed.

## What was done
- `wait_with_deadline` and `output_with_deadline` in `tests/cli/common.rs`; `WAIT` (60 s) is the usual deadline. The helper takes a `Child` or a `&mut Child`, reads both pipes into shared buffers, kills the child and its group when it leads one, and panics with the label and what was read. 28 waits go through it (the `logs.rs` one keeps its 20 s, `view.rs` its 10 s); 11 `output()` calls on `assert_cmd::Command` take `.timeout(WAIT)` (which kills the child, not its group) and 3 on `std::process::Command` go through `output_with_deadline`.
- Polling loops: all had deadlines already but the stand-in `gate` of `orchestrate.rs`, which now exits 99 after 60 s. The `hang` and `int` stand-ins of `run_push.rs` loop at most 60 s too (a ruling: not polling, but they would outlive a killed test).
- `session.rs`: `sweep` calls `sweep_with(grace, group_alive, adopted, stop_found)`; the only signature change is private.
- Two unit tests of `sweep_with` and the end-to-end test of NB-0213.
- NB-0146, NB-0167, NB-0183, NB-0193, NB-0213 are `fixed` with their dispositions; NB-0187, NB-0268 unchanged.

## Checklist
1. No unbounded wait: `grep -n "wait_with_output()\|\.wait()\|\.output()"` over the twelve files lists only 11 `.output()` lines, each preceded by `.timeout(WAIT)` (orchestrate.rs 271, 289, 946, 966; orchestrate_queue.rs 54, 505; run.rs 204, 227, 830, 1992; run_push.rs 480). `gate` exits 99 after 60 s.
2. Helper tests: `common::deadline_tests::a_child_that_never_ends_is_killed_with_its_group_and_its_output_is_in_the_panic` and `a_child_that_ends_in_time_gives_its_output_and_code`; both failed with the helper declared and not written (commit 64cebc8), pass now. A third test covers `output_with_deadline`. Linux only (they read `/proc`).
3. `session::tests::a_child_adopted_while_the_group_is_quiet_is_waited_for_and_stopped` failed with the stub (left `[]`, right `[Pid(4000000)]`) and with the grace made `Duration::ZERO` (same output); it passes. `a_group_that_stays_quiet_for_the_grace_is_left_alone` guards the preserved behaviour.
4. `run_sessions::an_end_that_cannot_take_the_lock_in_ten_seconds_is_recorded_alone_with_one_warning`: `Exited { code: 5 }`, no log ref (set of ref names unchanged), one `cannot keep the log of SES-0001` line, the lock free afterwards, the deadline 20 s. It passed on the first run of the existing code (it proves preserved behaviour, as the milestone says). Ruling: the test removes the coder's drive folder, because a drive that exists is saved before the end and that save waits for the lock for 10 s as well, so the run would last over 20 s with the lock held throughout.
5. Load runs: `load-runs/run-1.txt` to `run-3.txt`, `causes.md`. Run 1 and run 3 each failed one `pipe` test, run 2 passed. No test of the twelve files failed. Run 3 does not pass: see the first line. No duration assertion was raised, no assertion changed. The load average (1 min) before each series was 2.87, 2.77, 2.65; MIS-0094 was building at the same time, so the load during the runs was above that (5 to 11). A first attempt (`aborted-run-sigint-ignored.txt`) failed 18 INT tests because the series had been started as a background job, which ignores INT: a fault of the launch, not counted. All busy loops were killed after each series (`pgrep yes` empty).
6. Notes: see above; verified by `grep -H '^status\|^disposition'`.
7. Preserved behaviour: no assertion changed, only waits (and the `gate` and `run_push` stand-ins). `git diff --stat d0afe08` lists only files in the touches and the mission folder, plus nothing else (`pipe.rs` is untouched).
8. NB-0213 test alone: 11.256 s (`--report-time`). It is the only test added over 10 s.
9. fmt, clippy and `cargo test --workspace --no-fail-fast` pass: `notes/checks.md` (992 cli, 682 unit, 702 model, 422 store, all passed).

## Doubts
- A test run from a shell that ignores SIGINT fails all INT tests; not in scope.
- `.timeout` on `assert_cmd` calls kills the child only, not its group.
- NB-0324 (open) is the same as the `pipe` failures; its note was left for the orchestrator.
