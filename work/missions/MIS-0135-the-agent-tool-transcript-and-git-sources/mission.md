+++
id = "MIS-0135"
title = "Events: the `claude-code` source (a local OTLP/HTTP receiver keyed by session), the `transcript` and `git` sources, and every session recording its model, tokens and cached input"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0090", "DEC-0087", "DEC-0073", "DEC-0013"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0090-one-local-warehouse-of-raw-events-fed-by-declared-sources.md",
  "work/decisions/DEC-0087-telemetry-exact-counts-first-classified-signals-second.md",
  "docs/research/14-telemetry-and-friction.md",
  "crates/minifactory-cli/src/run.rs",
]
touches = [
  "crates/minifactory-events/**",
  "crates/minifactory-model/src/event/**",
  "crates/minifactory-model/schemas/**",
  "crates/minifactory-model/src/session.rs",
  "crates/minifactory-model/src/session/**",
  "crates/minifactory-store/src/**",
  "crates/minifactory-store/tests/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-cli/src/events.rs",
  "crates/minifactory-cli/src/events/**",
  "crates/minifactory-cli/tests/**",
  "Cargo.toml",
  "Cargo.lock",
]
drives = []
+++

## Objective

The warehouse of MIS-0125 holds only the CLI's own events, and no session records what it cost. After this mission a session launched by `run` or `agents <name> run` under Claude Code exports its OpenTelemetry events to a small OTLP/HTTP receiver in the CLI, which writes them as events keyed by the session (tool calls with durations, rejected tool calls and edits, permission changes, compactions, refusals, API errors, tokens in and out, cached input, cost), with prompt text off in the export. The `transcript` source reads the human's messages to agents from local transcripts, with pasted logs, diffs and tool output stripped. The `git` source records commits, merges and reverts. Each session record holds its model, tokens in and out and cached input, so Cost needs no estimate.

## Scope

**Out of scope.**
- Classifying messages: MIS-0144.
- Pages: MIS-0139.

**Accepted risks.**
- The receiver listens on localhost only, for the life of the session it serves. Accepted: it accepts nothing from another host.

**Review focus.**
- A session whose agent is not Claude Code: milestone 1 (no receiver, no failure).
- Transcript excerpts carrying an environment value: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The receiver and the `claude-code` adapter.** Started by `run` with the session id, the agent's environment set to export to it; OTLP/HTTP JSON decoded into events; recorded OTLP payloads replayed in tests.
2. **`transcript` and `git`.** Each adapter with its recorded input and expected output; transcript stripping of pasted blocks.
3. **Session cost.** The session record gains model, tokens and cached input, summed from the `claude-code` events at the session's end.

## Checklist

- [ ] A recorded OTLP export of one session becomes events with the session id, one per tool call with its duration, plus tokens and cost, shown by a replay test.
- [ ] `run` with an agent command other than Claude Code starts no receiver and the session ends normally, shown by a test with the fake agent.
- [ ] The receiver refuses a connection from a non-loopback address, shown by a test.
- [ ] A transcript fixture with a pasted 200-line log and a diff yields the human's own sentences only, and an environment value present in it is masked, shown by tests.
- [ ] A scratch repository with a commit, a merge and a revert yields three `git` events, ingested once when run twice, shown by a test.
- [ ] A session record after a recorded run holds model, tokens in, tokens out and cached input equal to the sums of its events, shown by a test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0125 and MIS-0131 (factory agents' sessions). Parallel with MIS-0133 and MIS-0134.
- Read Claude Code's current OpenTelemetry documentation for the event names and environment variables, and cite the page in the report; do not rely on memory.
