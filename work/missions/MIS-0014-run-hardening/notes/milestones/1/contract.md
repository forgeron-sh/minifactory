# Milestone 1 contract

| Requirement | Variants | Test (file) | Guards a fix |
| --- | --- | --- | --- |
| `run` reads at startup which of INT, TERM, HUP it ignores, from `SigIgn` of `/proc/self/status` | INT, TERM, HUP; set and not set | unit `session::tests::sig_ign_reads_int_term_and_hup_from_the_mask`, `..._with_none_set` (session.rs) | yes (parser is new) |
| A malformed line is refused with one line naming `/proc/self/status` | not hex, empty, too long, missing line | unit `session::tests::a_malformed_sig_ign_line_is_refused_naming_the_file`, `a_missing_sig_ign_line_is_refused_naming_the_file` | yes |
| An ignored signal is neither registered nor forwarded; the session inherits it ignored; `run` returns its own exit code | HUP ignored, with `--timeout` (own group, where forwarding happens) and without | e2e `run::a_hangup_ignored_by_the_caller_stays_ignored_and_the_session_ends_by_itself` (tests/cli/run.rs): session exit 5, and `run`'s `SigCgt` has no HUP bit | yes |
| The others behave as today | HUP forwarded when not ignored; INT, TERM by existing tests | e2e `run::a_hangup_to_run_under_a_timeout_reaches_the_session` (exit 129); existing `an_interrupt_to_run_under_a_timeout_reaches_the_session` | no (preserved) |
| Cannot read or parse on Linux: refuse to launch with one line naming the file | read error, parse error | unit tests above for the text; the read error path reuses the same message builder. No e2e: `/proc` cannot be hidden from a test without a namespace | yes |
| Other systems: all three caught | non-Linux unix | not reachable on CI (Linux); Accepted risks | - |
| `stop_group`: group empty during the grace, no KILL | empty at first probe | unit `session::tests::a_group_found_empty_during_the_grace_gets_no_kill` | yes |
| KILL only when the grace ends with the group alive | alive at end of grace; clock cannot hold the grace | unit `a_group_alive_at_the_end_of_the_grace_gets_kill`, `a_grace_the_clock_cannot_hold_kills_at_once`; e2e existing `the_timeout_kills_the_session_and_its_children_and_leaves_no_process` | no (preserved) |
| A session that ends during the grace receives TERM and no KILL, exits with its own code | - | e2e `run::a_session_that_ends_during_the_grace_exits_with_its_own_code` | no (old code also sends KILL only to an empty group; the unit test guards the fix) |

Rulings:
- The `/proc/self/status` read happens in `run.rs` just before the spawn, and not for `--dry-run`, which launches nothing. Cost if wrong: a dry run on a system without `/proc` succeeds.
- `stop_group` is split into a pure `stop` taking the signal and probe as closures so its order is unit-testable; the tests commit does this split with the old behaviour. Cost if wrong: none at run time.
