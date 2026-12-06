+++
id = "MIS-0259"
title = "Alerts: the server runs the alert rules of the project over the events it receives"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0090",
  "DEC-0104",
  "DEC-0106",
]
context = [
  "CLAUDE.md",
  "work/missions/MIS-0176-events-query-on-the-server/report.md",
  "crates/minifactory-server/src/warehouse.rs",
  "crates/minifactory-server/src/sweep.rs",
  "crates/minifactory-model/src/event.rs",
]
touches = [
  "crates/minifactory-server/**",
  "crates/minifactory-model/src/event.rs",
  "crates/minifactory-model/src/event/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

Alert rules (`alert::evaluate`) ran in the local `events ingest`, which MIS-0176 removed, so no alert is raised anywhere. After this mission the server evaluates the alert rules of the project over each batch of events it appends to the warehouse, reading the rules from a rules directory of the project, and records a fired alert once for the same cause.

## Scope

**Out of scope.**
- A CLI command to edit the rules; they are files of the project.
- The Inbox row of an alert beyond what already exists.

**Accepted risks.**
- A rule file that does not parse stops the evaluation of the other rules: it must be reported and the rest run.

**Review focus.**
- One alert written again on each batch for the same cause: milestone 1.
- Evaluation inside the warehouse writer lock, slowing ingestion: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Rules on the server.** Locate the rules directory in the project config, parse it at start and on change, run `alert::evaluate` on each appended batch outside the writer lock, and write each new alert once, keyed by rule and cause.

## Checklist

- [ ] A batch of events matching a rule writes one alert, and the same batch cause again writes none, shown by a server test.
- [ ] A rules file that does not parse is reported and the other rules still run, shown by a server test.
- [ ] Appending events does not wait for the evaluation, shown by a test where the evaluation is made slow.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing: MIS-0176 is merged.
- Name the branch `claude/mis-0259-...` so CI runs `check mission`.
