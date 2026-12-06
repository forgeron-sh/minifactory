+++
id = "MIS-0284"
title = "Triage: a ticket carries a recommendation, the sweep accepts a recommended ticket when its gate allows, and the server refuses a risk to an agent"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0114",
  "DEC-0065",
  "DEC-0074",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0114-the-steward-is-dropped-and-a-triage-agent-treats-the-tickets.md",
  "work/missions/MIS-0184-ticket-commands-closing-mission-and-rules/report.md",
  "crates/minifactory-model/src/ticket.rs",
  "crates/minifactory-model/src/sweep.rs",
  "crates/minifactory-server/src/sweep.rs",
]
touches = [
  "crates/minifactory-model/src/ticket.rs",
  "crates/minifactory-model/src/ticket/**",
  "crates/minifactory-model/src/sweep.rs",
  "crates/minifactory-model/src/sweep/**",
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/**/*tests*",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

A ticket in `triage` has nothing for the sweep to read, so `Due::PassGate` returns nothing for `Gate::TriageTicket` and a ticket recommended under `veto` is never accepted (reports of MIS-0184 and MIS-0265). After this mission a ticket event `Recommended` holds the action (`accept` with a priority, `wont_do` with a reason, or `duplicate` of another ticket), who recommended it and when; the latest recommendation is on the ticket. The sweep of the model and that of the server read it: under `auto` an agent's recommendation passes at once, under `veto <delay>` it passes at its deadline unless the human refused it, under `human` it waits for the human. A ticket of type risk is never passed by the sweep or by an agent, whatever the policy, and the server refuses the agent's direct move. A refusal by the human clears the recommendation and records that it was refused, so the agent does not recommend it again.

## Scope

**Out of scope.**
- The `ticket recommend` command and the Inbox row: MIS-0286.
- Queueing the triage job: MIS-0285.

**Accepted risks.**
- None.

**Review focus.**
- A recommendation passing under `human`: milestone 1.
- A risk passing under any policy: milestone 1.
- A refused recommendation recommended again: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The event and the sweep, tests first.** `TicketEvent::Recommended`, the ticket's current recommendation, `Due::AcceptTicket` in both sweeps.
2. **Refusals.** The server refusal of a risk to an agent, the human's refusal of a recommendation.

## Checklist

- [ ] Under `auto` a recommended ticket is accepted at once, under `veto 1h` only after the hour and not if refused, under `human` never by the sweep, shown by sweep tests with a fake clock.
- [ ] A ticket of type risk is not accepted by the sweep or by an agent under any policy, shown by one test per policy.
- [ ] A recommendation the human refused is cleared and a second recommendation of the same action by an agent is refused with the reason, shown by tests.
- [ ] A duplicate recommendation moves the ticket to `won't do` linked to the other ticket when it passes, shown by a test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing: MIS-0184 is merged.
- Name the branch `claude/mis-0284-...` so CI runs `check mission`.
