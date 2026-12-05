+++
id = "MIS-0129"
title = "Tickets: defects, incidents, risks, debt, tasks and requests as ticket types with one status line that the closing mission moves; notes of those types migrated, free notes become drive files; the Tickets pages"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0065", "DEC-0067", "DEC-0046", "DEC-0050", "DEC-0074", "DEC-0076", "DEC-0081", "DEC-0082", "DEC-0083", "DEC-0084"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0065-work-to-do-is-a-ticket.md",
  "work/decisions/DEC-0067-notes-are-retired.md",
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-model/src/rule.rs",
  "docs/prototypes/factory-shell.py",
]
touches = [
  "crates/minifactory-model/src/ticket.rs",
  "crates/minifactory-model/src/ticket/**",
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
  "crates/minifactory-model/src/plain_note.rs",
  "crates/minifactory-model/src/plain_note/**",
  "crates/minifactory-model/src/rule.rs",
  "crates/minifactory-model/src/rule/**",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/**",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/id/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/ticket.rs",
  "crates/minifactory-cli/src/ticket/**",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/note/**",
  "crates/minifactory-cli/src/notebook.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-cli/src/rules.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/github.rs",
  "crates/minifactory-cli/src/github/**",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

Defects, debt, risks and alerts are typed notes with four life cycles, and nothing ties them to the mission that does the work. After this mission work to do is a **ticket** with the base of DEC-0046, a `priority`, a `source`, and one of six types: Bug `DEF`, Incident `ALR`, Risk `RSK`, Debt `DBT`, Task `TSK`, Request `REQ` (Question `QST` is MIS-0132). Every ticket has one status line, `triage → backlog → planned → in progress → done`, or `won't do` with a reason, and `shaping` for a request a pitch answers. Leaving `triage` is a gate under the policy of MIS-0128. `planned`, `in progress` and `done` follow the mission that declares the ticket in `closes`, never set by hand. Existing `DEF`, `DBT`, `RSK` and `ALR` notes are read once into tickets as DEC-0065 maps their statuses; each `NTE` becomes `notes/NTE-NNNN.md` in the project drive (DEC-0067). Rules select tickets instead of notes. `minifactory ticket` lists, shows, writes and triages; `minifactory mission new --closes <ID>` writes a mission that closes one. A ticket linked to a GitHub issue keeps its number, and its `done` closes the issue. The view shows Tickets in the top group with a page per type under it, boards with the columns of DEC-0081, the views of DEC-0084, the acts `v`, `l`, `x`, and triage rows in the Inbox.

## Scope

**Out of scope.**
- Questions as tickets, their route and their closing destinations: MIS-0132. `QST` notes stay as they are until then.
- Traps (`TRP`) and research notes: MIS-0136 and MIS-0137, which retire the note family.
- The `shaping` state's link to pitches: MIS-0138 sets it; here the state exists and nothing enters it.

**Accepted risks.**
- A GitHub issue closed by hand while its ticket is open is not reopened. Accepted: the issue is a view, never the source (DEC-0065).

**Review focus.**
- A ticket moved to `planned`, `in progress` or `done` by hand: milestone 1.
- Two missions closing the same ticket, one abandoned: milestone 3.
- The migration losing a note's links, scope or author, or run twice: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** The ticket type, its six kinds with their DEC-0046 properties, the status line and its transitions, the derivation of `planned`, `in progress` and `done` from the closing missions' states, and `won't do` with a reason.
2. **The store and the migration.** Tickets in the store; the one-time read of `DEF`, `DBT`, `RSK`, `ALR` notes with the status map of DEC-0065, and of `NTE` notes into project drive files keeping their id in the first line; idempotent.
3. **The CLI, the closing mission and the rules.** `minifactory ticket {list,show,new,accept,wontdo}`, the triage gate through the policy function, `mission new --closes` and the `closes` field, the ticket line following the mission's state in the orchestrator, rules selecting tickets with the same actions, the role instructions writing tickets where they wrote notes, GitHub issue close on `done` through the interface of MIS-0127.
4. **The view.** Tickets and its type pages, boards, views, acts, and the Inbox's triage rows after questions.

## Checklist

- [ ] `ticket` refuses to set `planned`, `in progress` or `done` by hand, for each of the six types, shown by a test per type.
- [ ] A ticket in `backlog` named by a mission's `closes` is `planned` while the mission is draft or ready, `in progress` while it runs, `done` when it merges, and back to `backlog` when the mission is abandoned, shown by an orchestrator test.
- [ ] Two missions close one ticket; the first abandoned and the second merged leave it `done`, shown by a test.
- [ ] On a fixture store holding a `DEF` `open`, a `RSK` `accepted`, an `ALR` `acknowledged`, a `DBT` `fixed` and an `NTE`, the migration yields `backlog`, `won't do` (reason `accepted`), `backlog`, `done`, and the file `notes/NTE-NNNN.md` in the project drive, each keeping its id, scope, author and links; a second run changes nothing, shown by store tests.
- [ ] A ticket written by an agent starts in `triage`, one written by the human in `backlog`; `ticket accept` by an agent is refused under policy `human` and passes under `auto`, shown by tests.
- [ ] A rule that selected notes of type `DEF` selects tickets of type `DEF` with the same action, shown by the existing rule tests moved to tickets.
- [ ] A ticket with a GitHub issue number closes the issue through the fake when it becomes `done`, shown by a test.
- [ ] The Tickets page shows columns triage, backlog, shaping, planned, in progress, done and the seven views of DEC-0084; the Bugs page lists `DEF` and `ALR` only when opened from the Bugs view; type pages show under Tickets only while one is open, shown by draw tests.
- [ ] `l` on a backlog ticket runs `mission new --closes <ID>`; `v` on a triage ticket accepts it, shown by key tests.
- [ ] `git grep -n "Defect\|Debt\|Risk\|Alert" crates/minifactory-model/src/note*` hits nothing.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0126 (scope `delivery`), MIS-0127 (mission states, GitHub interface) and MIS-0128 (gate policies). Rebase on them before milestone 3.
- Exists, reuse: the four note modules carry the properties and their closed lists; move them, do not rewrite them. `note/import.rs` shows how a one-time read was done for the notebook.
- After this mission the note family holds only `TRP`, `QST`, `RES` and `WAT`; say so in the report.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
