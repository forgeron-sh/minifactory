# MIS-0032 report

Complete: 14 of 14 checklist lines covered; format, lint and tests pass on cbfc9e0 (the report commit that follows changes no code).

## What was built

**Milestone 1.** `crates/minifactory-cli/src/orchestrate.rs` holds the pure rule `next_step(snapshot, last) -> Step` (`Launch(role)`, `Merge`, `Stop { reason, next }`). It reuses `run::turn`, and stops with "the <role> ended without moving the mission" when the state and round equal those seen before the last launch. `drive(id, ports)` applies it over a `Ports` trait (`read`, `launch`, `merge`), so the loop bound and the stop paths are tested with no process. At most 8 sessions launch; the ninth is the stop "more than 8 sessions".

**Milestone 2.** `minifactory orchestrate <MIS-ID> [--timeout N]` (`cli.rs`, `main.rs`) is a human gate. For each launch it calls `worktree::run`, takes the path from `Store::mission_worktree`, and runs `current_exe run <MIS-ID> <role>` there through `spawn_and_wait`, stdio inherited, one at a time. It then reads the new session of that role from the store: `interrupted` stops, `waiting` stops naming the question and `minifactory question answer`, and no new session stops with run's exit code. A merge calls `merge::run` from the start directory and a refusal becomes the stop. Each step is one line, printed as it happens (with `--json`, one value at the end). Exit 0 for a merged mission, 1 for every stop.

## Checklist

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Rule: coder on ready, reviewer on review, fixer on a fix round, merge on done, stops on problem, abandoned, draft, running at round 0 | `orchestrate/tests.rs`: `each_agent_turn_launches_its_role`, `a_fix_round_launches_the_fixer_at_every_round`, `a_done_mission_merges`, `an_abandoned_mission_stops`, `a_problem_mission_stops_for_a_human`, `a_draft_stops_for_its_validation`, `running_at_round_zero_stops_for_the_board` | rounds 1-3 for the fixer, rounds 0 and 3 for problem, 0 and 2 for done; each stop's reason and next command asserted | 18 of 19 unit tests failed on the stub (assertion), all 19 pass |
| Unmoved state stops, for coder, reviewer, fixer | `an_unmoved_mission_stops_for_each_agent_role`, `a_new_round_in_the_same_state_is_a_move`, `a_mission_that_does_not_move_is_launched_once` | reviewer at rounds 0 and 3, fixer at rounds 1-3; same state with a new round is a move | as above |
| Ready mission to merged, base advanced, exit 0 | `tests/cli/orchestrate.rs`: `a_ready_mission_is_carried_to_its_merge`, `with_json_it_prints_one_value` | text and `--json`; coder's file in the base; exactly three step lines | all 15 e2e tests failed before the command existed ("unrecognized subcommand"); pass 5 runs in a row |
| Not valid, fixer, review, merge | `a_not_valid_review_leads_to_a_fixer_then_a_second_review` | roles `coder reviewer fixer reviewer`, round 1, the fixer's commit is in the base | same |
| Refused every round ends in `problem` | `a_reviewer_that_refuses_every_round_ends_in_problem` | four refusals (see "Assumptions"), eight sessions, no merge, base unchanged, stop names `mission resolve` | same |
| Coder that moves nothing; coder that asks | `a_coder_that_does_nothing_stops_the_run`, `a_coder_that_asks_stops_the_run_naming_the_question`, `a_stop_with_json_says_why_in_one_value`, `the_timeout_reaches_run` | no second launch; QST-0001 and its text named; a timed-out session | same |
| INT stops the session and the run | `an_interrupt_stops_the_session_and_the_run`, `an_agent_ended_by_an_interrupt_stops_the_run_even_if_run_missed_it` | INT to the process group; session ends `interrupted`; no reviewer; exit 1; also an agent killed by INT at once | the second test failed before the code commit ("exited 130 ... unmoved") |
| Failing check at the merge | `a_failing_check_stops_the_merge_and_leaves_the_base` | stop names the check `boom`; base tip unchanged; mission still `done` | same |
| Every session in the worktree, one at a time | `every_session_runs_in_the_worktree_one_at_a_time` | four sessions; each `pwd -P` is the worktree; start/end timestamps do not overlap | same |
| At most 8 sessions | `the_loop_launches_at_most_eight_sessions`, `a_merge_after_the_eighth_session_is_not_a_ninth_session`, `the_loop_stops_at_a_problem_after_the_eight_sessions_of_the_rounds` | a board that always moves; a merge and a problem after exactly eight | unit |
| Refused: draft, missing mission, agent role | `a_draft_is_a_stop_before_any_session`, `a_mission_that_does_not_exist_is_refused`, `an_agent_role_is_refused` | no session, no agent run, no worktree for a draft; all four roles refused | e2e |
| Preserved behaviour of `run`, `worktree`, `merge`, `checks` | existing tests | no existing test file changed | `git diff 24023a0 HEAD` touches no existing test; whole workspace passes |
| fmt, clippy, tests, `CLAUDE.md` rules; e2e five times | | | below |
| This report maps each line | | | this table |

## Commands on the final commit (cbfc9e0)

| Command | Result |
| --- | --- |
| `cargo fmt --all` | no change left |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | cli bin 136, cli e2e 323 (1 ignored, not mine), model 237, store 185, others 3: all pass, 0 failed |
| `cargo test -p minifactory-cli --test cli orchestrate`, five times | 15 passed each time (about 4.8 s) |

## Tests against the code before the change

Tests commits 80cefb7 (unit, on stubs) and 2fddacf (e2e, before the command) compile alone. On the stubs 18 of 19 unit tests fail; `merge_is_called_only_for_a_done_mission` passes there because a stub never merges, and it guards "never merge outside done". All 14 e2e tests of 2fddacf failed with "unrecognized subcommand 'orchestrate'". The 15th (86e90df) failed with "exited 130 ... the coder ended without moving the mission" before the code commit.

## Commits that changed tests

No existing test changed. In my own new e2e file, 86e90df changed setup only: the fake agent's INT handler waits one second, and `assert_stop` reads the last stderr line because `run` may print its own failure first (a timed-out session). No assertion of an existing test was touched.

## Decisions where the mission left room

- The bound counts launched sessions. A merge ends the run, so it is never a ninth session. If wrong: a merge after eight sessions would be refused.
- A refused launch (no new session) stops with run's exit code and says its message is printed above; stderr is inherited, so run's text is already on screen. If wrong: the stop line does not repeat it.
- A merge that finds the branch already merged counts as merged, exit 0.
- An agent whose session exit code is 129, 130 or 143 stops the run as interrupted, even when `run` recorded `exited` (see below).
- No `--lane`: the mission gives only `--timeout`.

## Assumptions that turned out false

- "Coder, three reviews and three fixers is seven": `MAX_FIX_ROUNDS` is 3 and a `not valid` after round 3 sends the mission to `problem`, so it is four reviews: coder, four reviews, three fixers is eight. The bound of 8 holds but has no spare session; the "one more is room" in the mission does not exist. Evidence: `minifactory-model/src/progress.rs`, `next_round` in `flow.rs`, and the e2e test with eight sessions.
- "`run` ends the session `interrupted` on an INT": `run` reads a caught signal only while the agent is still running (`wait_until` tests `try_wait` before the tick). An agent that ends within one 20 ms poll of the terminal's INT is recorded `exited`. The e2e test uses a fake agent that stops gracefully, and orchestrate stops on exit codes 129, 130, 143 as a net. A bare `exited 0` after an INT would still be missed. `run.rs` and `session.rs` are outside touches.

## Not done, and why

Nothing from the checklist. Not done by scope: the queue, the terminal view, pushes, resuming a coder, authoring.

## Notebook candidates

- `session.rs`, `wait_until` / `spawn_and_wait` (24023a0): a caught INT, TERM or HUP is lost when the agent ends before the next poll, so the session is recorded `exited`, not `interrupted`. Read the flags once more after the wait.
- `run.rs` `plan`/`render` (24023a0): `{lane}` needs `--lane`, and `orchestrate` has no way to pass it, so a prompt using `{lane}` stops the run at the first launch. The lane is in `mission.md`, not in the model.
- `run.rs` (24023a0): `sessions` and `questions` are private; `orchestrate.rs` re-reads them with a few lines of its own.
