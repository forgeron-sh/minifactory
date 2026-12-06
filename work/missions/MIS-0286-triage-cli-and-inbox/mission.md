+++
id = "MIS-0286"
title = "Triage: `ticket recommend`, the Inbox row with its confirm and override keys, and the procedure moved from questions to recommendations"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0114",
  "DEC-0083",
  "DEC-0065",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0114-the-steward-is-dropped-and-a-triage-agent-treats-the-tickets.md",
  "work/missions/MIS-0265-the-triage-agent/mission.md",
  "crates/minifactory-cli/instructions/triage.md",
  "crates/minifactory-cli/src/view/act.rs",
]
touches = [
  "crates/minifactory-cli/src/ticket.rs",
  "crates/minifactory-cli/src/ticket/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/instructions/triage.md",
  "crates/minifactory-cli/src/instructions.rs",
  "instructions/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

The triage procedure writes its choice as a project question that begins "Recommend accept for ..." because a ticket had no recommendation. With MIS-0284 it has. After this mission `minifactory ticket recommend <TKT-ID> accept --priority P | wontdo --reason R | duplicate <TKT-ID>` writes the recommendation (the triage agent may; the server judges), `triage.md` uses it in place of the questions and the instructions version and changelog move, the Inbox shows a ticket with a recommendation as one row that says what is recommended and by whom, `y` confirms it (accepts or sets aside through the human's own gate) and `n` refuses it (the human's refusal of MIS-0284), and the ticket page shows the recommendation and its policy deadline.

## Scope

**Out of scope.**
- The sweep and the model: MIS-0284.
- The job: MIS-0285.

**Accepted risks.**
- None.

**Review focus.**
- The key `y` confirming a recommendation other than the one shown: milestone 2.
- The text still sending the agent to questions: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The command and the text, tests first.** `ticket recommend`, the procedure and the instructions version.
2. **The Inbox.** The row, the two keys and the ticket page.

## Checklist

- [ ] `ticket recommend` by the triage role writes a recommendation and by a coder is refused, shown by CLI tests.
- [ ] `triage.md` names `ticket recommend` and no question beginning with "Recommend", shown by the instructions test.
- [ ] The Inbox row of a recommended ticket names the action and the author, `y` accepts it and `n` clears it and records the refusal, shown by view tests.
- [ ] The ticket page shows the recommendation and the time it passes under `veto`, shown by a view test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0284 and MIS-0265 (the text this mission changes).
- Name the branch `claude/mis-0286-...` so CI runs `check mission`.
