# MIS-0010 review (full lane, round 1)

Reviewed: PR #23, branch `claude/mis-0010-run-session`, head `118160b`.

## Verdict: not valid

One blocking finding.

**B1. `--timeout` panics after the session is spawned and leaves it orphaned.** `crates/minifactory-cli/src/session.rs:129` computes `Instant::now() + timeout`, which panics on overflow. `--timeout` accepts any `NonZeroU64` (`cli.rs`), so `minifactory run MIS-0001 coder --timeout 18446744073709551615` (or `9223372036854775807`) prints a Rust panic and exits 101. The addition runs inside `command.spawn().and_then(...)`, so the child is already running: I reproduced it with an agent that runs `sleep 120`. After the panic, the sleep was still alive with PPID 1 in its own process group (`process_group(0)`), so nothing will ever stop it. This breaks the CLAUDE.md rule "no unwrap, panic … outside tests" and the checklist line "the exit status of the session is the exit status of `run`". Why it blocks: it breaks a CLAUDE.md rule and makes a checklist line false. Fix: compute the deadline with `checked_add` before spawning, and refuse a value too large with a one-line failure naming `--timeout` (or cap it), plus a test.

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace` | all pass: cli unit 26, cli end to end 114, model 174, store 0 + 114, doctests 0 + 1 + 2 (431 tests) |
| `run::` end-to-end tests, 5 times in a row | 23 passed each time; 3.82 s, 3.81 s, 3.93 s, 3.97 s, 3.99 s (wall 4.0 to 4.1 s) |

## Checklist

| Line | Covering test | Holds |
| --- | --- | --- |
| `--dry-run` prints command, arguments, one env change; spawns nothing | `run::dry_run_prints_the_command_the_arguments_and_the_one_environment_change`, `run::dry_run_with_json_prints_the_plan_as_one_value` (both check the agent's mark file is absent) | yes |
| Child's `MINIFACTORY_ROLE` is exactly the role word whatever the caller had | unit `the_child_gets_the_exact_role_word_whatever_the_caller_had` (unset, empty, `human`, `agent:coder`, `Coder`, each agent role), `the_one_environment_change_is_the_exact_role_word`; end to end `run::the_session_runs_in_the_current_directory_with_the_exact_role_marker`. Mutation: removing `command.env` fails 2 unit tests | yes |
| Missing or malformed config names file and key, spawns nothing | `run::a_missing_config_names_the_file_and_launches_nothing`, `run::a_malformed_config_names_the_file_and_the_key_and_launches_nothing` (7 cases, with and without `--dry-run`), `run::a_config_that_is_not_toml_names_the_file_and_the_line` | yes |
| Each role refused in a state that does not fit, accepted in the one that fits | `run::each_role_is_accepted_only_in_the_state_that_fits_it` (every state written through the store, including running after a not-valid verdict and review after a round), unit `a_role_is_accepted_only_on_its_turn`, `the_turn_is_read_from_the_state_and_the_round` | yes |
| An agent actor of any role is refused, one test per role | `run::run_is_refused_to_an_author_session`, `..._coder_...`, `..._reviewer_...`, `..._fixer_...` | yes |
| Timeout kills the child and its children; a test shows none is left | `run::the_timeout_kills_the_session_and_its_children_and_leaves_no_process` (leader, child, TERM-deaf child, checked in `/proc`). Mutation: signalling the leader only makes it fail | yes, for children that stay in the group (see N1) |
| Exit status of the session is the exit status of `run` | `run::the_exit_status_of_the_session_is_the_exit_status_of_run`, `run::a_session_ended_by_a_signal_exits_as_a_shell_reports_it` | **no**: B1 |
| fmt, clippy, tests pass | commands above | yes |

## Tests first

Each tests commit compiles on its own (`cargo build -p minifactory-cli --all-targets` at `9022aa3`, `75e36b2`, `621d469`, `e091c9d`, `8eb61ab`, each worktree with its own `CARGO_TARGET_DIR`). Run against the code before them:

- `9022aa3` (on the base plus a stub): all 13 new unit tests fail and all 9 new end-to-end tests fail.
- `75e36b2` (on milestone 1 code): `the_turn_is_read_from_the_state_and_the_round`, `a_role_is_accepted_only_on_its_turn`, `a_human_role_never_fits`, `run::each_role_is_accepted_only_in_the_state_that_fits_it` and `run::a_refused_role_is_refused_before_the_config_is_read` fail. `every_state_is_covered` passes: it checks the test's own table, not the code.
- `621d469` (on milestone 2 code): 4 fail: the exit status, signal status, timeout and JSON timeout tests. `the_session_runs_in_the_current_directory_with_the_exact_role_marker`, `the_session_inherits_stdin_stdout_and_stderr` and `the_role_marker_reaches_the_session_and_never_runs_later_commands` already pass, because milestone 1 code (`d632ee5`) already spawned the session with `status()`, before any test for spawning was committed.
- `e091c9d` was written after the code, as the report says. I checked the report's claim: with the forwarding disabled, `an_interrupt_to_run_under_a_timeout_reaches_the_session` fails.
- `8eb61ab` (on milestone 3 code): all 4 per-role gate tests fail.

There are no changed existing tests. Two new tests were edited in code commits: `braces_that_are_no_placeholder_stay_as_they_are` (`d632ee5`, raw string delimiter only) and `the_timeout_fails_with_json_too` (`ebc3aad`, reads the last stdout line). In both, only the setup changed; the assertions are the same. Every touched file is in `touches` or is the report. Dependencies: `rustix` (already in the tree) and `signal-hook` 0.3 (MIT/Apache-2.0), each with a reason in `Cargo.toml`.

## What I tried to break

From a scratch crate outside the repository (depends on `minifactory-store` and `minifactory-model` by path, drives the built binary with real threads and a real bare authority and clone):

1. Eight threads, behind a barrier, run `run MIS-0001 coder` at once: all exit 0, and 8 sessions start. The mission stays `ready`. Nothing claims a mission at launch (N3).
2. While `run` waits, the session writes to the store (`mission ready MIS-0002` as the human): this succeeds, so `run` holds no store lock.
3. Inside a coder session, `minifactory run MIS-0001 coder --dry-run` is refused (exit 1). With `env -u MINIFACTORY_ROLE` it passes: this is the known shape of DEC-0010 (the gate's own fix text says so), not something new here.
4. A child started with `setsid` under `--timeout 1`: `run` exits 124 after 2.6 s, and the child is still alive. The report admits this (N1).
5. Caller ignores HUP (`trap '' HUP`, as `nohup` does). Started directly, the agent has `SigIgn=…0001`. Started under `run`, it has `SigIgn=…0000`. A HUP sent to `run --timeout 60` is forwarded and ends the session in 24 ms with exit 129 (N2).
6. A config `command = ["env", "MINIFACTORY_ROLE=human", ...]`: the session sees `role=[human]` (N4).
7. In a fresh clone synced from the authority, `run --dry-run` reads the clone's board and works. The turn check reads the local board, so an unsynced clone can launch a role that is stale.
8. `--timeout 18446744073709551615`: panic after spawn, orphaned session (B1).

Public API: `LaunchPlan::command` is the only path to a `Command`, and it always sets the marker. The bypasses I found are N4 (the configuration) and attack 3 (the existing DEC-0010 shape). Neither goes through an open trait or a closure.

## Notebook candidates

- **N1** (`session.rs:121`): a descendant that calls `setsid` or `setpgid` escapes the timeout. Agent CLIs often spawn their tool shells detached in order to kill them by group, so this may be common with real agents. Catching it needs a cgroup or `PR_SET_CHILD_SUBREAPER`.
- **N2** (`session.rs:92`): registering handlers for INT, TERM and HUP replaces an inherited `SIG_IGN`. The session then gets the default action, and under `--timeout` `run` forwards a signal the caller chose to ignore. As a result, `nohup minifactory run …` does not protect the session. One option is to leave a signal alone when it is ignored at startup.
- **N3**: two `run` of the same role on the same mission both launch. A launch changes no state, as the mission asks. Whether `run` should refuse a second live session is open.
- **N4**: `.minifactory/agent.toml` sits in the working tree that agent sessions write to. A coder session can rewrite the command that the human's next `run … reviewer` executes, including the role marker it sets. The location comes from the mission, so this is a question for a decision, not a fix here.
- **N5**: spawning was written in milestone 1 (`d632ee5`), before the milestone 3 tests for it. So three of those tests pass on the code before them and prove nothing in the tests-first order.
- **N6** (`session.rs:171`): after the group is found empty, `stop_group` still sends KILL to the pgid. Harmless unless the pgid is reused in that instant; skipping KILL on `SRCH` removes the window.
- **N7**: a session that exits 124 by itself cannot be told from a timeout by its exit code alone (stderr differs, as with `timeout(1)`).
