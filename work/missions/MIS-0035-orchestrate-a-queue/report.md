Complete: 10 of 10 checklist lines covered; format, lint and tests pass on 4348f45 (a comment-only edit follows it; format and clippy rerun clean).

## What was built

**Milestone 1.** `orchestrate/queue.rs` is pure. `build` takes each mission's snapshot with the time of its `Validated` event, plus the questions, and returns the queue: ready, running, review and done missions, oldest validation first, lower number on a tie, a mission with no validation time last, a mission with an open question from the turn's role left out (milestones under way count as the coder's). `dispose` says what a stopped mission becomes: `Interrupted`, `Waiting`, `Problem`, `Left(state)` for a mission a human moved mid-run, or `Hold`. `Fate` is what a mission became, with its summary line.

**Where the validation time is.** In the mission's event log: `store.log::<MissionSnapshot>(id)` gives each commit with its write time, and the `Validated` event's commit is the validation. It is what `minifactory log` prints. No change to the store or the model was needed.

**Milestone 2.** `MIS-ID` is optional in `cli.rs` and `main.rs`. `orchestrate::run` now splits into `run_one` (the old path, unchanged) and `run_queue`, which builds the queue once, prints `carrying MIS-xxxx`, then calls `drive` (MIS-0032's loop, reused) per mission. After a stop it re-reads the mission and the questions and calls `dispose`; a `Hold` goes through `mission::hold` (MIS-0034) with the stop's reason and next command, flattened to one line. `Live` borrows the signal watch so one watch covers the whole run. An interrupt ends the run, marks the rest "not reached" and holds nothing. The run ends with one summary line per mission and a failure (exit 1) unless all merged. An empty queue prints `nothing to orchestrate`.

## Checklist

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Queue holds ready, running, review, done in validation order, lower number on a tie | `queue/tests.rs`: `ready_running_review_and_done_missions_are_queued`, `missions_validated_out_of_number_order_...`, `a_tie_on_validation_time_...`, `a_mission_with_no_validation_time_goes_last` | each state; out of order; tie | 13 of the 15 queue tests failed on the empty declaration (94ba3bc), all 15 pass |
| Leaves out draft, problem, abandoned, held; open question of the turn's role; keeps another role's | `draft_problem_abandoned_and_held_...`, `a_question_on_the_role_whose_turn_it_is_...`, `a_fix_round_waits_on_the_fixer_not_the_coder`, `a_question_on_another_role_or_another_mission_or_answered_...`, `a_done_mission_is_kept_...` | each excluded state; coder, reviewer, fixer, milestones-under-way; other role, other mission, answered | same |
| No mission: two ready missions merged in validation order, exit 0 | `orchestrate_queue.rs`: `two_ready_missions_are_merged_in_validation_order` (MIS-0002 validated a second before MIS-0001, so it runs first), `a_tie_on_validation_time_merges_the_lower_number_first`, `with_json_the_run_prints_one_value` | out of number order; tie; `--json` | failed on 85ae584 (empty run), pass |
| Coder does not move it: held with reason and next, `inbox` lists it, next carried | `a_mission_whose_coder_does_not_move_it_is_held_and_the_next_is_merged`; also `a_merge_that_is_refused_holds_the_mission_as_done` | unmoved coder; refused merge (held from `done`) | failed before, pass; the inbox line is asserted to hold reason and next |
| Agent asks: waiting, not held, next carried | `a_mission_whose_agent_asks_is_left_waiting_not_held_and_the_next_is_merged`; `a_mission_in_problem_is_left_alone_and_the_next_is_merged`; unit `a_stop_on_an_open_question_...`, `a_stop_in_problem_is_not_held` | question; problem | failed before, pass; no `held` in stdout or inbox |
| Interrupt: nothing held, no later mission, exit 1 | `an_interrupt_ends_the_run_with_nothing_held_and_no_later_mission_started`; unit `an_interrupt_holds_nothing_whatever_the_state` | INT to the process group during the coder | failed before, pass; only one coder started, both missions still `ready` |
| Held and draft not taken; empty queue | `held_and_draft_missions_are_not_taken`, `an_empty_queue_prints_nothing_to_orchestrate_and_exits_0` | held by hand, draft; only a draft in the store | pass (the empty case failed before) |
| `orchestrate <MIS-ID>` as before | the 17 earlier tests the `orchestrate` filter matches (the `orchestrate` module and one in `held`), assertions unchanged; `a_mission_named_still_runs_as_before` | MIS-0001 and MIS-0002 named | pass; the new one passed already on 85ae584 because it guards preserved behaviour |
| fmt, clippy, test; five runs of `orchestrate_queue` | commands below | | below |
| Report maps each line to evidence | this table | | |

## Commands on the final commit

| Command | Result |
| --- | --- |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | exit 0: 159 + 345 + 247 + 193 + 1 + 2 passed, 0 failed, 1 ignored (existing) |
| `cargo test -p minifactory-cli --test cli orchestrate_queue` five times | 11 passed each time |

The workspace run was on 4348f45; afterwards one module doc comment changed, and `cargo fmt` and `cargo clippy -p minifactory-cli --all-targets -- -D warnings` passed again.

## Tests run against the code before the change

Not required: nothing here fixes a defect. The tests commits (94ba3bc, 85ae584) were run on empty declarations; failures are in the table. Passing there: 2 queue tests that guard `dispose`'s default `Hold`, and `a_mission_named_still_runs_as_before`.

## Commits that changed tests

85ae584 changes `tests/cli/orchestrate.rs` in setup only, no assertion: the fake agent reads the mission from its worktree's name and numbers its milestones after it (MIS-0001 keeps MIL-0001 and MIL-0002), `AGENT_CODER_<n>` overrides one mission's coder, and `Fx`, `check`, `passing` and five methods became `pub(crate)`.

## Decisions where the mission left room

- A mission without a `Validated` event sorts last. Cost if wrong: one odd mission runs late; it cannot occur through the CLI.
- A mission a human held, abandoned or reverted to draft mid-run is reported `left <state>` and not held again (a held mission cannot be held). Cost: none.
- A failure of one mission's loop (a worktree that cannot be made, a session that cannot launch) is held like any other stop. Cost if wrong: a dirty base holds every mission in turn; the held items and reasons say why.
- A hold that cannot be recorded is shown as `stopped (...); not held: <why>` and the run goes on, so the summary is never lost.
- The queue run prints `carrying MIS-xxxx` before each mission's lines; the mission did not name it.

## Assumptions that turned out false

None.

## Not done, and why

Nothing from the checklist. Out of scope as written: concurrency, pushing, the terminal view, re-reading the queue.

## Notebook candidates

- `orchestrate.rs` has no unit tests of the queue loop with fake ports; end-to-end tests cover it. A `Ports`-style seam for `carry` would allow them (crates/minifactory-cli/src/orchestrate.rs, 4348f45).
- NB-0116 left open, `session.rs` untouched.
