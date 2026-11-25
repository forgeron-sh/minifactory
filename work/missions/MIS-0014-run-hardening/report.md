# MIS-0014 report

Complete: 10 of 10 checklist lines covered; format, lint and tests pass on 6fe5f2d.

Started 2026-11-25T15:52:13Z, finished 2026-11-25T16:05Z.

## What was built

**Milestone 1.** `session.rs` gains `Ignored` (the `SigIgn` mask), `parse_sig_ign` (Linux and tests) and `ignored_signals()`, which reads `/proc/self/status` on Linux and returns an empty mask elsewhere. `spawn_and_wait` takes the mask; `catch` skips a signal in it, so it is neither registered nor forwarded and the session inherits it ignored. `run.rs` reads the mask just before the spawn and refuses to launch on a read or parse failure, with one line naming `/proc/self/status`. `stop_group` now delegates its order to a pure `stop(grace, signal, alive)`, which returns without KILL as soon as the group is found empty, and sends KILL only when the grace ends with the group alive (or when the clock cannot hold the grace).

**Milestone 2.** `run.rs` gains `deadline(timeout, what)`. It is called after the plan: once just before `spawn_and_wait`, and once before returning a `--dry-run` plan, so a dry run is refused the same way. The clock refusal's fix is now `give --timeout a smaller number of seconds`.

## Checklist

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| HUP ignored: `run` neither catches nor forwards it; session ends with its own code, which `run` returns | `tests/cli/run.rs` `run::a_hangup_ignored_by_the_caller_stays_ignored_and_the_session_ends_by_itself` | with `--timeout 60` (own group, where forwarding happens) and without; asserts `run`'s `SigIgn` has HUP, `SigCgt` has not, exit 5, session printed `waited` | fails at 73a9c43 (`run does not ignore HUP`), passes 5 of 5 runs |
| Nothing ignored: HUP, INT, TERM forwarded as before | `run::a_hangup_to_run_under_a_timeout_reaches_the_session` (new, exit 129); existing `run::an_interrupt_to_run_under_a_timeout_reaches_the_session`, `run::a_session_ended_by_a_signal_exits_as_a_shell_reports_it`, unchanged | HUP new; INT and TERM existing | passes before and after (preserved behaviour) |
| `SigIgn` parser reads INT, TERM, HUP; a malformed line refused on one line naming `/proc/self/status` | `src/session.rs` `session::tests::sig_ign_reads_int_and_hup_from_the_mask`, `sig_ign_reads_term_from_the_mask`, `sig_ign_with_none_set_ignores_nothing`, `a_malformed_sig_ign_line_is_refused_naming_the_file` (empty, `zz`, 20 digits, `0x1`, `1 2`), `a_missing_sig_ign_line_is_refused_naming_the_file` | INT+HUP, TERM, none, five malformed masks, no line | 4 of 5 fail at 73a9c43 (stub); `none_set` passes there, as the stub returns an empty mask |
| Group empty during the grace: no KILL; alive at its end: KILL | `session::tests::a_group_found_empty_during_the_grace_gets_no_kill`, `a_group_alive_at_the_end_of_the_grace_gets_kill`, `a_grace_the_clock_cannot_hold_kills_at_once`; e2e `run::a_session_that_ends_during_the_grace_exits_with_its_own_code`; existing `run::the_timeout_kills_the_session_and_its_children_and_leaves_no_process` | empty, alive, grace past the clock | first fails at 73a9c43 (`[15, 9]` vs `[15]`); the others pass there (preserved) |
| Absurd `--timeout`: wrong role and unknown mission get their own refusal | `run::an_absurd_timeout_does_not_hide_a_role_that_does_not_fit`, `run::an_absurd_timeout_does_not_hide_an_unknown_mission` | each with and without `--dry-run`; the unknown-mission line is compared to the one without `--timeout` | both fail at 1d4fce8 |
| Clock refusal: no "centuries", same with `--dry-run`, launches nothing | `run::the_clock_refusal_names_no_bound_in_years_and_launches_nothing` | dry and not; fix names `--timeout` and seconds, no "year" | fails at 1d4fce8 |
| Deadline computed after store, board and config are read | `run::the_deadline_starts_after_the_config_is_read`; code: `run.rs` `deadline(...)` called right before `spawn_and_wait` | the config is a FIFO written after 3 s, `--timeout 2`, session sleeps 1 s and exits 7 | fails at 1d4fce8 (timed out, 124); passes with 7 |
| Every other existing `run` test passes unchanged; the wording assertion named | all of `tests/cli/run.rs` | - | 31 of 31 pass; no existing assertion asserted "centuries", so none changed (see Assumptions) |
| fmt, clippy, tests; `run` e2e tests five times | commands below | - | all pass; 5 runs of 31 |
| Report maps each line | this table | - | - |

## Commands on the final commit (6fe5f2d)

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | all pass: cli unit 56, cli e2e 147, model 174, store 0 + 121, doctests 0 + 1 + 2 |
| `cargo test -p minifactory-cli --test cli -- run::`, five times in a row (on eeb1c49; 6fe5f2d only changes a `cfg_attr` that applies off unix) | 31 passed each time, 6.09 s, 6.13 s, 6.13 s, 6.15 s, 6.16 s |

## Tests run against the code before the change

- Milestone 1, tests commit 73a9c43 (old behaviour, with `stop_group` split into `stop` unchanged in behaviour and a stub parser). Failing there: the four parser tests above, `a_group_found_empty_during_the_grace_gets_no_kill`, `run::a_hangup_ignored_by_the_caller_stays_ignored_and_the_session_ends_by_itself`. Passing there, as expected: `sig_ign_with_none_set_ignores_nothing` (stub gives the empty mask), the two KILL tests and `run::a_session_that_ends_during_the_grace_exits_with_its_own_code` (old code also sends KILL only once the group is empty, where it lands on nobody), `run::a_hangup_to_run_under_a_timeout_reaches_the_session` (preserved behaviour).
- Milestone 2, tests commit 1d4fce8, in a worktree outside the repository with its own `CARGO_TARGET_DIR`: `run::` 27 passed, 4 failed, exactly the four new tests.

## Commits that changed tests

- 73a9c43 adds a `AGENT_WAIT` block to the fake agent script in `tests/cli/run.rs`: setup only, used by the new tests; no existing test sets it.
- No existing assertion changed. `common.rs` and `run/tests.rs` are untouched.

## Decisions where the mission left room

- `/proc/self/status` is read in `run.rs` just before the spawn and not on `--dry-run`, which launches nothing. If wrong: a dry run on a Linux system without `/proc` succeeds where a launch would be refused.
- The read sits between the plan and the timeout check. Why: it is a launch precondition, and the deadline must be the last thing before the spawn. If wrong: on a system without `/proc`, an absurd timeout gets the `/proc` refusal before the clock one.
- `stop_group` was split in the tests commit into a pure `stop` taking the signal and the probe as closures, with the old behaviour, so the absence of KILL is unit-testable: from outside, a KILL into an empty group has no visible effect. If wrong: none at run time.
- The grace e2e test cannot read the session's exit status from `run`, which reports `timed out` (out of scope). An outer shell that catches TERM records the inner session's code instead: 3 from its trap, 137 had KILL come first.
- The failure to read `/proc` has no end-to-end test: hiding `/proc` from one process needs a mount namespace. Its text comes from the same function as the parse errors, which the unit tests cover.

## Assumptions that turned out false

- The mission expected one existing assertion on the old wording. None asserts "centuries": `a_timeout_too_large_for_the_clock_is_refused_before_anything_launches` checks only `--timeout`, the value and `fix:`, and passes unchanged.

## Not done, and why

- Signal handling off Linux: out of scope (Accepted risks); `ignored_signals` returns an empty mask there, so all three are caught as before.

## Notebook candidates

None.
