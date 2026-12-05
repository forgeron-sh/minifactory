+++
id = "MIS-0183"
title = "Tickets: the six ticket types with one status line in the model and on the server, note kinds of those types removed"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0065", "DEC-0067", "DEC-0046", "DEC-0050", "DEC-0074", "DEC-0076", "DEC-0081", "DEC-0082", "DEC-0083", "DEC-0084"]
context = [
  "CLAUDE.md",
  "work/plan.md",
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/delivery.rs",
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
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/event/registry.rs",
  "crates/minifactory-model/src/debt.rs",
  "crates/minifactory-model/src/initiative.rs",
  "crates/minifactory-model/schemas/dev.minifactory.ticket.recorded.v1.json",
  "crates/minifactory-store/src/layout.rs",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/tests/store/group.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/view/ticket.rs",
  "crates/minifactory-events/src/cli_source.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
]
drives = []
+++

## Objective

This mission delivers the ticket kinds and their status rule. It is one slice of the feature below, first written as one mission, MIS-0129, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0177 merged first.

The feature as a whole, of which this slice does only its own milestones:

> Defects, debt, risks and alerts are typed notes with four life cycles, and nothing ties them to the mission that does the work. After this mission work to do is a **ticket** with the base of DEC-0046, a `priority`, a `source`, and one of six types: Bug `DEF`, Incident `ALR`, Risk `RSK`, Debt `DBT`, Task `TSK`, Request `REQ` (Question `QST` is MIS-0132). Every ticket has one status line, `triage → backlog → planned → in progress → done`, or `won't do` with a reason, and `shaping` for a request a pitch answers. Leaving `triage` is a gate under the policy of MIS-0128. `planned`, `in progress` and `done` follow the mission that declares the ticket in `closes`, never set by hand. Existing `DEF`, `DBT`, `RSK` and `ALR` notes are read once into tickets as DEC-0065 maps their statuses; each `NTE` becomes `notes/NTE-NNNN.md` in the project drive (DEC-0067). Rules select tickets instead of notes. `minifactory ticket` lists, shows, writes and triages; `minifactory mission new --closes <ID>` writes a mission that closes one. A ticket linked to a GitHub issue keeps its number, and its `done` closes the issue. The view shows Tickets in the top group with a page per type under it, boards with the columns of DEC-0081, the views of DEC-0084, the acts `v`, `l`, `x`, and triage rows in the Inbox.

## Scope

**Out of scope.**
- The commands, the closing mission and the rules: MIS-0184.
- The pages: MIS-0185.
- Questions as tickets, their route and their closing destinations: MIS-0132. `QST` notes stay as they are until then.
- Traps (`TRP`) and research notes: MIS-0136 and MIS-0137, which retire the note family.
- The `shaping` state's link to pitches: MIS-0138 sets it; here the state exists and nothing enters it.

**Accepted risks.**
- A GitHub issue closed by hand while its ticket is open is not reopened. Accepted: the issue is a view, never the source (DEC-0065).

**Review focus.**
- A ticket moved to `planned`, `in progress` or `done` by hand: milestone 1.
- The migration losing a note's links, scope or author, or run twice: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** The ticket type, its six kinds with their DEC-0046 properties, the status line and its transitions, the derivation of `planned`, `in progress` and `done` from the closing missions' states, and `won't do` with a reason.
2. **The store and the migration.** Tickets in the store; the one-time read of `DEF`, `DBT`, `RSK`, `ALR` notes with the status map of DEC-0065, and of `NTE` notes into project drive files keeping their id in the first line; idempotent.

## Checklist

- [ ] `ticket` refuses to set `planned`, `in progress` or `done` by hand, for each of the six types, shown by a test per type.
- [ ] The server judges tickets: any role writes one, the human alone leaves triage or says won't do, and no role moves `planned`, `in progress` or `done`, one test per type.
- [ ] Deferred to the follow-up: `git grep -n "Defect\|Debt\|Risk\|Alert" crates/minifactory-model/src/note*` hits nothing.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0129; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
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

## Refreshed on 2026-12-05 against main

MIS-0177 is merged, and it is the only slice this one depends on in `work/plan.md`. MIS-0127 (mission states) and MIS-0128 (gate policies) are not needed for the model: `flow::MissionState` already exists, and the steward's right to leave triage waits for MIS-0180. This slice is the model, the protocol and the server, as MIS-0177 was; the CLI waits for MIS-0147 PR 2.

- **Provisional identifier.** A ticket is `TKT-NNNN`, one counter, its type a field. DEC-0065 gives each type its prefix (`DEF`, `ALR`, `RSK`, `DBT`, `TSK`, `REQ`), but `DEF`, `DBT`, `RSK` and `ALR` still name the notes the CLI uses. The follow-up that removes those notes gives the tickets their prefixes and counters.
- **Deferred to that follow-up, after MIS-0147 PR 2 and DEC-0110:** removing `Defect`, `Debt`, `Risk` and `Alert` from the notes (the checklist line with `git grep`), and every CLI command. The kept notes are untouched here.
- **Not here, MIS-0184:** the `closes` field of a mission and the writer that appends `Followed` when a mission changes state. The model gives it `TicketStatus::following` and `Ticket::follow`; the server refuses `Followed` to every role until then.
- **Dropped by DEC-0109:** the migration of existing notes, so milestone 2 is the protocol and the server only.
