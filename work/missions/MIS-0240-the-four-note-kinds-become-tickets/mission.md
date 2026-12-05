+++
id = "MIS-0240"
title = "Tickets: the notes of kinds `DEF`, `DBT`, `RSK` and `ALR` are removed from the CLI and the model, each ticket type gets its own id prefix, and the commands read tickets"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0065", "DEC-0067", "DEC-0109", "DEC-0110"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0065-work-to-do-is-a-ticket.md",
  "work/decisions/DEC-0067-notes-are-retired.md",
  "work/decisions/DEC-0109-the-server-is-the-only-store-and-the-git-refs-store-is-removed.md",
  "work/missions/MIS-0183-tickets-in-the-model/report.md",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/note.rs",
]
touches = [
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/note/**",
  "crates/minifactory-model/src/defect.rs",
  "crates/minifactory-model/src/defect/**",
  "crates/minifactory-model/src/debt.rs",
  "crates/minifactory-model/src/debt/**",
  "crates/minifactory-model/src/risk.rs",
  "crates/minifactory-model/src/risk/**",
  "crates/minifactory-model/src/alert.rs",
  "crates/minifactory-model/src/alert/**",
  "crates/minifactory-model/src/ticket.rs",
  "crates/minifactory-model/src/ticket/**",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/id/**",
  "crates/minifactory-model/src/rule.rs",
  "crates/minifactory-model/src/rule/**",
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/schemas/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/note/**",
  "crates/minifactory-cli/src/rules.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/tests/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

MIS-0183 added tickets to the model and the server with a provisional id `TKT` and one counter, and left the four note kinds that tickets replace (`Defect`, `Debt`, `Risk`, `Alert`) in place because the CLI used them. After this mission, once MIS-0147 is merged in full, those four kinds are gone from the model and the CLI, each ticket type has its own prefix (`DEF`, `DBT`, `RSK`, `ALR`), and every command and view that listed those notes lists tickets. Free notes (`NTE`), traps and research notes stay until MIS-0207 and MIS-0204 to MIS-0206.

## Scope

**Out of scope.**
- The `ticket` commands and the closing mission's effect: MIS-0184. The Tickets pages: MIS-0185.
- Removing `NTE`, `TRP`, `RES`, `WAT`, `QST` notes: MIS-0207 and the slices before it.
- Migrating stored notes: dropped by DEC-0109.

**Accepted risks.**
- A project holding notes of the four removed kinds refuses to open with the schema message of DEC-0109.

**Review focus.**
- A rule that selected notes of one of the four kinds and now selects nothing: milestone 2.
- The `status` and Inbox listing of those kinds: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The prefixes and the removal, tests first.** Each of the six ticket types gets its id prefix and counter in the model and the server; `Defect`, `Debt`, `Risk` and `Alert` and their code are deleted from the model and the CLI; the server refuses the older schema.
2. **The readers.** Rules, `list`, `show`, `search`, the Inbox and the view read tickets where they read these notes, with the same selection and the same action.

## Checklist

- [ ] `git grep -n "Defect\|Debt\|Risk\|Alert" crates/minifactory-model/src/note*` hits nothing, shown in the report.
- [ ] A rule that selected notes of type `DEF` selects tickets of type `DEF` with the same action, shown by the existing rule tests moved to tickets.
- [ ] Each of the six types allocates ids from its own counter and shows its prefix in `list` and `show`, shown by server and CLI tests.
- [ ] The Inbox lists a ticket in `triage` where it listed an open defect, shown by a test.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0183 and MIS-0147 (all pull requests) merged. Read the report of MIS-0183 first.
- Search the CLI with the behaviour's own words (`NoteType::Defect`, `ListedType::Debt`) and list the tests made false in the report.
