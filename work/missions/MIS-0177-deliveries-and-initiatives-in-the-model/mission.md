+++
id = "MIS-0177"
title = "Deliveries: `DLV` and the strategic `INI` with measure and target in the model and on the server, with their moves and gates"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0063", "DEC-0068", "DEC-0048", "DEC-0051", "DEC-0046", "DEC-0047", "DEC-0010", "DEC-0076", "DEC-0081", "DEC-0082", "DEC-0083", "DEC-0084"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0063-initiative-is-strategic-and-delivery-groups-missions.md",
  "work/decisions/DEC-0068-a-decision-says-what-we-gain-and-risk-and-carries-a-delta.md",
  "crates/minifactory-model/src/initiative.rs",
  "crates/minifactory-model/src/stored.rs",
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
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/flow.rs",
  "crates/minifactory-model/src/event/registry.rs",
  "crates/minifactory-model/schemas/**",
  "crates/minifactory-model/src/strategic_initiative.rs",
  "crates/minifactory-model/src/strategic_initiative/**",
  "crates/minifactory-model/src/debt.rs",
  "crates/minifactory-model/src/debt/**",
  "crates/minifactory-model/src/defect/**",
  "crates/minifactory-events/src/cli_source.rs",
  "crates/minifactory-store/src/layout.rs",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/tests/store/group.rs",
  "crates/minifactory-cli/src/logs.rs",
  "crates/minifactory-cli/src/note.rs",
  "crates/minifactory-cli/src/read.rs",
  "crates/minifactory-cli/src/review.rs",
  "crates/minifactory-cli/src/search.rs",
  "crates/minifactory-cli/src/shown.rs",
  "crates/minifactory-cli/src/view/ticket.rs",
  "work/plan.md",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
]
drives = []
+++

## Objective

This mission delivers the two kinds, their moves and their gates. It is one slice of the feature below, first written as one mission, MIS-0126, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0147 merged first.

The feature as a whole, of which this slice does only its own milestones:

> The entity that groups missions is called initiative (DEC-0048), and nothing holds the result aimed at over a period. After this mission the grouping entity is a **delivery** (`DLV`), with every property DEC-0048 gave it plus `origin` and an optional `initiative`, and the life cycle `draft → planned → active → review → done | abandoned`. A new strategic **initiative** (`INI`) holds why, a measure, a target, `current` with its history, a period, and the life cycle `draft → planned → active → review → achieved | dropped`. Existing `INI-NNNN` records become `DLV-NNNN` once, with links rewritten and the old id kept as an alias in the event log; the `INI` counter restarts after the renaming. `minifactory delivery` serves deliveries and `minifactory initiative` the new entity. `plan` on either writes a proposed decision that authorizes `draft → planned`, and accepting that decision moves it (DEC-0068). The steward proposes draft deliveries with `origin = steward`, never initiatives. The view gets the Initiatives page (top group) and the Deliveries page (Build), each a board with the saved views, tabs, life line and act keys of DEC-0082 and DEC-0084, and their rows in the Inbox (DEC-0083 kinds 2 and 3).

## Scope

**Out of scope.**
- The commands and the steward: MIS-0178.
- The pages: MIS-0179.
- The decision template and deltas (gain, risk, size, delta): MIS-0133. Here the plan decision is the existing decision record with a field naming what it authorizes.
- Pitches and the bet that creates a delivery: MIS-0138.
- The cost of a delivery against its pitch's appetite: MIS-0139.
- Updating `current` from a measure the CLI runs: this mission stores the history and the command an agent uses to set it; which measures exist comes with Health.

**Accepted risks.**
- A clone that has not synced since the renaming still reads `INI-NNNN` as a delivery through the alias until it syncs. Accepted: the alias is read-only and the next sync rewrites.

**Review focus.**
- A move that an agent role can still write: milestones 1 and 2.

## Refresh against main (2026-12-05)

MIS-0147 is only partly merged: its second PR rewrites the CLI and removes the git store. This slice therefore does not touch the CLI or the store beyond one-line match arms that keep them compiling, and it renames nothing that they use.

- The two kinds are added beside the old `Initiative`: `Delivery` (`DLV`) and `StrategicInitiative`, whose id is provisionally `SIN`. The old `INI` still names the DEC-0048 delivery until the CLI stops using it.
- Follow-up, after MIS-0147 PR 2: remove the old `Initiative`, rename `StrategicInitiative` to `Initiative` and `SIN` to `INI`, and rename the `initiative` drive and note scope to `delivery`. It is listed in `work/plan.md`.
- Dropped by DEC-0109: the migration and alias of milestone 2, and `activate_initiative`.
- `current` is the last of `history`; the event `Measured` records a reading, and it is the one move an agent may write.

## Milestones

Each milestone is a commit, tests first.

1. **The model.** `Delivery` (the renamed type, with `origin` and `initiative`) and the new `Initiative`, their ids, life cycles and transitions as pure functions with the actor checks of DEC-0010. The `initiative` drive and note scope becomes `delivery`.
2. **The server.** Both kinds are variants of the protocol and judged by the server with the model's gates; the CLI and the git store only gain the match arms that keep them compiling.

## Checklist

- [ ] Each move but the draft is refused to each agent role (author, coder, reviewer, fixer, steward) with the gate failure, for both entities, shown by one test per role and entity.
- [ ] The old `Initiative` is untouched, and the report names what the follow-up renames.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0126; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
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
