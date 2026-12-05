+++
id = "MIS-0260"
title = "Events: `minifactory report` writes through the spool when a server is named, not to the local warehouse"
status = "ready"
difficulty = "low"
model = "sonnet"
decided = [
  "DEC-0090",
  "DEC-0106",
]
context = [
  "CLAUDE.md",
  "work/missions/MIS-0176-events-query-on-the-server/report.md",
  "work/missions/MIS-0175-events-sent-from-a-spool/report.md",
  "work/missions/MIS-0225-report-and-the-debrief/report.md",
  "crates/minifactory-cli/src/report.rs",
]
touches = [
  "crates/minifactory-cli/src/report.rs",
  "crates/minifactory-cli/src/client/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-events/**",
]
drives = []
+++

## Objective

`report.rs` is the one place that still writes the machine's raw warehouse. After this mission it sends its event through the spool of MIS-0175 whenever a server is named, so it arrives when the server is back, and keeps its local write only when no server is named. A session that calls `report` still never fails because of the network.

## Scope

**Out of scope.**
- Removing the no-server local write.
- Any new event type.

**Accepted risks.**
- None.

**Review focus.**
- `report` failing a session when the server is away: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Report through the spool.** Use the `Sink` the spool implements, with the same envelope and scrub as today.

## Checklist

- [ ] With a server named and away, `report` exits 0 and the event waits in the spool, then reaches the server when it returns, shown by a CLI test.
- [ ] With no server named, the local write is unchanged, shown by the existing test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing: MIS-0175 and MIS-0225 are merged.
- Name the branch `claude/mis-0260-...` so CI runs `check mission`.
