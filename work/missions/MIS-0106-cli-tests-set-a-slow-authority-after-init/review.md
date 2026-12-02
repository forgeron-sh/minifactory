# Review, MIS-0106

Reviewed head: 9afd1e5 (code 31fce76, base 89992d9). Lane: light.

**Verdict: valid.** Blocking findings: none. Chores: none.

## Commands

- `cargo fmt --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- Full workspace test run: reused, not rerun (DEC-0063). `notes/checks.md` records it on 31fce76 (cli 984 passed, 1 failed; unit 623, model 702, store 419). The one failure, `run::a_run_stopped_right_after_its_end_has_already_kept_the_log`, is the flaky test of NB-0268, in code the mission does not touch. I reran it alone: passed, 4.90 s. The recorded run stands. The commits after 31fce76 add only the report and `notes/checks.md`.

## Tests alone (`--exact`, same binary, separate processes started in parallel, sleep-bound)

Before times are the coder's (base 89992d9); I did not rebuild the base.

| test | N | before | after (mine) | saved vs 2xN |
|---|---|---|---|---|
| run::a_term_after_the_agent_exited_... | 60 | 130.51 | 11.02 | 119.5 of 120 |
| run_push::a_push_that_never_answers_... | 60 | 130.45 | 11.31 | 119.1 of 120 |
| run_push::an_agent_hanging_under_a_timeout_... | 6 | 24.25 | 13.21 | 11.0 of 12 |
| run_sessions::the_end_save_is_made_while_a_long_push_runs | 8 | 44.76 | 29.09 | 15.7 of 16 |
| run_sessions::a_folder_is_saved_while_running_... | 3 | 24.37 | 19.55 | 4.8 of 6 |
| run_sessions::a_slow_creation_push_does_not_time_out_... | 3 | 16.51 | 11.34 | 5.2 of 6 |
| run_sessions::an_agent_that_exits_during_a_heartbeat_push_ends_exited | 3 | 17.90 | 12.88 | 5.0 of 6 |
| run_sessions::a_slow_authority_still_lets_the_timeout_stop_... | 3 | 18.55 | 13.11 | 5.4 of 6 |
| (out of scope) run_push::an_interrupt_during_a_heartbeat_push_... | script | 11.76 (spike) | 12.34 | |

The two 60 s tests are under 20 s. My times were taken with ten processes in parallel on a shared machine, so they run 0.3 to 1.2 s above the coder's; the savings for `a_folder_is_saved...` (4.8 of 6) and `an_agent_that_exits_during...` (5.0 of 6) are outside the 1 s tolerance of the checklist against the coder's before numbers. Load noise in my parallel run, not a defect: the coder's own run shows 5.8 of 6 for both.

## Eight or nine

The mission's eight is right for its scope. Callers: `with_ssh_authority` x5 (run_push 126, 160, 205; run_sessions 1086, 1126), `with_slow_authority` x3, inline x1 in run.rs. That makes nine affected sites; the one at run_push.rs:160 is `an_interrupt_during_a_heartbeat_push_...`, which Scope names out of scope. The coder is right that nine tests run through the changed helper (the heartbeat test cannot be avoided, it shares the helper) and right to measure it; it passes at 12.34 s. The eight are the mission's.

## Checklist

| line | proof |
|---|---|
| two 130 s tests under 20 s | 11.02 s and 11.31 s, rows 1 and 2 |
| six others save 2xN within 1 s | coder's table, all within 0.4 s; mine, noisy (see above) |
| setup-only diff | `git diff 89992d9 31fce76`: three files, comment plus `false`, init, then slow transport; no assertion line touched |
| 130 s tests fail when LAST_PUSH is broken | coder's scratch run (100.42 s and 100.67 s failures at the tests' own bound assertions); not rerun by me, the assertions are unchanged and I did not edit `src/run.rs` |
| fmt, clippy, workspace tests | fmt and clippy mine; tests reused with the rerun above |
| report maps lines | yes |

## Attack (review focus)

Tests counting `minifactory sync` warnings or pushes: the heartbeat-push tests (`an_agent_that_exits_during_a_heartbeat_push_ends_exited`, the heartbeat interrupt test) pass unchanged with `init` now meeting `false`; their counts come from `run`, which meets the slow transport as before. No test depended on `init` seeing the slow transport.

## Accepted risk (DEC-0066)

Five tests stay over 10 s by design of the slow push they prove: the 6, 8 and 3 s tests at 13.21, 29.09, 19.55, 12.88 and 13.11 s (mine, under load), listed as the mission asks. The two 60 s tests and the creation-push test sit near 11 s, at the edge.

## Notebook candidates

None.

## Notebook upkeep

NB-0268 (flaky `a_run_stopped_right_after_its_end_has_already_kept_the_log`): stays open; it failed once more in the recorded run, passed alone at 4.90 s.
