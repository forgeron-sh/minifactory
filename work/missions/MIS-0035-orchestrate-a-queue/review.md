# MIS-0035 review 1

- **Reviewed head:** `b29528a` (branch `claude/mis-0035-queue`), lane `full`.
- **Verdict:** `valid`.
- **Blocking findings:** none.
- **Chores:** none.

## Commands at `b29528a`

| Command | Result |
| --- | --- |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | exit 0: 159 + 345 (1 ignored, existing) + 247 + 0 + 193 + 0 + 1 + 2 passed, 0 failed |
| `cargo test -p minifactory-cli --test cli orchestrate`, five times in a row | 28 passed each time (17 existing + 11 new); 9 s, 8 s, 8 s, 8 s, 8 s |

## Checklist

| Line | Covering test | Holds |
| --- | --- | --- |
| Queue order: validation time, lower number on a tie | `queue/tests.rs`: `missions_validated_out_of_number_order_queue_by_validation_time`, `a_tie_on_validation_time_goes_to_the_lower_number`, `ready_running_review_and_done_missions_are_queued` | yes; fail at `94ba3bc` |
| Exclusions; question on the turn's role out, other role in | `draft_problem_abandoned_and_held_missions_are_left_out`, `a_question_on_the_role_whose_turn_it_is_leaves_the_mission_out`, `a_fix_round_waits_on_the_fixer_not_the_coder`, `a_question_on_another_role_or_another_mission_or_answered_leaves_it_in`, `a_done_mission_is_kept_for_its_merge` | yes; fail at `94ba3bc` |
| Two ready missions merged in validation order, exit 0 | `orchestrate_queue::two_ready_missions_are_merged_in_validation_order` (MIS-0002 validated first, runs first) | yes; fails at `85ae584` |
| Unmoved coder: held with reason and next, `inbox` lists it, next carried | `a_mission_whose_coder_does_not_move_it_is_held_and_the_next_is_merged` (asserts `hold.reason`, `hold.next`, `from`, the inbox line with both) | yes; fails at `85ae584` |
| Agent asks: waiting, not held, next carried | `a_mission_whose_agent_asks_is_left_waiting_not_held_and_the_next_is_merged` | yes; fails at `85ae584` |
| Interrupt: nothing held, no later mission, exit 1 | `an_interrupt_ends_the_run_with_nothing_held_and_no_later_mission_started` | yes; fails at `85ae584`; 30 of 30 under the reset-disposition driver, 6 in parallel |
| Held and draft not taken; empty queue | `held_and_draft_missions_are_not_taken`, `an_empty_queue_prints_nothing_to_orchestrate_and_exits_0` | yes; both fail at `85ae584` |
| `orchestrate <MIS-ID>` as before, assertions unchanged | the 17 tests of `tests/cli/orchestrate.rs`; `a_mission_named_still_runs_as_before` | yes (see process checks) |
| fmt, clippy, tests; five runs | above | yes |
| Report maps each line to evidence | `report.md` table | yes |

## Tests against the code before the change

Separate worktree and build directory. At `94ba3bc` (queue declared empty): 13 of the 15 queue tests fail; the 2 that pass (`any_other_stop_in_a_carried_state_is_held`, `a_question_on_another_role_does_not_make_a_stop_waiting`) test `dispose`'s default answer, as the report says. At `85ae584` (tests of milestone 2, run empty): 10 of the 11 `orchestrate_queue` tests fail; `a_mission_named_still_runs_as_before` passes, as a guard of the old path should. The 17 existing `orchestrate` tests pass at `85ae584` with the changed agent, so that tests commit compiles and runs alone, as does `94ba3bc`.

## What I tried to break

**An interrupt anywhere in the queue run** (Review focus 4, and the orchestrator's request). Method of MIS-0032's reviews: the committed agent's `arm` helper sends the signal to the group as soon as a session's `run` is gone, with an optional delay added in scratch; the test binary is started by a Python driver that resets INT, TERM and HUP to default (NB-0123), 6 copies in parallel, 3 rounds × INT/TERM/HUP × 7 cases, 378 runs. Scratch only: `notes/reviews/round-1/stress.patch`, `drive.py`, output `stress.txt`. The scratch build also traced, in nanoseconds, the interrupt check in `carry`, the start and the end of `mission::hold`, and the killer stamped the time after its `kill` returned.

- *Between missions* (signal after MIS-0001's reviewer, delays 0, 5, 20 ms; 162 runs): every run exit 1, no `run` forked after the kill (start ticks), MIS-0002 never launched, still `ready`, not held, summary `not reached (interrupted)` or `interrupted` (caught by `drive`'s check before its first launch). MIS-0001 never held. In one run the merge of MIS-0001 was already under way and finished (`merged`), which is NB-0120.
- *Around a hold* (MIS-0001's coder does nothing, signal after it, delays 0, 2, 10, 30 ms; 216 runs): every run exit 1, no later `run` forked, MIS-0002 untouched. MIS-0001: not held in 49 runs (signal seen at the check), held in 167. Of those, 93 had the signal after the hold ended; 73 had it while `mission::hold` was writing, the hold having started before it; 1 had it between the check and the start of the hold. The held mission's summary and inbox item are true: its stop was the coder's, not the interrupt. Not blocking: the hold records a stop decided before the signal, the write is in-process and finishes as a merge under way does (NB-0120), and nothing later starts. Read literally, "an interrupt … ends the run with nothing held" is false for a signal that lands during that hold. Note 1.

**Queue order and membership** (Review focus 1 and 2). No transition leads back to `draft` (`flow.rs`), so a mission has at most one `Validated` event and "the first one" in `queue_of` is the validation. `Turn::Milestones` counts as the coder's. A `done` mission resolved from `problem` keeps its original validation time. Nothing found.

**A stop that should hold but does not** (focus 3). `dispose` reads the mission again after the stop: `problem` and an open turn question are left, a human-changed state is `Left`, everything else in a carried state holds, including a refused merge (`done`) and a loop error (worktree, launch). Tested by reading and by `a_merge_that_is_refused_holds_the_mission_as_done`. Nothing found.

**API bypass (full lane step 4).** `queue::build` and `dispose` are pure; the only caller that acts on them is `run_queue`/`carry`. No second path to `mission::hold` from the queue run. Nothing found.

## Process checks

- Tests before code: `94ba3bc` before `cda088b`, `85ae584` before `4348f45`.
- Touches: every changed code file is in `touches`; the rest is the mission folder.
- Dependencies: none added.
- Changed existing test (`tests/cli/orchestrate.rs`, `85ae584`): setup only, as the coder says. The agent derives the mission from its worktree's name (MIS-0001 still gets MIL-0001 and MIL-0002), `AGENT_CODER_<n>` falls back to `AGENT_CODER`, the reviewer passes `$mission` where it passed `MIS-0001`, and `Fx`, `check`, `passing` and five methods became `pub(crate)`. No `assert` line changed; all 17 pass before and after.
- Code rules: no unwrap or panic outside tests; `.ok()` on the progress line follows the existing pattern with its comment; `matches!` in `Fate::merged` and on `Validated` tests one variant with the safe answer.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0035 review 1, note 1"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "b29528a"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

In the queue run, a Ctrl-C that lands after a mission's own stop has been read in `carry` (the `interrupted` check) but before `mission::hold` returns still holds that mission; the run then ends and nothing later starts. Under stress (review 1, `notes/reviews/round-1/stress.txt`), 74 of 216 runs with a signal sent as an unmoving coder ended: 73 during the hold's write, 1 between the check and the hold. The hold is the stop's, not the interrupt's, and is reported truthfully; the mission's line "an interrupt … nothing held", read literally, is false for these. A human decides whether a hold already decided finishes (as a merge under way does, NB-0120).

If it should not: check `watch.raised()` again just before `mission::hold`, which leaves only the in-process write. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0035 review 1, note 2"
file = "crates/minifactory-cli/tests/cli/orchestrate_queue.rs"
commit = "b29528a"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`a_tie_on_validation_time_merges_the_lower_number_first` does not make a tie: MIS-0001 is validated before MIS-0002 in any case, so the test passes whether or not the tie rule holds. The tie is shown by the unit test `a_tie_on_validation_time_goes_to_the_lower_number`.

Rename the test, or write both `Validated` events with one time through a store fixture. Small.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0035 review 1, note 3"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "b29528a"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

In `carry`, a store that cannot be opened or read after a stop (`crate::init::open()?`, `shown::read(...)?`) ends the whole queue run with that error, without the per-mission summary and without holding the stopped mission; missions already merged are not listed. Loop errors before it are turned into holds, so this is the one path left.

Turn that error into a `NotHeld` fate with the reason and go on, as a failed hold already does. Small.
```

## Notebook upkeep

- NB-0116: open; `session.rs` untouched, as the mission asked.
- NB-0117: open; the queue run now holds a mission on a loop error, but `orchestrate <MIS-ID>` still ends with the error.
- NB-0120: open; seen again in this review's stress (one merge finished after the signal).
- NB-0121, NB-0122, NB-0123, NB-0125: open; unchanged by this mission.
