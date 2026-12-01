# Report, MIS-0067

Built DEC-0045, which closes the gap NB-0211 describes: `run` launched every session fresh, though FLOW.md and DEC-0042 say the coder is resumed. Nothing in the code names a vendor; Claude Code appears only in `docs/getting-started.md`.

## What changed

1. **Agent session id.** `Session` gains `agent_session` and `resumed`, both optional, skipped when absent, so sessions stored before read back without them (model tests). `AgentSessionId` is a validated lowercase UUID; the model builds a v4 from 16 bytes and does no I/O. `run` draws the bytes with `getrandom`. `{agent_session}` is a placeholder of `command`, `resume` and `prompt`, and the placeholder lists in errors and in the guide name it.
2. **`resume` in agent.toml.** Parsed by the same function as `command` (same rules, same errors naming the key). The unknown-key message lists it.
3. **When to resume.** `resumable()` in `run.rs`, with a unit test for each condition false alone and for each case where it holds.
4. **Fallback.** `run` now loops over `launch_session` at most twice. A resumed session that ends `Exited` non-zero, with the mission board unchanged since before the launch, gets the line `resume of <id> failed, launching fresh` in its own log (and on stderr), then one fresh launch whose outcome is the outcome of `run`. Seven integration tests with a fake agent in `tests/cli/run_resume.rs`.
5. **Guide.** `--session-id {agent_session}` in `command`, a `resume` with `--resume {agent_session}`, the placeholder row, and a short section saying what it gives and that the agent's sessions are local to the machine. I read both flags in `claude --help` (2.1.333); a real resume was not run.

## Rulings

- **R1, fix rounds 1 and 2.** DEC-0045 says the role is the coder, but the code launches rounds 1 and 2 as role `fixer` (`turn()`; `fits()` refuses the coder there). I read it as FLOW.md does: a fixer launch at round 1 or 2 resumes the coder's session. The fixer of round 3 is fresh. The new session records its own role (fixer) with the coder's id. If wrong, rounds 1 and 2 start fresh.
- **R2, the last coder session** is the one of role coder on the mission that started last (ties by id). A fixer session never counts. If it has no id or ran on another host, the launch is fresh: an earlier coder session is not tried.
- **R3, "moves the mission"** means the board read after the process differs from the one read before the launch. A board that cannot be read counts as moved (no second launch). Only a non-zero `Exited` ending falls back: a timeout, an interrupt, a question asked, or a failure to launch never does.
- **R4, the log line** goes in the resumed session's log, before its end keeps the log (DEC-0044). The fresh session has an ordinary log.
- **R5.** `getrandom` is a new direct dependency, but already in the tree through tempfile: no new crate. `/dev/urandom` would not work on Windows, which the guide supports.

## Evidence

Last full run, commit before the final import change: `cargo fmt --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace` exit 0: model 304, CLI unit 423, CLI integration 625 (1 ignored, as before), store and others ok. After the final change (an import path only) I reran `run::` unit tests (105), `run_resume` (10) and clippy.
Without `resume`, the existing run tests pass unmodified. Test output stays in the tests' subprocesses and the sessions' logs (`MINIFACTORY_QUIET_AGENT`).
Tests that already passed against the stubs and guard preserved behaviour or the negative side of a condition: `without_resume_a_coder_called_back_starts_fresh`, `a_fresh_launch_that_fails_is_not_launched_again`, `a_mission_continued_on_another_host_starts_fresh`, and the `no_resume_*` unit tests, each paired with a test that fails without the code.

## Points outside the mission

- `crates/minifactory-cli/Cargo.toml` and `Cargo.lock` are outside `touches`: the dependency above needed them. Say if you would rather have another source of randomness.
- One existing unit test, `a_config_reads_the_command_and_the_prompt`, has `resume: None` added to its `AgentConfig` literal (setup only; no assertion changed). The tests of `plan` keep their calls through a small helper that shadows `plan`.
- The merge round is covered by the unit tests of `resumable()`, not by an integration test.
- A resumed session whose agent asks a question and stops is `Waiting`, not a failure: no fallback.

## Notebook candidates

- The fresh launch after a failed resume gets the same `MINIFACTORY_ANSWERS` as the resume would have: it is computed once per `run`.
- Rounds 1 and 2 after a fixer that fell back to fresh still resume the original coder id, not the fallback's: by R2 only coder sessions count.
