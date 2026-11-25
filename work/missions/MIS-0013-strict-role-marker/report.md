Blocked: "cargo test --workspace passes" (checklist line 8); question: may `crates/minifactory-cli/tests/cli/boundary.rs`, outside the mission's touches, change so that `a_failed_boundary_save_leaves_the_exit_code_and_stdout_unchanged` runs its human case (`review not-valid`, line 191) with `MINIFACTORY_ROLE` unset instead of set to `human`?

Started 2026-11-25T15:01:16Z, finished 2026-11-25T15:09:04Z (UTC, `date -u`).

Every other checklist line is covered. Format and lint pass on `9b05501`. The workspace's tests pass except that one test, which fails because DEC-0012 now refuses the marker `human` it sets.

## What was built

**Milestone 1.** `Actor::from_marker` in `src/actor.rs` now returns `Result<Actor, Failure>`. With no marker, it gives `Actor::Human`. With exactly `author`, `coder`, `reviewer` or `fixer`, it gives that agent. Any other value gives a one-line `Failure` with the text `cannot run with MINIFACTORY_ROLE="<value>": a role marker that is set must be exactly one of author, coder, reviewer, fixer (DEC-0012); fix: unset MINIFACTORY_ROLE, or set it to one of them`.

**Milestone 2.** `Actor::from_env` returns that result. It reads the variable with `var_os` and converts the value lossily, so a non-UTF-8 value is refused like any other unknown value (the risk the mission accepts). `owned_by` now returns the actor. Every call site of the written set propagates the refusal with `?` as its first statement, before parsing an id, opening the store or writing anything. In `fix.rs`, `milestone.rs` and `review.rs`, the boundary save used to read the marker a second time after the write. It now receives the actor that `owned_by` returned. Searching for `from_env|owned_by` at `08a2820` found no call site outside the written set.

## Checklist, line by line

| Line | Tests | Variants | Evidence |
|---|---|---|---|
| Unset is the human, the four words are agents, the seven values are refused on one line naming the variable and the value | `src/actor.rs` `no_marker_is_the_human`, `an_agent_role_marker_makes_an_agent_actor`, `any_other_marker_is_refused_on_one_line_naming_the_variable_and_the_value` | `None`; the 4 words; `""`, `human`, `human via mcp`, `Coder`, ` coder`, `coder `, `agent:coder`, plus `orchestrator` | The refusal test failed at tests commit `78cfb52` (it panicked at the first value) and passes at `518e23e`. Unit tests: 48 of 48 pass. |
| Each command of the written set, run with `MINIFACTORY_ROLE=Coder`, exits 1 with one line naming the value and leaves `state_of` unchanged | `tests/cli/marker.rs` `every_command_that_derives_its_actor_refuses_a_malformed_marker_and_writes_nothing` | The 19 commands, one case each, in a repository where the human could run the decision and mission gates, `milestone start` and the drive commands | Fails on `08a2820` (the first case is accepted and exits 0). Passes on `9b05501`, 3 runs of 3. |
| `decision accept` refuses each malformed value; unset still passes as the human | `marker.rs` `decision_accept_refuses_each_malformed_marker`, `with_no_marker_decision_accept_still_passes_as_the_human` | The 7 values; unset | The first test fails on `08a2820` and passes on `9b05501`. The second passes on both (preserved behaviour). |
| Each agent word keeps its rights | The existing tests of `roles.rs`, `drive.rs` and `diff.rs` | All roles | Assertions unchanged, all pass on `9b05501`. |
| `Coder` with `list missions` exits 0 and prints the same as unset | `marker.rs` `a_read_command_ignores_a_malformed_marker` | stdout and stderr compared | Passes on both commits (preserved behaviour). |
| `run`: unset still gives the child the exact role word; `Coder` is refused before any session starts | `run.rs` `the_session_runs_in_the_current_directory_with_the_exact_role_marker`, `dry_run_shows_the_exact_role_word_and_refuses_a_malformed_marker` | Unset; `""`, `agent:coder`, `Coder`, `human` (`agent:reviewer`, `Reviewer` in the dry run) | Both tests fail on `08a2820` and pass on `9b05501`. In both, `setup.ran()` is false after a refusal. |
| The replaced tests are listed with the rule that replaces them | See "Commits that changed tests" | - | - |
| `cargo fmt`, clippy and `cargo test --workspace` pass | - | - | fmt and clippy pass. Tests: **blocked**, 1 failure outside touches (see the first line). |
| The report maps each line to evidence | This table | - | - |

## Commands on the final commit (`9b05501`)

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `cargo test --workspace --no-fail-fast`: exit 101.
  - minifactory unit tests: 48 passed.
  - cli: 139 passed, 1 failed (`boundary::a_failed_boundary_save_leaves_the_exit_code_and_stdout_unchanged`).
  - model: 174 passed.
  - store: 121 passed.
  - doc tests: 0, 1 and 2 passed.
- `cargo test -p minifactory-cli --test cli -- race:: marker::`, run 3 times: 9 of 9 passed each time.

## Tests run against the code before the change

I created a worktree at `08a2820` and copied in `tests/cli` from tests commit `86a5be5`, with a separate build directory:

- **Failing there (5):**
  - `marker::every_command_that_derives_its_actor_refuses_a_malformed_marker_and_writes_nothing`
  - `marker::decision_accept_refuses_each_malformed_marker`
  - `roles::a_marker_that_is_not_an_agent_role_passes_no_human_gate`
  - `run::the_session_runs_in_the_current_directory_with_the_exact_role_marker`
  - `run::dry_run_shows_the_exact_role_word_and_refuses_a_malformed_marker`
- **Passing there, as expected for preserved behaviour:** `marker::with_no_marker_decision_accept_still_passes_as_the_human` and `marker::a_read_command_ignores_a_malformed_marker`.

## Commits that changed tests

Each of these changed assertions that encoded the rule DEC-0012 reverses. Every other assertion is unchanged.

- **`actor.rs` `anything_else_is_the_human`** (`78cfb52`): replaced by `no_marker_is_the_human` and `any_other_marker_is_refused_...`.
  - Old assertion: every set value is the human.
  - Rule that replaces it (DEC-0012): a set value that is not exactly an agent role is refused.
  - The unset case keeps its assertion.
- **`actor.rs` `require_human_accepts_the_human`** (`78cfb52`): one assertion used the marker `"human"` as the human, which is the reversed rule. It now uses the unset marker. The refusal test covers `"human"`. The mission did not name this test.
- **Setup only** (`78cfb52`): the other `actor.rs` tests call `.unwrap()` on the new `Result`.
- **`roles.rs` `anything_but_an_agent_role_marker_is_the_human`** (`86a5be5`): becomes `a_marker_that_is_not_an_agent_role_passes_no_human_gate`.
  - The same five markers are each refused on `decision accept`, with nothing written.
  - The human, with the marker unset, then passes the gate.
- **`run.rs` `the_session_runs_in_the_current_directory_with_the_exact_role_marker`** (`86a5be5`):
  - The unset case keeps its assertions.
  - The four malformed markers are refused, and no session runs.
- **`run.rs` `dry_run_shows_the_exact_role_word_whatever_marker_the_human_caller_has`** (`86a5be5`): renamed to `dry_run_shows_the_exact_role_word_and_refuses_a_malformed_marker`.
  - The unset case is kept.
  - The malformed markers are refused.
  - The mission did not name this test. It encoded the same reversed rule, and `run.rs` is inside touches.

## Decisions where the mission left room

- **The value is quoted with Rust's `{:?}`.** Why: `""`, ` coder` and `coder ` stay visible on one line, and a newline is escaped. Cost if wrong: an odd value is shown with backslash escapes, which is cosmetic.
- **`owned_by` returns the actor, and `fix::step` and `milestone::declare` take it as a parameter.** Why: the boundary save after the write read the marker again. Reading it once, before anything is written, means a refusal can never come after a write. Cost if wrong: a signature change in two private helpers.
- **In milestone 1's code commit, `from_env` still read a refusal as the human.** Why: changing its type forces every call site to change, and that is milestone 2's work. Milestone 2 removed that behaviour.

## Assumptions that turned out false

- The mission names three tests that encode the old rule. Two more do inside touches (`require_human_accepts_the_human` and the `run.rs` dry-run test), and one does outside touches: `boundary.rs` `a_failed_boundary_save_leaves_the_exit_code_and_stdout_unchanged`, line 191, runs `review not-valid` with `MINIFACTORY_ROLE=human`.
  - I tried `reviewer` in place of `human`: the test still fails, because no boundary warning is printed then.
  - So the case needs the marker unset. That means changing its helper `same_but_warned`, which always sets a marker through `run_as`.
  - It is a setup change, but outside touches, so I left the file unchanged.
- `mission new` creates DRV-0001 as the mission's drive, with the imposed layout. The `marker.rs` setup therefore saves `findings/a.md` there.

## Not done, and why

- `boundary.rs`: outside touches, see the first line. The change I propose: let `same_but_warned` take `Option<&str>` for the marker, and pass `None` at line 191.

## Notebook candidates

- NB-0035 and NB-0058 are settled by this mission. The reviewer can propose them `fixed`.
- `crates/minifactory-cli/tests/cli/boundary.rs` at `9b05501`: its helper `same_but_warned` can only run with a marker set, so it cannot express "the human". This is the cause of the block above.
