# Milestone 1 contract

| Requirement | Variants | Test (crates/minifactory-cli/src/run/tests.rs) |
| --- | --- | --- |
| whether a role may launch: refused with the running session's id, host and start | a running session of the role on the mission; several running (first by id) | `a_running_session_of_the_role_refuses_the_launch` |
| allowed when none runs | no session; sessions of other roles; of other missions; ended; lost | `a_role_with_no_running_session_may_launch` |
| allowed with the stale ones to record as lost | one stale; two stale; stale beside a running one (refused, nothing lost) | `stale_sessions_are_recorded_lost_and_do_not_block`, `a_running_session_refuses_even_beside_a_stale_one` |
| `heartbeat_seconds`: optional, positive integer, default 300 | absent, 1, 300, 86400 | `heartbeat_seconds_is_read_with_its_default` |
| zero, negative or not an integer is a config issue naming the key | 0, -1, 1.5, "60", true, [] | `a_heartbeat_seconds_that_is_not_a_positive_integer_is_named` |
| when the next heartbeat is due | before, at, after the interval; interval the clock cannot hold | `a_heartbeat_is_due_once_the_interval_has_passed` |
| the Ending for each way run ends | exited 0, 3, by a signal (128+n); timed out; interrupted | `each_way_run_ends_gives_its_ending` |
| host: the OS's name, `unknown` when absent | some name, empty, blank, absent | `the_host_is_the_name_given_or_unknown` |

Rulings:
- Interrupted = the session ended after `run` caught INT, TERM or HUP while waiting, forwarded or not (the terminal sends INT/HUP to the whole group). Exit code still passed on.
- `Ending::Exited.code` is the code `run` itself exits with (128+n after a signal), so the record and `run` agree.
- The heartbeat is scheduled on the monotonic clock (`Instant`), written with the system clock.
