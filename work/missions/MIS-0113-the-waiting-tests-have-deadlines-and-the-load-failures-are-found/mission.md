+++
id = "MIS-0113"
title = "Waits and load: every test that waits on a child has a deadline, the load failures are found, and the sweep's grace and the end behind the lock have tests"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0026", "DEC-0034", "DEC-0044"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0053-answers-to-the-open-notebook-questions.md",
  "work/decisions/DEC-0044-a-session-end-and-its-log-are-one-write.md",
  "work/decisions/DEC-0066-a-test-has-a-time-budget.md",
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-cli/tests/cli/logs.rs",
  "crates/minifactory-cli/tests/cli/view.rs",
  "crates/minifactory-cli/tests/cli/pipe.rs",
  "work/notebook/NB-0324-version-into-a-closed-stdout-exited-0-once-under-load.md",
]
touches = [
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
  "crates/minifactory-cli/tests/cli/checks.rs",
  "crates/minifactory-cli/tests/cli/logs.rs",
  "crates/minifactory-cli/tests/cli/merge.rs",
  "crates/minifactory-cli/tests/cli/orchestrate.rs",
  "crates/minifactory-cli/tests/cli/orchestrate_queue.rs",
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-cli/tests/cli/run_detached.rs",
  "crates/minifactory-cli/tests/cli/run_push.rs",
  "crates/minifactory-cli/tests/cli/run_resume.rs",
  "crates/minifactory-cli/tests/cli/run_screen.rs",
  "crates/minifactory-cli/tests/cli/run_sessions.rs",
  "crates/minifactory-cli/tests/cli/view.rs",
  "crates/minifactory-cli/tests/cli/pipe.rs",
  "work/notebook/NB-0324-version-into-a-closed-stdout-exited-0-once-under-load.md",
  "work/notebook/NB-0146-four-signal-tests-failed-once-under-load.md",
  "work/notebook/NB-0167-the-sweep-s-quiet-grace-has-no-test.md",
  "work/notebook/NB-0183-signal-tests-failed-once-under-load.md",
  "work/notebook/NB-0193-a-mid-run-validation-test-waits-without-bound.md",
  "work/notebook/NB-0213-the-end-may-wait-ten-seconds-behind-the-lock.md",
]
drives = []
+++

## Objective

Five notes of `work/notebook/` describe weak spots in the tests of `run` and its sessions: signal and validation tests that wait on a child without a deadline and failed once under load (NB-0146, NB-0183, NB-0193), the sweep's quiet grace that no test covers (NB-0167), and the end of a session that falls back to an end alone, without its log, when the store lock is held past the 10 s wait, which only a probe has shown (NB-0213). After this mission every wait on a spawned child in twelve files of `tests/cli/` goes through one helper with a deadline that kills the child and keeps its output, the whole `cli` test target has been run three times under load with each failure's cause named and fixed, and the sweep's grace and the end behind the lock each have a test. The reviewer observes it by the helper's own test, the load-run outputs, the two new tests, and the note files. This mission replaces milestone 1 of MIS-0096 (now `problem`), which MIS-0114 and MIS-0115 carry the rest of. It runs after MIS-0092, which changes `orchestrate.rs` and adds `tests/cli/orchestrate_steward.rs` that reuses the stand-in agent of `tests/cli/orchestrate.rs`: the coder starts from the base once MIS-0092 is merged and reads its diff first. It does not depend on MIS-0114 or MIS-0115.

## Scope

**Out of scope.**
- NB-0187 (a background descendant loses its output): what `run` does with a descendant that outlives its agent (wait for it, stop it, or keep forwarding) is a design no decision settles.
- Changing the store's lock or its 10 s wait: MIS-0107 made the wait a setting of the store, which no CLI option reaches (see Notes, time budget). The product code of this mission is `session.rs` only, to inject the probes of `sweep`.
- Bounding the waits of the test files outside the twelve of milestone 1: ten other files of `tests/cli/` hold 15 `.wait()` or `wait_with_output()` calls (`boundary.rs` 2, `diff.rs` 1, `init.rs` 4, `initiatives.rs` 2, `pipe.rs` 1, `race.rs` 1, `review.rs` 1, `sync.rs` 1, `worktree.rs` 2), and the `git hash-object` pipe of `expected_hash` in `common.rs` (line 585) is the 16th; they wait on git or on a short command, and no note names them. `tests/cli/orchestrate_steward.rs` (MIS-0092) is not among the twelve either: its waits are MIS-0092's.
- Rewriting the tests of `checks.rs` and `view.rs` that MIS-0108 (NB-0304) and MIS-0109 (NB-0302) already bounded: they are checked, not rewritten.
- NB-0268 (`run::a_run_stopped_right_after_its_end_has_already_kept_the_log`, flaky, a unit test of `run.rs`, not in `touches`): see Notes.

**Accepted risks.**
- A flaky test that does not fail in the three load runs keeps only its deadline: a cause that never shows cannot be fixed.
- The test of NB-0213 takes about 11 s, over the 10 s budget of DEC-0066: accepted by the human, with the reason in Notes. The reviewer lists it with its measured time and does not block on it.
- A load run is one machine's load: a failure that needs another load shape does not show. Bounded to the three runs of milestone 3.

**Review focus.**
- A wait with no deadline left in the twelve files, or a deadline raised where the test asserts a duration (milestone 1).
- The helper kills the child's whole process group when the child leads one, and the panic message holds the label and both outputs read so far (milestone 1).
- The `sweep` test fails with the grace made zero (milestone 2).
- The end behind the lock: `Exited`, no log ref, one warning, in under 20 s (milestone 2).
- A failing load-run test fixed by weakening an assertion instead of removing its cause (milestone 3).

## Milestones

1. **Every wait on a spawned child has a deadline and keeps its output, tests first.** One helper in `tests/cli/common.rs`, `wait_with_deadline`, takes the child, the test's label and the deadline. On expiry it kills the child, and its process group when the child leads one (`process_group(0)`; `rustix::process::kill_process_group`, already a dev-dependency, as `sync.rs` uses it), and panics with the label and the stdout and stderr read so far; before the deadline it returns the child's `Output`. The `wait` of `tests/cli/logs.rs` (exists) is the pattern, but it panics after 20 s and leaves the child running. In `checks.rs`, `logs.rs`, `merge.rs`, `orchestrate.rs`, `orchestrate_queue.rs`, `run.rs`, `run_detached.rs`, `run_push.rs`, `run_resume.rs`, `run_screen.rs`, `run_sessions.rs` and `view.rs`, each of the 28 `wait()` and `wait_with_output()` calls goes through it. `output()` runs its child to the end with no deadline, so each of the 14 `output()` calls (each runs the binary, an agent or a test binary, none runs `git`) goes through `output_with_deadline`, a second helper of `common.rs` that takes a `std::process::Command`, spawns it with piped output and waits through `wait_with_deadline`; a call on an `assert_cmd::Command` (the ones with `write_stdin`) sets that command's own `timeout` instead, which kills its child, and the report names each. Every polling loop has a deadline; the stand-in agent's `gate` loop in `orchestrate.rs` exits with code 99 after 60 s. A poll's deadline may rise to 60 s; a duration the test asserts as behaviour (`waited < 1 s`) stays as it is. Tests of the helper, written first and failing before it exists: a child that sleeps forever panics with its label and its captured output within the test's 1 s deadline, and the child and a grandchild of its group are gone afterwards; a child that exits in time returns its output and code. Closes NB-0193. Leaves the sweep and the end behind the lock to milestone 2, and the load runs to milestone 3.

2. **The sweep's grace and the end behind the lock have their tests, tests first.** In `session.rs`, `sweep` (Linux only; it reads `/proc` through `adopted` and the group through `test_kill_process_group`, and has one caller, in `session.rs`) gains injected probes as `stop` has its closures (exists, reuse). A unit test where the group is not empty, no adopted child is found, and a child is adopted after the group has been quiet for less than the grace: `sweep` waits and stops it; it fails with the wait made zero. In `run_sessions.rs`, an end-to-end test holds the store lock through the agent's exit, following `run_records_heartbeats_while_another_process_holds_the_lock_and_its_end_after` (exists): the end is recorded alone, `Exited`, with no log ref, with one warning naming the log, and `run` returns within 20 s (the helper of milestone 1, with a 20 s deadline). Closes NB-0167 and NB-0213. Leaves the load runs to milestone 3. If the injected probes need a change to the signature of a function called from another file, stop and say so in the report.

3. **The load failures are found or ruled out.** Run the whole `cli` test target (`cargo test -p minifactory-cli --test cli`) three times, one after another, with `nproc` busy loops (`yes > /dev/null`) beside it, each output kept in `load-runs/` of this mission's folder (`run-1.txt` to `run-3.txt`). For each test that fails in a run, `load-runs/causes.md` names the test, its cause and its fix; the fix removes the cause and never weakens or removes an assertion, and never raises a deadline where the test asserts a duration. The fixes are made between the runs, and run 3 happens with every fix in place: it must pass entirely. A failure whose cause is in the product and whose fix is outside `touches` stops the mission. When no test fails in any run, `causes.md` says so and the deadlines of milestone 1 are all the change. The proof is the three outputs and `causes.md`. Closes NB-0146 and NB-0183. If run 3 still fails after the fixes, stop and say so in the report.

## Checklist

- [ ] In the twelve test files named in milestone 1, no `wait()`, `wait_with_output()` or `output()` remains outside `wait_with_deadline`, `output_with_deadline` and the `timeout` of an `assert_cmd::Command`, and every polling loop has a deadline; the `gate` stand-in exits 99 after 60 s. Shown by `grep -n "wait_with_output()\|\.wait()\|\.output()"` over those files, listed in the report with its output, and by the helper's tests.
- [ ] `wait_with_deadline` given a child that sleeps forever and a 1 s deadline kills it and its group's grandchild and panics with the label and the captured stdout and stderr; given a child that exits in time, it returns its output and code. Shown by two tests of the helper in `common.rs`, each failing before the helper exists.
- [ ] `sweep` waits its grace before returning when the group is not empty and no adopted child is found yet, and stops a child adopted during that wait. Shown by a unit test in `session.rs` that fails with the wait made zero.
- [ ] With the store lock held through the agent's exit and past 10 s, `run` records the end `Exited` with no log ref and one warning naming the log, in under 20 s; the lock is released afterwards and no other ref of the session changed. Shown by an end-to-end test in `run_sessions.rs`.
- [ ] The three load runs are in `load-runs/`; each test that failed in one has its cause and its fix in `causes.md`; run 3 passes every test of the target; no assertion of a duration was raised. Shown by the three outputs, `causes.md` and `git diff` of the test files.
- [ ] NB-0146, NB-0167, NB-0183, NB-0193 and NB-0213 each have `status = "fixed"` and a `disposition` naming MIS-0113, and ` (DEC-0053)` for NB-0146, NB-0183 and NB-0193; NB-0187 and NB-0268 are unchanged. Shown by `grep -H '^status\|^disposition'` over the five and the two.
- [ ] Preserved behaviour: every existing test of the twelve files passes with its assertions unchanged; only its waits changed. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] The report gives the measured time of the NB-0213 test (`--report-time`, alone), and that test is the only one this mission adds that exceeds 10 s. Shown by the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Start.** MIS-0092 changes `orchestrate.rs`, `docs/getting-started.md` and adds `tests/cli/orchestrate_steward.rs`, whose stand-in agent is the one in `tests/cli/orchestrate.rs` that milestone 1 edits. Start once it is merged, from the base, and read its diff first. If MIS-0114 is merged before this mission, the tests that launch `run --launch` by hand set the launch variable through the helper MIS-0114 adds to `common.rs`, and the new test of milestone 2 does the same; if it is not, the test launches by hand as `CODER` does today and MIS-0114 adapts it. MIS-0114 and MIS-0115 touch the same test files for other lines (see the last section): whichever merges second rebases and keeps both.

**Why the context entries are there.** DEC-0053 answers NB-0146, NB-0183 and NB-0193: signal tests that wait get a deadline, and those found timing-sensitive under load are made to pass under load without weakening what they assert; its other rows belong to MIS-0114 and MIS-0115. DEC-0044 is the end and its fallback that milestone 2 tests. DEC-0066 is the time budget the NB-0213 test exceeds on purpose. `session.rs` holds `stop` and `sweep`. `tests/cli/logs.rs` holds the bounded `wait` to generalise; `tests/cli/view.rs` the pseudo-terminal wiring tests whose waits (`wait_for`, `wait_for_the_first_drawing`) milestone 1 bounds.

**Choices made by the author.**
- The helper's name is `wait_with_deadline`; each call site passes the deadline, 60 s for a wait on the whole of a `run`, shorter when the test already had a shorter one, so no test grows slower to pass.
- The load runs are the last milestone: they include the tests of milestone 2, and they are the end-to-end proof of milestone 1.
- Run 3 must pass entirely: a failure left in it would have no cause found, and "found or ruled out" would not be shown. NB-0146 and NB-0183 close `fixed` also when no test failed: the deadline is the fix DEC-0053 asks for.
- The three runs use `cargo test -p minifactory-cli --test cli` and not the workspace: the load-sensitive tests are the end-to-end ones; the workspace run is the standard checklist line.
- Each milestone sets the status and disposition of the notes it closes, in its own commit.

**Existing code to reuse.** `wait` of `tests/cli/logs.rs`; `stop` of `session.rs` and its injected closures; `test_kill_process_group` and `adopted` in `session.rs`; `run_records_heartbeats_while_another_process_holds_the_lock_and_its_end_after` of `run_sessions.rs` (the lock held through `store.writer()`, `AGENT_PAUSE` and `AGENT_EXIT`); `kill_process_group` of `rustix`, as `tests/cli/sync.rs` uses it.

**Tests this mission makes false (DEC-0064).** None: no behaviour of the product changes. Each wait of the twelve files changes its mechanism and keeps its assertions. Searches: `git grep -c -E 'wait_with_output\(\)|\.wait\(\)' -- <the twelve files>` 28 hits in ten of them (`run_detached.rs` and `run_resume.rs` have none and hold polling loops), `git grep -n '\.output()' -- <the twelve files>` 14 hits; outside the twelve, 16 hits in ten files, named as out of scope above, the 16th being `common.rs:585` (`expected_hash`, a `git hash-object` pipe: a false hit, it waits on git). `session.rs` changes the signature of `sweep` only: `git grep -n 'sweep(' -- crates` has the one caller in `session.rs`.

**Time budget (DEC-0066).** The end-to-end test of NB-0213 holds the store lock past the 10 s wait of `LOCK_WAIT`, which the binary has no option to shorten (MIS-0107 made the wait a store setting for store tests only): it takes about 11 s, over the 10 s budget. The human accepts it. Its reason, for the reviewer to list and not block: the fallback it proves is defined by that 10 s wait, and a setting reachable from the binary is a decision no one has taken. The coder measures it alone with `--report-time` and names it in the report. The `sweep` unit test waits at most the 2 s `GRACE`. The three load runs of the whole `cli` target (about a thousand tests) beside `nproc` busy loops are long: the coder starts them in the background one after another and keeps their outputs.

**Notes whose points belong elsewhere.** NB-0268 is open, is not one of the five and is the same family as NB-0146 and NB-0183: if a load run fails it, apply the same rule (cause found and fixed, or the deadline), say so in the report, and leave its note to the orchestrator. NB-0302 (`view` without SIGHUP) and NB-0304 are fixed (MIS-0109, MIS-0108): the `view.rs` and `checks.rs` tests they changed already carry their deadlines; check them, do not rewrite them.

**Files shared with other missions.** With MIS-0092 (runs first): the stand-in agent script of `tests/cli/orchestrate.rs`. With MIS-0114 (independent): `common.rs`, `orchestrate.rs`, `run.rs`, `run_resume.rs`, `run_sessions.rs`, `merge.rs` and `tests/cli/*.rs` that launch by hand; MIS-0114 changes the launch calls and the commits of the tests there, this mission their waits. With MIS-0115 (runs after MIS-0114): `logs.rs`, `run_resume.rs`, `run_screen.rs`, `run_sessions.rs` (new tests beside the waits changed here). No file of `src/` other than `session.rs` is shared with another mission.

**Stop conditions.** If a load run shows a failure whose cause is in the product, not the test, and the fix is outside `touches`, stop and say so. If run 3 fails, stop. If a test file must change for a reason other than its waits, the two new tests and a cause found in a load run, stop and say which. If a decision listed above looks wrong, stop and say so; do not edit it.
