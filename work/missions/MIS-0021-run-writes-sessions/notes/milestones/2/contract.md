# Milestone 2 contract

Tests in crates/minifactory-cli/tests/cli/run_sessions.rs (binary, fake agent of tests/cli/run.rs, heartbeat_seconds = 1).

| Requirement | Variants | Test |
| --- | --- | --- |
| one session created before the agent starts; agent sees MINIFACTORY_SESSION; ends exited with the code | exit 0, exit 5 | `a_run_records_one_session_that_ends_with_the_agents_code` |
| `--json` gains `session` | exit; timed out | same test, and `a_timeout_ends_the_session_timed_out` |
| heartbeats at the interval | agent of 3 s → ≥ 2 | `an_agent_of_three_seconds_leaves_at_least_two_heartbeats` |
| timeout ends it `timed out` | — | `a_timeout_ends_the_session_timed_out` |
| interrupt forwarded ends it `interrupted` | TERM to run | `a_second_run_while_one_runs_is_refused_and_writes_nothing` (first run stopped by TERM) |
| spawn fails after the session was created → end written | program does not exist | `a_launch_that_fails_still_ends_the_session` |
| second run of the role while running: refused, one line naming the session, nothing launched, no session written | text; same role only (another role on another mission not blocked: covered by the unit tests) | `a_second_run_while_one_runs_is_refused_and_writes_nothing` |
| stale session recorded lost, new run launches | — | `a_stale_session_is_recorded_lost_and_the_run_launches` |
| with an authority each write reaches it | creation, heartbeats, end: the authority's ref equals the local one at the end | `with_an_authority_the_session_reaches_it` |
| unreachable authority: agent runs to its end, run returns its code, one warning line | exit 5, several pushes | `an_unreachable_authority_warns_once_and_the_agent_runs_to_its_end` |
| `--dry-run` writes no session | — | `a_dry_run_writes_no_session` |
| existing run tests keep their assertions | — | tests/cli/run.rs, whole suite |
