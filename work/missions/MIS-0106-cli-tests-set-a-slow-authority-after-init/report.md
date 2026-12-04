# Report, MIS-0106

Done. Code commit 31fce76: the helpers `with_ssh_authority` (run_push.rs, run_sessions.rs), `with_slow_authority` (run_sessions.rs) and the inline setup in run.rs now set `core.sshCommand` to `false`, run `init --authority origin`, then set the slow transport. 16 insertions, 4 deletions, setup only; no assertion changed. Final checks: `notes/checks.md`.

The spike found nine tests, not eight: `with_slow_authority` serves three tests, and `an_interrupt_during_a_heartbeat_push...` (out of scope) is also routed through `with_ssh_authority`, so it was run too. Times are `finished in` of each test run with `--exact` on the same binary, started in parallel as separate processes (they are sleep-bound); base commit 89992d9 against 31fce76.

| test | N | before | after | saved | 2xN |
|---|---|---|---|---|---|
| run::a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code | 60 | 130.51 | 10.75 | 119.8 | 120 |
| run_push::a_push_that_never_answers_holds_run_at_most_ten_seconds_at_the_end | 60 | 130.45 | 10.65 | 119.8 | 120 |
| run_push::an_agent_hanging_under_a_timeout_gets_term_on_time_during_a_slow_push | 6 | 24.25 | 12.67 | 11.6 | 12 |
| run_sessions::the_end_save_is_made_while_a_long_push_runs | 8 | 44.76 | 29.02 | 15.7 | 16 |
| run_sessions::a_folder_is_saved_while_running_whatever_the_pusher_does | 3 | 24.37 | 18.56 | 5.8 | 6 |
| run_sessions::a_slow_creation_push_does_not_time_out_an_agent_that_exits | 3 | 16.51 | 10.77 | 5.7 | 6 |
| run_sessions::an_agent_that_exits_during_a_heartbeat_push_ends_exited | 3 | 17.90 | 12.12 | 5.8 | 6 |
| run_sessions::a_slow_authority_still_lets_the_timeout_stop_a_hanging_agent | 3 | 18.55 | 12.54 | 6.0 | 6 |
| (out of scope, unchanged) run_push::an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once | script | not measured before (spike 11.76) | 12.25 | | |

Checklist:
- Two 130 s tests under 20 s: 10.75 s and 10.65 s (table).
- Six others each save 2xN within 1 s: table, all within 0.4 s.
- Preserved behaviour: `git diff 89992d9..31fce76` touches only run.rs, run_push.rs, run_sessions.rs, setup lines.
- Breaking check (scratch `LAST_PUSH` 10 s to 100 s in src/run.rs, reverted, not committed): the term test failed after 100.42 s at run.rs:1696, `assertion failed: started.elapsed() < Duration::from_secs(20)`; the never-answers test failed after 100.67 s at run_push.rs:214, `run took 100.062530378s`.
- fmt and clippy passed. `cargo test --workspace --no-fail-fast`: one failure, `run::a_run_stopped_right_after_its_end_has_already_kept_the_log`, a test open in NB-0268 as flaky, unrelated to this change; it passed on a rerun alone (4.36 s). Details in `notes/checks.md`.

For the reviewer: five tests stay over 10 s (12.5 to 29 s) because the slow push they prove takes that long by design (accepted risk of the mission). The `sync` warning counts and the pushes count of the heartbeat test are unchanged and the tests pass.
