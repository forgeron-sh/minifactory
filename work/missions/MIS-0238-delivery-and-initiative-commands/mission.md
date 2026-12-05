+++
id = "MIS-0238"
title = "Deliveries: `minifactory delivery` and `minifactory initiative` commands on the client, and the steward proposing draft deliveries"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0063", "DEC-0010", "DEC-0051", "DEC-0109", "DEC-0110"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0063-initiative-is-strategic-and-delivery-groups-missions.md",
  "work/decisions/DEC-0051-a-steward-proposes-initiatives-every-n-missions.md",
  "work/decisions/DEC-0110-the-cli-is-the-factory-and-the-server-starts-the-work-by-itself.md",
  "work/missions/MIS-0177-deliveries-and-initiatives-in-the-model/report.md",
  "work/missions/MIS-0178-delivery-and-initiative-commands-and-the-steward/report.md",
  "crates/minifactory-cli/src/mission.rs",
]
touches = [
  "crates/minifactory-cli/src/delivery.rs",
  "crates/minifactory-cli/src/delivery/**",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-cli/src/initiative/**",
  "crates/minifactory-cli/src/actor.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/rules.rs",
  "crates/minifactory-model/src/rule.rs",
  "crates/minifactory-model/src/rule/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-cli/instructions/steward.md",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

MIS-0177 and MIS-0178 gave the server the delivery and the initiative, their moves, their gates and the decision that plans them. After this mission the human and the agents reach them from the CLI: `delivery` and `initiative` with `list`, `show`, `new`, `plan`, `start`, `review`, `done`, `abandon`, and `achieve`, `drop`, `measure` for the initiative, each a protocol call judged by the server, and the steward's rule action writes a draft delivery with `origin = steward` and the tickets or notes it gathered. It writes no initiative.

## Scope

**Out of scope.**
- The Initiatives and Deliveries pages: MIS-0179.
- Ticket gathering beyond what exists at the time: the steward gathers the tickets or notes the record offers then.

**Accepted risks.**
- The steward lists notes and tickets through the commands that exist when it runs.

**Review focus.**
- An agent role passing a move the model reserves to the human: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The commands, tests first.** The verbs above on the client; `plan` writes a proposed decision naming the record, as MIS-0178 built; each move but the draft is refused to each agent role with the server's gate failure; `measure` by an agent updates `current` and appends to the history, and changing the target by an agent is refused.
2. **The steward.** The rule action writes a draft delivery with `origin = steward` and what it gathered, and never an initiative.

## Checklist

- [ ] `delivery plan DLV-x` and `initiative plan INI-x` write a proposed decision naming the record and the move; accepting it moves the record to `planned`, shown by CLI tests against an in-process server.
- [ ] Each move but the draft is refused to author, coder, reviewer, fixer and steward with the gate failure, for both kinds, shown by one test per role.
- [ ] `initiative measure INI-x <value>` by an agent updates `current` and appends to its history; changing the target by an agent is refused, shown by CLI tests.
- [ ] A steward session's rule action writes a draft delivery with `origin = steward`, and no initiative, shown by a test with the fake agent.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0237 (the names) and MIS-0178 (the server side) merged. The text of the former MIS-0126 milestone 3 lists the verbs.
- Use the client of MIS-0147; add no store type.
