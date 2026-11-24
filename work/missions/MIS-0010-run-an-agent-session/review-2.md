# MIS-0010 review (full lane, round 2)

Reviewed: PR #23, branch `claude/mis-0010-run-session`, head `f123f44`. Round 1: `claude/mis-0010-review-1`, `review.md`, one blocking finding (B1).

## Verdict: valid

No blocking finding. B1 is fixed: every `Instant` addition in the crate is now checked, the deadline is computed before anything is spawned, and the new test fails on the code before the fix.

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | all pass: cli unit 26, cli end to end 115 (one more than round 1), model 174, store 0 + 114, doctests 0 + 1 + 2 (432 tests) |
| `run::` end-to-end tests, 5 times in a row | 24 passed each time; 3.96 s, 3.77 s, 3.90 s, 3.93 s, 3.97 s (wall 3.9 to 4.1 s) |

## B1, re-verified from my own code

- **Every clock addition.** `grep` for `Instant`/`Duration` in `crates/minifactory-cli/src`: the only additions left are `run.rs:399` (`checked_add` of the user's seconds) and `session.rs:163` (`checked_add(GRACE)`, which skips the grace rather than panics). `wait_until` and `stop_group` only compare instants, and `sleep(POLL)` is a constant. No other arithmetic on the deadline remains.
- **Order.** The deadline is computed in `run::run` after the human gate and the agent-role check, before the store is opened, the turn is checked, the config is read or anything is spawned. `session::spawn_and_wait` now takes an `Option<Instant>`, so the session code does no arithmetic on user input.
- **Test fails before the fix.** Worktree at `2750903` (the tests commit alone, on the round 1 code), own `CARGO_TARGET_DIR`: it builds on its own, and `run::a_timeout_too_large_for_the_clock_is_refused_before_anything_launches` fails with `overflow when adding duration to instant`. At `f123f44` it passes.
- **Mutation.** Putting back an unchecked `Instant::now() + Duration::from_secs(seconds)` at `run.rs:399` makes the new test fail with the same panic.
- **Scope of the fix.** `118160b..f123f44` touches `run.rs`, `session.rs`, `tests/cli/run.rs` (30 lines added, none removed) and `fix-round-1.md`. All inside `touches`. No existing assertion changed. No dependency change.

## What I tried to break

From a scratch crate outside the repository (depends on `minifactory-store` by path, drives the built binary), with a real bare authority and two real clones synced through it, and real threads:

1. **Odd and huge `--timeout` values**, each with and without `--dry-run`, a fake agent that exits 5:

   | Value | Result |
   | --- | --- |
   | `i64::MAX - uptime - 100` (the largest the clock holds, minus a margin) | launches, exit 5, no panic; with `--dry-run` exit 0, nothing launched |
   | `i64::MAX - uptime + 100`, `i64::MAX`, `i64::MAX + 1`, `u64::MAX` | exit 1, one line naming `--timeout` and the value, with a fix; the agent never ran; `--json` prints the usual `{"error":…}` |
   | `u64::MAX + 1`, `0`, `-1`, `1.5`, `0x10`, `""`, `" 5"`, `1e3` | refused by clap, exit 1, nothing launched |
   | `+5`, `u64::MAX / 1e9` | accepted as numbers, launch, exit 5 |

   No case panics or leaves a process.
2. **A huge but holdable timeout passes the status on**: `--timeout 9223372036854775441` with an agent exiting 42 gives 42; so do `1` and `2`.
3. **Eight threads at once behind a barrier**, four in each clone, `--timeout 1`, agent with a `sleep 300` child: all eight exit 124 in 2.68 to 2.70 s, and every child is gone in `/proc`. The mission stays `ready` on the board of clone b, and its store opens.
4. **Refusal order with a huge timeout**: an agent caller still gets the DEC-0010 gate first. A wrong role (`reviewer` on a ready mission) and an unknown mission (`MIS-9999`) get the `--timeout` refusal instead of their own. Both are exit 1 and nothing launches, so no checklist line changes (notebook candidate R2).
5. **Mutations on the rest of the PR**, to check the earlier tests still bite: sending TERM and KILL to the leader only in `stop_group` fails `run::the_timeout_kills_the_session_and_its_children_and_leaves_no_process`. Not setting the role variable on the child fails `the_child_gets_the_exact_role_word_whatever_the_caller_had` and `the_one_environment_change_is_the_exact_role_word`.

## Checklist

| Line | Covering test | Holds |
| --- | --- | --- |
| `--dry-run` prints command, arguments, one env change; spawns nothing | `run::dry_run_prints_the_command_the_arguments_and_the_one_environment_change`, `run::dry_run_with_json_prints_the_plan_as_one_value` | yes |
| Child's `MINIFACTORY_ROLE` is exactly the role word | unit `the_child_gets_the_exact_role_word_whatever_the_caller_had`, `the_one_environment_change_is_the_exact_role_word`; `run::the_session_runs_in_the_current_directory_with_the_exact_role_marker` | yes (mutation above) |
| Missing or malformed config names file and key, spawns nothing | `run::a_missing_config_names_the_file_and_launches_nothing`, `run::a_malformed_config_names_the_file_and_the_key_and_launches_nothing`, `run::a_config_that_is_not_toml_names_the_file_and_the_line` | yes |
| Each role refused in a state that does not fit, accepted in the one that fits | `run::each_role_is_accepted_only_in_the_state_that_fits_it`, unit `a_role_is_accepted_only_on_its_turn`, `the_turn_is_read_from_the_state_and_the_round` | yes |
| An agent actor of any role is refused, one test per role | `run::run_is_refused_to_an_author_session`, `…_coder_…`, `…_reviewer_…`, `…_fixer_…` | yes |
| Timeout kills the child and its children; a test shows none is left | `run::the_timeout_kills_the_session_and_its_children_and_leaves_no_process` | yes, for children that stay in the group (round 1 N1) |
| Exit status of the session is the exit status of `run` | `run::the_exit_status_of_the_session_is_the_exit_status_of_run`, `run::a_session_ended_by_a_signal_exits_as_a_shell_reports_it`, `run::a_timeout_too_large_for_the_clock_is_refused_before_anything_launches` | yes (B1 fixed) |
| fmt, clippy, tests pass | commands above | yes |

The tests-first findings of round 1 still hold for the earlier commits. The fix round's tests commit compiles on its own and fails before the fix.

## Notebook candidates

- Round 1's N1 to N7 still stand as written. The fix round did not touch them, as `fix-round-1.md` says.
- **R1** (`run.rs:406`): the fix text says "a few centuries". The real limit is about 292 billion years minus the uptime. The advice works, but it does not say where the limit is.
- **R2** (`run.rs:396`): the clock check runs before the mission is read and before the turn check. With an absurd timeout, a wrong role or an unknown mission gets the `--timeout` refusal, not its own. Nothing launches either way, but a human who fixes the timeout only then learns the role was wrong.
- **R3** (`run.rs:396`): the deadline now starts before the store and the config are read, so that time counts against `--timeout`. It is milliseconds here, as the fix report says, but it would grow if reading the board ever fetches.
- **R4** (`session.rs:163`): the branch where the clock cannot hold the grace has no test. It is reached only after waiting out a deadline within two seconds of the clock's maximum, so this is only a note.
