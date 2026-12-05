+++
id = "MIS-0242"
title = "Events: the runner starts the OTLP receiver for each session it launches, sends its events through the spool, and records the session's model, tokens and cost"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0087", "DEC-0090", "DEC-0106", "DEC-0110"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0087-telemetry-exact-counts-first-classified-signals-second.md",
  "work/decisions/DEC-0106-the-event-warehouse-of-a-project-lives-on-its-server.md",
  "crates/minifactory-events/src/lib.rs",
]
touches = [
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/session.rs",
  "crates/minifactory-events/**",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

MIS-0202 built the loopback OTLP receiver, the `claude-code` adapter and the session cost record, and left their use in `run.rs` for after the CLI rewrite. Since sessions now run under `runner start` (DEC-0110), this mission wires them there: for each session the runner launches with Claude Code, it starts a receiver keyed by the session, sets the agent's OTLP environment to it, forwards its events to the spool of MIS-0175, and at the end writes the session's model, tokens in, tokens out and cached input, equal to the sums of its events.

## Scope

**Out of scope.**
- New event sources: MIS-0203 and later.
- Agents other than Claude Code: they start no receiver and end normally.

**Accepted risks.**
- A session that exports nothing records zero tokens and says so in its end record.

**Review focus.**
- A receiver left listening after its session ends: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Wire it, tests first.** The runner starts one receiver per Claude Code session on a loopback port, passes it to the agent, closes it when the session ends, and a fake agent exporting a recorded OTLP file produces events in the spool and the session's cost on the server.

## Checklist

- [ ] A recorded OTLP export played by a fake agent under `runner start` gives events with the session id in the spool, and the session record holds model, tokens in, tokens out and cached input equal to their sums, shown by a CLI test.
- [ ] An agent command other than Claude Code starts no receiver and the session ends normally, shown by a test.
- [ ] After the session ends its receiver's port refuses connections, shown by a test.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0202 and MIS-0170 merged. Read the report of MIS-0202 first.

## Since DEC-0111 and DEC-0112

- The session's model, tokens and cost are no longer one record of sums: each session writes usage records per model, billing and speed (DEC-0112). The sums in the objective and the checklist are the sums of those records. MIS-0247 does the stamping of account and billing and waits for this mission; this one only wires the receiver and the spool.
- Needs MIS-0245 as well as MIS-0202 and MIS-0170.
