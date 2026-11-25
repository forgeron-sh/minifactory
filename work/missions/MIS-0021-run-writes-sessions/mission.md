+++
id = "MIS-0021"
title = "run: record each agent session in the refs, with a heartbeat, and refuse a second running one"
status = "ready"
lane = "full"
difficulty = "high"
model = "opus"
decided = ["DEC-0010", "DEC-0013", "DEC-0016"]
context = ["CLAUDE.md", "work/decisions/DEC-0016-sessions-are-recorded-in-refs.md", "work/missions/MIS-0020-session-entity/report.md", "crates/minifactory-model/src/session.rs", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/tests/cli/run.rs", "work/notebook/NB-0051-two-runs-of-one-role-both-launch.md"]
touches = ["crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/run/tests.rs", "crates/minifactory-cli/src/session.rs", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/src/failure.rs", "crates/minifactory-cli/tests/cli/run.rs", "crates/minifactory-cli/tests/cli/run_sessions.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/tests/cli/common.rs", "crates/minifactory-cli/Cargo.toml", "Cargo.lock"]
drives = []
+++

## Objective

MIS-0020 built the `Session` entity (`SES-NNNN`) and its reading; nothing writes it yet, and `run` launches an agent without a trace in the refs (NB-0051). After this mission, per DEC-0016, `minifactory run` creates a session before it launches the agent, gives the agent its identifier in `MINIFACTORY_SESSION`, writes a heartbeat at the session's interval while the agent runs, and writes the end (exit code, timeout or interrupt) when it stops; each write is pushed to the authority when one is configured, and a failed push never stops the agent. `run` refuses a role on a mission while a `running` session of that role exists there, and records a `stale` one as `lost` before it launches. `list sessions`, `show`, `log` and `board` (MIS-0020) then show what runs.

## Scope

**Out of scope.**
- Questions and answers (DEC-0017): a later mission; this one only passes `MINIFACTORY_SESSION`, which it will use.
- A dashboard: a later mission.
- Recording sessions not launched by `run` (a session started by hand): DEC-0016 covers sessions `run` launches.
- `--dry-run` writing a session: a dry run launches nothing and writes nothing.

**Accepted risks.**
- Two `run` of one role started within the same instant on two clones that have not synced: both may launch; the authority keeps both sessions, and the human sees two running. DEC-0016 detects, it does not lock across machines.
- The heartbeat is written between polls of the agent: a store write that blocks delays the next heartbeat, never the agent.

**Review focus.**
- The second `run` of one role while the first is `running`: refused, nothing launched, nothing written (milestone 2).
- A session left `running` forever: every way `run` ends (agent exit, timeout, interrupt forwarded, launch failure after the session was created) writes the end (milestone 2).
- A failed push (no authority reachable) stopping or failing the agent (milestone 2).

## Milestones

1. **The session's lifecycle as pure decisions, tests first.** In `run.rs` (exists), pure functions decide: from the sessions of a mission at a time, whether a role may launch (refused with the running session's identifier, host and start; allowed when none runs; allowed with the stale ones to record as `lost`); the heartbeat interval, read from `agent.toml` as the optional key `heartbeat_seconds` (a positive integer, default 300; zero, negative or not an integer is a config issue naming the key), and when the next heartbeat is due; and the `Ending` for each way `run` ends (exited with a code, timed out, interrupted by a forwarded signal). The host is the machine's name as the operating system gives it (rustix `uname` on Unix, which needs its `system` feature added in `crates/minifactory-cli/Cargo.toml` with its reason; `COMPUTERNAME` on Windows; `unknown` when absent). Unit tests in `run/tests.rs` written first: each launch decision; each `heartbeat_seconds` value; heartbeat due times; each ending. Leaves the writes to milestone 2.

2. **run writes the session, end to end, tests first.** Before the spawn, after every refusal `run` already makes, `run` records each stale session of that role on the mission as `lost`, allocates and creates the session through the store, and sets `MINIFACTORY_SESSION=<SES-ID>` in the agent's environment beside the role marker. While waiting (the `tick` of `wait_until` in `crates/minifactory-cli/src/session.rs`, exists), it appends a heartbeat when one is due. When the agent stops, or when the spawn fails after the session was created, it appends the end. After each write it pushes the session's ref to the configured authority when there is one; a push failure prints one warning line on stderr and nothing else changes. `--json` output gains `session`. End-to-end tests in `tests/cli/run_sessions.rs`, through the binary with the fake agent of `tests/cli/run.rs` and `heartbeat_seconds = 1`, written first: a run creates one session that ends `exited` with the agent's code, and the agent saw `MINIFACTORY_SESSION`; an agent sleeping three seconds leaves at least two heartbeats; a timeout ends it `timed out`; a second `run` of the same role while the first runs (started in the background) is refused with one line naming the session, launches nothing and writes no session; a stale session (written through the store with an old heartbeat) is recorded `lost` and the new run launches; with an authority, the session reaches it; with an authority that cannot be reached, the agent still runs to its end and one warning line is printed. Existing `run` tests keep their assertions; tests that compare the repository before and after a run now expect the session refs and say so in the report.

## Checklist

- [ ] The launch decision, the `heartbeat_seconds` key, the heartbeat due times and the ending of each way `run` stops are pure functions with unit tests that fail before the code.
- [ ] A run creates exactly one session before the agent starts, the agent sees `MINIFACTORY_SESSION` with its identifier, and the session ends with the agent's exit code, shown by an end-to-end test.
- [ ] While the agent runs, heartbeats are written at the interval (at least two for an agent of three seconds at `heartbeat_seconds = 1`), shown by an end-to-end test.
- [ ] A timeout ends the session `timed out`; a spawn that fails after the session was created ends it, never leaving it `running`, shown by end-to-end tests.
- [ ] A second `run` of the same role on the same mission while the first is `running` is refused with one line naming the running session, launches nothing and writes no session, shown by an end-to-end test that fails before the change.
- [ ] A `stale` session of that role is recorded `lost` and the new run launches, shown by an end-to-end test.
- [ ] With an authority, each session write reaches it; with an unreachable authority, the agent runs to its end, `run` returns its code, and one warning line is printed, shown by end-to-end tests.
- [ ] `--dry-run` writes no session, shown by an end-to-end test.
- [ ] Preserved behaviour: the existing `run` tests pass with their assertions unchanged, except before/after repository comparisons that now include the session refs, each named in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the `run` end-to-end tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

DEC-0016 is the rule; MIS-0020's report describes the `Session` model and the store calls that exist for it (allocate, append, list, read) and `read.rs`'s `sessions_of`, which this mission reuses. NB-0051 is settled here; the reviewer proposes it `fixed`. NB-0080 (the model accepts `Lost` while a session still runs): `run` records `lost` only for a session whose state is `stale` at that time; settling the model side is not this mission.

Files: the orchestrator searched the code for every file this change must touch; `touches` lists them, tests included. A new `StoreError` variant is not expected; if one is needed, its arms are in `failure.rs` and every exhaustive match the compiler names, and if one of those is outside `touches`, stop and say so in the report.

Choices made by the author:
- `heartbeat_seconds` in `agent.toml` (DEC-0013's file): the interval is a property of the machine's setup, and tests need a short one.
- `MINIFACTORY_SESSION` passed to the agent: the questions mission (DEC-0017) links a question to the session that asked it.
- Push after each write, best effort: DEC-0016 makes the refs the view from other machines; a push failure never stops an agent, as for drives.

If a change is needed outside `touches`, stop and say so in the report.
