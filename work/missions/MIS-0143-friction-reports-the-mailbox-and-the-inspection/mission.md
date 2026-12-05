+++
id = "MIS-0143"
title = "Friction: `minifactory report` and the debrief, the mailbox that groups what may need improving, checkpoints as files, and the `inspection` agent writing `INS` reports; Health's Mailbox and Inspections sections"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0091", "DEC-0090", "DEC-0073", "DEC-0086", "DEC-0087", "DEC-0092", "DEC-0065", "DEC-0079"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0091-agents-report-friction-to-a-mailbox-and-an-inspection-triages-it.md",
  "docs/research/19-agent-self-reports.md",
  "crates/minifactory-events/src/lib.rs",
  "crates/minifactory-cli/src/agents.rs",
]
touches = [
  "crates/minifactory-model/src/friction.rs",
  "crates/minifactory-model/src/friction/**",
  "crates/minifactory-model/src/inspection.rs",
  "crates/minifactory-model/src/inspection/**",
  "crates/minifactory-model/src/event/**",
  "crates/minifactory-model/schemas/**",
  "crates/minifactory-model/src/agent.rs",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-events/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/report.rs",
  "crates/minifactory-cli/src/report/**",
  "crates/minifactory-cli/src/inspection.rs",
  "crates/minifactory-cli/src/inspection/**",
  "crates/minifactory-cli/src/agents.rs",
  "crates/minifactory-cli/src/agents/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/**",
  ".claude/skills/**",
  "rules/inspection/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

Agents know what slowed them down and have no way to say it. After this mission any role may run `minifactory report` with a `kind` from the closed list, `observed`, `workaround`, `cost`, `evidence` and `suspected-cause`; every skill ends with a five-field debrief where "nothing to report" is valid; neither ever blocks or fails a mission. Reports are events of the `report` source. One **mailbox** groups reports, debriefs, alerts of severity `inspection` and the reviews' declined tickets by kind, target and evidence, counting repeats; a broken tool or an instruction contradicting an accepted decision goes to the Inbox at once. Checkpoints are files in `rules/inspection/*.toml` (name, view, thresholds, recommendation), shipped with the ten first checkpoints of DEC-0091. The `inspection` agent (DEC-0073's optimizer renamed) runs every 50 missions from Settings, when an alert asks and the human agrees, or on demand; it sorts each group as corroborated, contradicted or uncheckable against the events by rules first, judges recurrence (three entries from two sessions), cost and actionability, looks for unreported friction (retries, long searches, failed commands, rejected edits), and writes `INS-NNNN` with each checkpoint's state against the last, what it sorted and set aside, and at most ten typed recommendations ranked by cost saved, which become `triage` tickets. A ticket links back to the reports it came from; when resolved, the next sessions concerned get one line "fixed since: ...". Health gains the Mailbox and Inspections sections.

## Scope

**Out of scope.**
- Improvements (`OPT`) and their trials: MIS-0145, which the inspection's recommendations feed once it exists.
- Classified human messages in the mailbox: MIS-0144 adds them as a mailbox input.

**Accepted risks.**
- Agents misreport (DEC-0091's research). Bounded: a report is a lead; only corroboration by events makes it count, and the inspection says which were contradicted.

**Review focus.**
- A failing `report` failing the session: milestone 1.
- A recommendation applied without the human: milestone 3.
- A checkpoint file with an unknown view: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **Reporting.** The report record and command, the debrief in every skill and in the instructions set, the `report` source.
2. **The mailbox and checkpoints.** Grouping and counts as a pure function over events; the two immediate Inbox kinds; checkpoint files parsed and validated against existing views.
3. **The inspection.** The agent through `agents inspection run`, triggers, corroboration rules, unreported friction views, `INS` records and tickets, the "fixed since" line.
4. **The view.** Health › Mailbox (groups with counts and states) and › Inspections (reports with each checkpoint's history).

## Checklist

- [ ] `report` with an unknown kind is refused; with a valid one it writes an event; when the warehouse is unwritable it prints the failure and exits 0, and the session goes on, shown by tests.
- [ ] Every skill under `.claude/skills/` and every file under `crates/minifactory-cli/instructions/` ends with the five-field debrief, shown by a test that reads them.
- [ ] Three reports of `tool-slow` on one command from two sessions form one group of count 3 marked recurrent; a `tool-failed` report puts one Inbox row at once, shown by tests.
- [ ] A checkpoint file naming an unknown view fails `rules check` naming the file and the view, shown by a test.
- [ ] A report "tests take 20 minutes" is corroborated when the recorded durations agree and contradicted when they show 2 minutes, by rule and without a model call, shown by tests with the fake agent.
- [ ] An inspection writes `INS-0001` with the ten checkpoints' states and at most ten recommendations, each a `triage` ticket linking its reports, shown by a test.
- [ ] After that ticket is `done`, the next coder session on a mission touching its target gets one "fixed since" line, shown by a `run --dry-run` test.
- [ ] `agents inspection status` says "in N missions" from Settings, shown by a test.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0125, MIS-0131, MIS-0134 (declined review tickets) and MIS-0139 (views and Health page).

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
