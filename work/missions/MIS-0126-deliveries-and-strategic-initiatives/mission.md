+++
id = "MIS-0126"
title = "The initiative of DEC-0048 becomes a delivery (DLV), and a new strategic initiative (INI) with a measure and a target, through model, store, CLI, steward and view"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0063", "DEC-0068", "DEC-0048", "DEC-0051", "DEC-0046", "DEC-0047", "DEC-0010", "DEC-0076", "DEC-0081", "DEC-0082", "DEC-0083", "DEC-0084"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0063-initiative-is-strategic-and-delivery-groups-missions.md",
  "work/decisions/DEC-0068-a-decision-says-what-we-gain-and-risk-and-carries-a-delta.md",
  "crates/minifactory-model/src/initiative.rs",
  "crates/minifactory-cli/src/initiative.rs",
  "docs/prototypes/factory-shell.py",
]
touches = [
  "crates/minifactory-model/src/initiative.rs",
  "crates/minifactory-model/src/initiative/**",
  "crates/minifactory-model/src/delivery.rs",
  "crates/minifactory-model/src/delivery/**",
  "crates/minifactory-model/src/id.rs",
  "crates/minifactory-model/src/id/**",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/**",
  "crates/minifactory-model/src/drive.rs",
  "crates/minifactory-model/src/drive/**",
  "crates/minifactory-model/src/note.rs",
  "crates/minifactory-model/src/note/**",
  "crates/minifactory-model/src/rule.rs",
  "crates/minifactory-model/src/rule/**",
  "crates/minifactory-model/src/role.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/initiative.rs",
  "crates/minifactory-cli/src/delivery.rs",
  "crates/minifactory-cli/src/delivery/**",
  "crates/minifactory-cli/src/decision.rs",
  "crates/minifactory-cli/src/drive.rs",
  "crates/minifactory-cli/src/notes.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/note/**",
  "crates/minifactory-cli/src/rules.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/instructions/steward.md",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

The entity that groups missions is called initiative (DEC-0048), and nothing holds the result aimed at over a period. After this mission the grouping entity is a **delivery** (`DLV`), with every property DEC-0048 gave it plus `origin` and an optional `initiative`, and the life cycle `draft → planned → active → review → done | abandoned`. A new strategic **initiative** (`INI`) holds why, a measure, a target, `current` with its history, a period, and the life cycle `draft → planned → active → review → achieved | dropped`. Existing `INI-NNNN` records become `DLV-NNNN` once, with links rewritten and the old id kept as an alias in the event log; the `INI` counter restarts after the renaming. `minifactory delivery` serves deliveries and `minifactory initiative` the new entity. `plan` on either writes a proposed decision that authorizes `draft → planned`, and accepting that decision moves it (DEC-0068). The steward proposes draft deliveries with `origin = steward`, never initiatives. The view gets the Initiatives page (top group) and the Deliveries page (Build), each a board with the saved views, tabs, life line and act keys of DEC-0082 and DEC-0084, and their rows in the Inbox (DEC-0083 kinds 2 and 3).

## Scope

**Out of scope.**
- The decision template and deltas (gain, risk, size, delta): MIS-0133. Here the plan decision is the existing decision record with a field naming what it authorizes.
- Pitches and the bet that creates a delivery: MIS-0138.
- The cost of a delivery against its pitch's appetite: MIS-0139.
- Updating `current` from a measure the CLI runs: this mission stores the history and the command an agent uses to set it; which measures exist comes with Health.

**Accepted risks.**
- A clone that has not synced since the renaming still reads `INI-NNNN` as a delivery through the alias until it syncs. Accepted: the alias is read-only and the next sync rewrites.

**Review focus.**
- The renaming run twice, or on a clone, or interrupted half way: milestone 2.
- An agent moving a delivery or an initiative past `draft`, or changing a target: milestone 3.
- `INI-0001` naming both an old and a new record: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** `Delivery` (the renamed type, with `origin` and `initiative`) and the new `Initiative`, their ids, life cycles and transitions as pure functions with the actor checks of DEC-0010. The `initiative` drive and note scope becomes `delivery`.
2. **The store and the renaming.** One idempotent migration that rewrites each `INI` record as `DLV` with the same number, rewrites links, records the alias, and resets the `INI` counter; reads accept the alias. `activate_initiative` and the role checks of DEC-0051 renamed.
3. **The CLI and the steward.** `minifactory delivery {list,show,new,plan,start,review,done,abandon}` and `minifactory initiative {list,show,new,plan,start,review,achieve,drop,measure}`; `plan` writes a proposed decision that names the record and the move; accepting it applies the move; every move but the draft is a human gate. The steward's instructions and rule actions write draft deliveries.
4. **The view.** Initiatives and Deliveries pages, boards, saved views, life lines, tabs, act keys (`p`, `s`, `v`, `x` in the states DEC-0082 lists), Inbox rows.

## Checklist

- [ ] On a store with `INI-0001` and `INI-0002` (DEC-0048 records) and a mission and a drive linking `INI-0002`, the migration leaves `DLV-0001`, `DLV-0002`, the links naming `DLV-0002`, and the next `minifactory initiative new` writes `INI-0001`; run a second time it changes nothing, shown by store tests.
- [ ] `minifactory delivery show INI-0002` on a migrated store shows `DLV-0002` and says the id is an alias, shown by a CLI test.
- [ ] `delivery plan DLV-x` and `initiative plan INI-x` write a proposed decision naming the record and the move; accepting it moves the record to `planned`; rejecting it leaves it in `draft`, shown by CLI tests.
- [ ] Each move but the draft is refused to each agent role (author, coder, reviewer, fixer, steward) with the gate failure, for both entities, shown by one test per role and entity.
- [ ] `initiative measure INI-x <value>` by an agent updates `current` and appends to its history; changing the target by an agent is refused, shown by tests.
- [ ] A steward session's rule action writes a draft delivery with `origin = steward` and the tickets or notes it gathered; it writes no initiative, shown by a test.
- [ ] The Initiatives page shows a board with columns draft, planned, active, review, achieved and the five saved views of DEC-0084; Deliveries likewise with its columns and views, shown by draw tests.
- [ ] `s` on a planned delivery starts it through the CLI command and `s` on a draft one does nothing and says so, shown by key tests.
- [ ] The Inbox lists initiatives in review, then draft deliveries with no plan proposed, then deliveries in review, shown by a test.
- [ ] `git grep -n "Initiative" crates/` hits only the strategic initiative and the alias, each named in the report.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Depends on MIS-0123 (the shell, the act table and the board widget). Rebase on it before milestone 4.
- The note family still exists in this mission; notes of the `initiative` scope become `delivery` scope. MIS-0129 and MIS-0137 retire notes later.
- Exists, reuse: the DEC-0048 code in `initiative.rs` (model and CLI), `activate_initiative`, the drive scopes, the decision gates in `decision.rs`.
- Stop if the migration cannot be made idempotent within one store write.

## Since DEC-0109

This mission was cut when the factory's state lived in git refs. DEC-0109 makes the project server the only store, and this section wins over the text above where they differ:

- Where the text says store, git store, refs or a ref, read the project's server: entities and their writes are protocol commands judged by the server with the model (MIS-0146, MIS-0147), drives and logs are the server's files, and the CLI reaches them through its client. A new kind of entity is a variant of the model and the protocol, not new storage code.
- Touches on `crates/minifactory-store` are touches on `crates/minifactory-protocol` and `crates/minifactory-server`; tests run against a server started in the test process.
- No migration of stored rows is written before release 1: a kind that changes or goes is changed or removed in the model and the server's tables (DEC-0109). A milestone that migrates existing notes, initiatives or traps keeps only its model and code changes.
- A line about git-refs projects keeping their behaviour is void.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
