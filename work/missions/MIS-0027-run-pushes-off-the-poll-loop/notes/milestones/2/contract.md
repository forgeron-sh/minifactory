# MIS-0027 milestone 2: contract

Tests are in `crates/minifactory-cli/tests/cli/run_push.rs` unless named otherwise.

| Requirement | Variants | Test | Guards a fix |
| --- | --- | --- | --- |
| every push `run` makes goes through the pusher | after creation; after a heartbeat; after a drive save (while running and at the end); at the end | `a_reachable_authority_gets_the_creation_the_heartbeats_and_the_end_last` (creation, heartbeats, end); drive saves: existing `with_an_authority_the_drive_saves_reach_it`, `a_file_written_just_before_the_exit_is_saved_at_the_end` (run_sessions); the slow-authority tests below show no push is left on the loop | partly |
| the poll loop never waits for a push | a push in progress when the deadline passes; when a signal arrives; when a drive save is due (ruling) | `an_agent_hanging_under_a_timeout_gets_term_on_time_during_a_slow_push`, `an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once` | yes |
| push 6 s: hanging agent under `--timeout 2` receives TERM within 3 s of its start; trap writes the time | — | `an_agent_hanging_under_a_timeout_gets_term_on_time_during_a_slow_push` | yes |
| push 6 s: INT sent to `run` 1.5 s after the start, during a heartbeat push, reaches the agent within 1 s; trap writes the time | — | `an_interrupt_during_a_heartbeat_push_reaches_the_agent_at_once` (the first push answers at once, so the push in progress at 1.5 s is the heartbeat's; asserted by the transport's count) | yes |
| at the end, after the end is written, `finish` with ten seconds; incomplete: one warning, what was not pushed and that `minifactory sync` sends it | push 60 s: exit within 15 s, the agent's code, end recorded locally, one warning naming `minifactory sync` | `a_push_that_never_answers_holds_run_at_most_ten_seconds_at_the_end` | yes |
| reachable authority: creation, heartbeats and end reach it; the last record there is the end | the end after an earlier heartbeat push | `a_reachable_authority_gets_the_creation_the_heartbeats_and_the_end_last` | no (preserved) |
| launch failure after creation prints the launch failure with the session's warnings (NB-0092) | a push failed: its warning and the failure; no warning: one line as before | `a_launch_failure_prints_the_push_warning_with_it`; no-warning variant: existing `a_launch_that_fails_still_saves_the_drive_at_the_end` (`assert_one_line_error`) | yes |
| no warning lost on any way `run` ends | exit, timeout, interrupt, launch failure | exit: the 60 s test; timeout: the TERM test; interrupt: the INT test; launch failure: the launch test. Each asserts the warning naming `minifactory sync` | yes |
| `minifactory()` removes `MINIFACTORY_SESSION` (NB-0089) | read at the reviewed head; a test that runs the helper with the variable set | `the_suite_helper_does_not_pass_an_inherited_session_on` (re-runs the test binary with the variable set) | yes |
| existing tests of `run`, `run_sessions`, `run_questions` keep their assertions | drive saves, heartbeats | the whole suite, unchanged files | preserved |
| `run` end-to-end tests pass five times in a row (full lane) | — | `cargo test -p minifactory-cli --test cli run` five times | — |

Rulings:
- `Store::push` holds the store-wide lock for the whole git push, and `Store::writer` waits up to ten seconds for it. Heartbeats and the end are one append each on the session's own ref, so `run` writes them with `Store::append`, which moves one ref by compare-and-swap and needs no store-wide lock: a push in progress no longer holds them. A drive save writes several refs and needs the lock, so a save due while this run's own push is in progress waits for the next check after it (the save stays due; when it is due does not change).
- At the end, the end save's push is waited for before the end is written, so the authority still gets the drive content in an earlier push than the end (existing `saved_before_the_end`). That wait and `finish` share the ten seconds, so `run` never waits more than ten seconds on the authority at its end, plus the store lock wait of the end save itself.
