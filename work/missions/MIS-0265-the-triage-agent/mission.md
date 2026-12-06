+++
id = "MIS-0265"
title = "Triage: the server queues a `triage` job when tickets wait in triage, and the agent treats them through the gate"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = [
  "DEC-0114",
  "DEC-0065",
  "DEC-0074",
  "DEC-0102",
  "DEC-0110",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0114-the-steward-is-dropped-and-a-triage-agent-treats-the-tickets.md",
  "work/decisions/DEC-0065-work-to-do-is-a-ticket.md",
  "work/decisions/DEC-0074-factory-settings-gate-policies-and-preferences.md",
  "work/missions/MIS-0184-ticket-commands-closing-mission-and-rules/report.md",
  "work/missions/MIS-0181-gate-policies-applied/mission.md",
  "work/missions/MIS-0167-the-server-dispatches-and-run-asks/mission.md",
]
touches = [
  "crates/minifactory-model/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/settings.rs",
  "crates/minifactory-cli/src/ticket.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/triage.md",
  "crates/minifactory-cli/src/instructions.rs",
  "instructions/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

After this mission the `triage` agent of DEC-0114 does its work. The server queues a `triage` job a settle time after a ticket enters `triage`, the factory setting `triage` is `auto` or `manual` and `triage_batch` caps the tickets of one job, and `minifactory run --triage` releases a held one. The agent's text reads each ticket (not a question) with the Product, the Architecture, the decisions, the open missions, deliveries and tickets, and does one thing per ticket: accept, won't do, link or mark duplicate, group into a draft delivery with `origin = triage`, ask a non-blocking question at the project scope, or shape (move to `shaping` or write a draft mission request). Its move out of `triage` goes through the gate `gate.triage-ticket`: under `human` it is only a recommendation on the ticket, shown in the Inbox next to it, under `veto` it passes at its deadline unless refused, under `auto` it passes. A ticket of type risk is only ever recommended.

## Scope

**Out of scope.**
- Deciding risks, merging tickets of different types, or writing missions: the agent proposes, the `author` writes.
- The model of the agent beyond the Settings model key of the roles.

**Accepted risks.**
- The agent's judgement is not tested beyond its actions: a fake agent drives the tests.

**Review focus.**
- A move out of `triage` that passes under `human` without the human: milestone 1.
- Two triage jobs for one ticket, or a job queued for tickets already treated: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The job and the gate.** The server queues one `triage` job per batch after the settle time, none while one is queued or running, with `triage_batch` oldest tickets; the recommendation is a field of the ticket that the gate function reads; `triage` and `triage_batch` are Settings keys changed by the human only.
2. **The agent and the Inbox.** `triage.md` in full, the instructions version and changelog, `run --triage`, and the Inbox row of a recommended ticket with the keys to confirm or override it.

## Checklist

- [ ] A ticket in `triage` whose recommendation (or whose gate under `veto`) is past its deadline is accepted by the server's sweep with no session running, and one that is `auto` passes at once, through the `Due::PassGate` of `sweep.rs` or a new `Due::AcceptTicket` if the gate is not there yet, shown by sweep and server tests; MIS-0184 left this undone.
- [ ] A ticket entering `triage` queues one `triage` job once, and five tickets entering together queue one, shown by server tests with a fake clock.
- [ ] Under `human` the agent's accept leaves the ticket in `triage` with a recommendation; under `auto` it moves to `backlog`; under `veto` it moves at the deadline unless refused, shown by one test each.
- [ ] A ticket of type risk is only recommended under every policy, shown by a test.
- [ ] Under `manual` the job waits `held` and `run --triage` releases it, shown by a CLI test.
- [ ] A batch of more than `triage_batch` tickets treats the oldest ones and leaves the rest for the next job, shown by a test.
- [ ] The group action writes a draft delivery with `origin = triage` and never an initiative, shown by a test with the fake agent.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0264 (the role), MIS-0181 (gate policies) and MIS-0167 (the server starts jobs by itself).
- MIS-0184's report ("Not done") says the sweep does not accept tickets by itself under `auto` or `veto`: the item above is that work, in `crates/minifactory-model/src/sweep.rs` and `crates/minifactory-server/src/sweep.rs`, which the touches cover through `minifactory-model/**` and `minifactory-server/**`.
- Read DEC-0114 before the first line: it says what the agent is and is not.
- Name the branch `claude/mis-0265-...` so CI runs `check mission`.
