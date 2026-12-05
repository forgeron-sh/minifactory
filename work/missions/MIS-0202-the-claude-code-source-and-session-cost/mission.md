+++
id = "MIS-0202"
title = "Events: a loopback OTLP receiver per session, the `claude-code` source, and each session's model, tokens and cached input"
status = "ready"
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
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-cli/src/live.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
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

This mission delivers the receiver, the adapter and session cost. It is one slice of the feature below, first written as one mission, MIS-0135, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0175 merged first.

The feature as a whole, of which this slice does only its own milestones:

> The warehouse of MIS-0125 holds only the CLI's own events, and no session records what it cost. After this mission a session launched by `run` or `agents <name> run` under Claude Code exports its OpenTelemetry events to a small OTLP/HTTP receiver in the CLI, which writes them as events keyed by the session (tool calls with durations, rejected tool calls and edits, permission changes, compactions, refusals, API errors, tokens in and out, cached input, cost), with prompt text off in the export. The `transcript` source reads the human's messages to agents from local transcripts, with pasted logs, diffs and tool output stripped. The `git` source records commits, merges and reverts. Each session record holds its model, tokens in and out and cached input, so Cost needs no estimate.

## Scope

**Out of scope.**
- Two sources: MIS-0203.
- Classifying messages: MIS-0144.
- Pages: MIS-0139.

**Accepted risks.**
- The receiver listens on localhost only, for the life of the session it serves. Accepted: it accepts nothing from another host.

**Review focus.**
- A session whose agent is not Claude Code: milestone 1 (no receiver, no failure).

## Milestones

Each milestone is a commit, tests first.

1. **The receiver and the `claude-code` adapter.** Started by `run` with the session id, the agent's environment set to export to it; OTLP/HTTP JSON decoded into events; recorded OTLP payloads replayed in tests.
2. **Session cost.** The session record gains model, tokens and cached input, summed from the `claude-code` events at the session's end.

## Checklist

- [ ] A recorded OTLP export of one session becomes events with the session id, one per tool call with its duration, plus tokens and cost, shown by a replay test.
- [ ] `run` with an agent command other than Claude Code starts no receiver and the session ends normally, shown by a test with the fake agent.
- [ ] The receiver refuses a connection from a non-loopback address, shown by a test.
- [ ] A session record after a recorded run holds model, tokens in, tokens out and cached input equal to the sums of its events, shown by a test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0135; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Depends on MIS-0125 and MIS-0131 (factory agents' sessions). Parallel with MIS-0133 and MIS-0134.
- Read Claude Code's current OpenTelemetry documentation for the event names and environment variables, and cite the page in the report; do not rely on memory.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
