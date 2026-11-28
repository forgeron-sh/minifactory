# Review of MIS-0054

**Reviewed head:** 9f6ba688c41c51deb7a6b9982e68d4f8a1b65fac (base c92ea7d). Mission read at a0646831 (with the amendment adding `tests/cli/agents.rs`).

**Verdict: valid.**

Blocking findings: none. Chores: none.

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: all pass (cli binary 415 passed, 1 ignored; 290; 270; 247; 1; 2).
- Old code (base `src/`, new tests, own worktree and build directory): `marker::every_command_that_writes_refuses_a_malformed_marker_and_writes_nothing`, `marker::decision_propose_refuses_each_malformed_marker`, `marker::decision_propose_with_json_prints_the_failure_of_decision_accept` and `agents::no_actor_is_derived` fail. The read-side and exact-role tests of milestone 2 pass on old code, as the report says: they guard preserved behaviour.

## Checklist

| Line | Covering test |
| --- | --- |
| 32 writing commands refuse `Coder`, byte-equal to `decision accept`, empty stdout, `state_of` unchanged | `every_command_that_writes_refuses_a_malformed_marker_and_writes_nothing` (`WRITING`, 32 rows; `refused` asserts the three points) |
| `sync` leaves authority refs and local state unchanged | `sync_refused` via the `sync` row, `Pair::refs` before and after |
| `decision propose` refuses each `MALFORMED` value; `--json` equals `decision accept --json` | `decision_propose_refuses_each_malformed_marker`, `decision_propose_with_json_prints_the_failure_of_decision_accept` |
| One exhaustive match without `_`, called once; touches respected | `Command::writes` in `cli.rs` (every enum matched, no `_`), one call in `execute`; diff touches `cli.rs`, `main.rs`, `marker.rs`, `agents.rs` (amendment) only |
| Read set unchanged; `notebook`, `diff`, `drive status` still refuse | `a_read_command_ignores_a_malformed_marker` (8 commands, marker unset vs `Coder`), `the_read_commands_that_derive_their_actor_still_refuse_a_malformed_marker` |
| `init` and `agents` pass with `coder` and no marker; roles tests unchanged | `init_and_agents_pass_with_an_exact_role_and_with_no_marker`; `with_no_marker_decision_accept_still_passes_as_the_human` and `roles.rs` pass, untouched |
| fmt, clippy, tests, code rules | Run above; no unwrap, panic or `_` match in the diff |
| Report maps lines to proofs | Present. It states the old-code run was not done per row; I ran it at test level (above). |

The amendment is applied as written: in `no_actor_is_derived`, `agents --check` exits 0 under all six values, `agents` exits 0 under the four agent roles, and is refused with the marker line and writes no `AGENTS.md` under `human` and `bogus`. No other assertion in `agents.rs` changed.

## What I tried to break

- Real binary in a scratch repository: `init` with the marker `""`, `Coder` and non-UTF-8 bytes is refused with the DEC-0012 line, exit 1; `--json agents` under `Coder` prints the same failure value as the other commands; `list missions` under `Coder` still exits 0. No bypass.
- Public path: `execute` is the only dispatcher, called from `run` after parsing; no second path reaches a command. `view` keeps its own read (out of scope).
- Order of errors: changes as the mission accepts; no existing test depends on the old order.

## Process checks

- Tests before code: `e74ae79` (tests) precedes `9fa2503` (code); milestone 2 has no code and its tests follow. Not checked that `e74ae79` compiles alone beyond the fact that it adds only tests using existing helpers.
- Touched files are inside `touches`; no dependency added.
- Changed existing assertions: `refused` gains assertions; `a_read_command_ignores_a_malformed_marker` widened from one command to eight; `no_actor_is_derived` changed per the amendment. None weakened.

## Notebook candidates

None.

## Notebook upkeep

- NB-0061: propose `fixed`, by the code commit 9fa2503 (the six writing commands without an actor now refuse at dispatch).
