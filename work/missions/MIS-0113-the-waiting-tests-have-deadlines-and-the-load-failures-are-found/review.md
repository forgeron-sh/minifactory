# MIS-0113 review

Reviewed head: `fc9658e` on `mis-0113` (base `d0afe08`). Lane `full`, difficulty high.

**Verdict: valid.** No blocking finding. No chores.

Listed, not blocking (accepted risk of the mission): `run_sessions::an_end_that_cannot_take_the_lock_in_ten_seconds_is_recorded_alone_with_one_warning` takes 11.09 s here (11.11 to 11.16 s over five runs; the coder measured 11.256 s), over the 10 s budget of DEC-0066, with the human's reason in the mission's Notes and in the test's comment. It is the only test the mission adds over 10 s.

## Checks: which case

`notes/checks.md` records `88c1798`. `git diff --stat 88c1798 fc9658e` changes only `notes/checks.md` and `report.md`, and the branch is not pushed, so no CI is red on it: the record stands for the whole suite (DEC-0063, first case). Run here at `fc9658e`, with `CARGO_TARGET_DIR=.../scratchpad/target-0113`, while MIS-0114 was building on the same machine (load average 1 to 3 at the time; no busy loops run by this review):

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- New tests, `--report-time`: `cli` filter `deadline_tests pipe:: an_end_that_cannot_take_the_lock` 9 passed, 0 failed; unit `session::tests` 32 passed, 0 failed. Helper tests 0.002 s, 0.011 s, 1.395 s; sweep tests 0.302 s each; pipe tests under 0.04 s each; NB-0213 test 11.091 s.
- Changed tests: the `cli` binary filtered on the modules whose waits changed (`checks logs merge orchestrate orchestrate_queue run run_push run_screen run_sessions run_detached run_resume view pipe common`): 294 passed, 0 failed, 1 ignored, 108 s.
- Five runs in a row of the new tests (`cli` filter and the two sweep tests): 5 times 9 passed in 11.13, 11.13, 11.11, 11.16, 11.12 s; 5 times 2 passed in 0.30 s.

## Checklist

| Line | Covering test or proof | Result |
| --- | --- | --- |
| No bare wait in the twelve files; polling loops bounded; `gate` exits 99 after 60 s | `grep -n "wait_with_output()\|\.wait()\|\.output()"` over the twelve: 11 lines, each an `assert_cmd` call with `.timeout(WAIT)` (orchestrate 271, 289, 946, 966; orchestrate_queue 54, 505; run 204, 227, 830, 1992; run_push 480). `gate` loop counts 1200 sleeps of 0.05 s then `exit 99`. | True. Shell loops with no bound of their own remain (note 3). |
| Helper kills child and group, panics with label and both outputs; returns output and code in time | `common::deadline_tests::a_child_that_never_ends_is_killed_with_its_group_and_its_output_is_in_the_panic`, `a_child_that_ends_in_time_gives_its_output_and_code` | True. Both fail at `64cebc8` (helpers declared as `panic!`). With the `kill_process_group` call removed, the first fails with "the grandchild is still running". |
| `sweep` waits its grace and stops a child adopted during it | `session::tests::a_child_adopted_while_the_group_is_quiet_is_waited_for_and_stopped` (with `a_group_that_stays_quiet_for_the_grace_is_left_alone`) | True. Both fail at `b9edceb` (stub), and at the head with `since.elapsed() >= grace` changed to `>= Duration::ZERO`: `left: [] right: [Pid(4000000)]`. |
| End behind the lock: `Exited`, no log ref, one warning naming the log, under 20 s, lock released, no other ref changed | `run_sessions::an_end_that_cannot_take_the_lock_in_ten_seconds_is_recorded_alone_with_one_warning` | True as tested: the test removes the drive folder first (the coder's ruling). With the folder kept it takes 21 s (note 2). It passes on the old binary (`b9edceb`, 11.25 s), as expected for a test of behaviour that did not change. |
| Three load runs, causes, run 3 passes, no duration raised | `load-runs/run-1.txt` (991 passed, 1 failed: `pipe::version_into_a_closed_stdout...`), `run-2.txt` (992 passed), `run-3.txt` (992 passed, 0 failed), `causes.md` names NB-0324 and its fix (`a38cc19`). The earlier run 3 and the aborted run are kept and explained. | True. No assertion of a duration changed in the diff. |
| Notes NB-0146, 0167, 0183, 0193, 0213 `fixed`; NB-0187 and NB-0268 unchanged | `grep -H '^status\|^disposition'`: the five `fixed`, `MIS-0113`, with ` (DEC-0053)` on 0146, 0183, 0193. NB-0187 and NB-0268 `open`, `none`, no diff. NB-0324 `fixed`, `MIS-0113, a38cc19` (widened touches). | True. |
| Preserved behaviour; diff inside touches | Every changed line in the twelve files is a wait, an import, the `gate` loop or the `hang`/`int` loops of `run_push.rs`. `git diff --stat d0afe08 fc9658e`: only files in `touches` (with the widening of `094d95d`) and the mission folder. | True. |
| NB-0213 time in the report, only test over 10 s | Report item 8: 11.256 s. Measured here 11.09 s; every other new test under 1.4 s. | True. |
| fmt, clippy, workspace tests, code rules | fmt and clippy here; workspace tests by the record of `88c1798`. No `unwrap` or `panic!` outside tests in `session.rs`; `sweep_with` is private to the module. | True. |
| Report maps each line to its proof | `report.md`, Checklist 1 to 9. | True. |

## Old-code runs (full lane 2)

In a detached worktree with its own build directory, removed after:

- `64cebc8` (helpers declared): the three helper tests fail.
- `b9edceb` (`sweep_with` declared, returns at once): both sweep tests fail; the NB-0213 test passes on the old product (11.25 s).
- The pipe fix of `a38cc19` changes only the test's setup; the failure it removes showed only under load (runs 1 and old 3), so it was not reproduced on old code here.

Tests commits `64cebc8` and `b9edceb` compile alone (both ran). Tests came before code for both milestones. No dependency added (no `Cargo.toml` or `Cargo.lock` change). No existing assertion changed: the changed tests differ by their waits only; `pipe.rs` changes how the closed pipe is made, not what is asserted.

## What I tried to break

1. **Helper, a group leader that exits in time while a member of its group holds the pipe.** `sh -c 'sleep 1000 & ...; exit 0'` with `process_group(0)` and a 2 s deadline: the helper panics after the deadline with "the child and its group were killed", but the `sleep` is still running. The leader is reaped by `try_wait`, so `getpgid` of its pid fails and the group is never signalled. Not blocking (note 1).
2. **Helper, a child that does not lead a group.** `sh -c 'echo x; sleep 1000'` without `process_group`, 1 s deadline: panics, the child is gone, and the test's own group survives (the test process went on to print). Holds.
3. **Grace mutation** and **group-kill mutation**: caught by the new tests (above).
4. **NB-0213 with the drive folder kept** (the normal session setup): `Exited { code: 5 }`, exit 5, but 21.085 s, and two lock warnings, `DRV-0002 not saved by SES-0001` then `cannot keep the log of SES-0001`. The checklist line's "under 20 s" holds only without a drive folder. The drive save and the end each wait 10 s for the lock; that is the product as it was, and the mission excludes changing the lock's wait. Not blocking (note 2).
5. **The `hang` and `int` stand-ins of `run_push.rs` bounded to 60 s** (coder's own initiative): inside `touches`, the tests that use them end the agent by `--timeout 2`, by INT, or by `--timeout 30`, all under 60 s, so no outcome changes; the bound only keeps an orphaned agent from outliving a failed test. Accepted, no finding.
6. **The helper tests read `/proc`** and are compiled only on Linux (`#[cfg(all(test, target_os = "linux"))]`), as are `sweep` and its tests. CI runs on Ubuntu only, so the checklist's proof runs where the product's `sweep` runs. Accepted, no finding.

Processes: the `sleep 1000` left by the stub and mutation runs were killed; no process of this review is left.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0113 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/common.rs"
commit = "fc9658e"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`wait_with_deadline` does not kill the group of a leader that has already exited. When the child leads a group, exits before the deadline, and a member of its group keeps stdout or stderr open, the readers never finish; at the deadline `kill_with_group` asks `getpgid` of the reaped leader, which fails, so the group is not signalled, and the panic says "the child and its group were killed" while the member runs on. Reproduced with `sh -c 'sleep 1000 & echo $! > f; exit 0'` spawned with `process_group(0)` and a 2 s deadline: panic after 2 s, the `sleep` alive afterwards. A test of `run` whose binary exits but leaves a descendant of its group on the pipe produces it. Not blocking: outside the input classes the checklist names (a child that sleeps forever, a child that exits in time), and the test still fails instead of hanging.

Read the group id once at entry (before any wait) and kill that group at expiry; a few lines in `common.rs`, cheap.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0113 review 1, note 2"
file = "crates/minifactory-cli/tests/cli/run_sessions.rs"
commit = "fc9658e"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

With the store lock held through the agent's exit, a session whose drive folder exists takes two 10 s lock waits at its end: the drive save, then the end with its log. The NB-0213 test removes the drive folder to stay under its 20 s deadline (the coder's ruling, stated in the report and the contract). With the folder kept, the same test gives `Exited { code: 5 }` and exit 5 in 21.085 s, with two warnings (`DRV-0002 not saved by SES-0001`, `cannot keep the log of SES-0001`). The checklist line "in under 20 s" is true for the tested setup and false for the usual one. Pre-existing product behaviour; changing the lock's wait is out of the mission's scope.

The human decides whether a held lock may cost one wait per write at the end, or whether the end's writes share one deadline; the latter is a decision and a small change in `run`'s end.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0113 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/run_detached.rs"
commit = "fc9658e"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Three shell loops in the twelve files have no bound of their own: the detaching agent of `run_detached.rs` (line 45, `while [ ! -s record ]`, then `sleep 300`) and the check scripts of `checks.rs` (lines 165 and 215, `while :; do sleep 0.1; done` waiting for INT). Each is ended by something else in normal runs: `run --timeout 1` for the first, the INT the test sends for the others. If the test fails before that, the binary is killed by its deadline (`.timeout(WAIT)` or `wait_with_deadline`), but these grandchildren need not be in a group the helper kills (`assert_cmd`'s timeout kills the child alone), so they can outlive the test, which the coder prevented for `run_push.rs`'s `hang` and `int` loops. Not blocking: no hang reproduced, and the line's own proof (the grep) holds.

Bound them as `run_push.rs` does (a counter and `exit 99`); a few lines each, cheap.
```

## Notebook upkeep

Open notes on files this mission touched: NB-0260 (`common.rs`, `is_note`): untouched code, stays open. NB-0268 (`run.rs`): did not fail in the three load runs; its wait now has a deadline; the mission leaves it to the orchestrator, stays open. NB-0316 (`session.rs`, `lock_hook`): untouched code, stays open.
