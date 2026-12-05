+++
id = "MIS-0178"
title = "Deliveries: `minifactory delivery` and `initiative` commands, and the steward proposing draft deliveries"
status = "ready"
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
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-model/src/strategic_initiative.rs",
  "crates/minifactory-model/src/strategic_initiative/**",
  "crates/minifactory-model/schemas/**",
  "crates/minifactory-model/src/rule/**",
  "crates/minifactory-model/src/progress.rs",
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
  "crates/minifactory-cli/instructions/steward.md",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

This mission delivers the commands and the steward. It is one slice of the feature below, first written as one mission, MIS-0126, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0177 merged first.

The feature as a whole, of which this slice does only its own milestones:

> The entity that groups missions is called initiative (DEC-0048), and nothing holds the result aimed at over a period. After this mission the grouping entity is a **delivery** (`DLV`), with every property DEC-0048 gave it plus `origin` and an optional `initiative`, and the life cycle `draft → planned → active → review → done | abandoned`. A new strategic **initiative** (`INI`) holds why, a measure, a target, `current` with its history, a period, and the life cycle `draft → planned → active → review → achieved | dropped`. Existing `INI-NNNN` records become `DLV-NNNN` once, with links rewritten and the old id kept as an alias in the event log; the `INI` counter restarts after the renaming. `minifactory delivery` serves deliveries and `minifactory initiative` the new entity. `plan` on either writes a proposed decision that authorizes `draft → planned`, and accepting that decision moves it (DEC-0068). The steward proposes draft deliveries with `origin = steward`, never initiatives. The view gets the Initiatives page (top group) and the Deliveries page (Build), each a board with the saved views, tabs, life line and act keys of DEC-0082 and DEC-0084, and their rows in the Inbox (DEC-0083 kinds 2 and 3).

## Scope

**Out of scope.**
- The two kinds, their moves and their gates: MIS-0177.
- The pages: MIS-0179.
- The decision template and deltas (gain, risk, size, delta): MIS-0133. Here the plan decision is the existing decision record with a field naming what it authorizes.
- Pitches and the bet that creates a delivery: MIS-0138.
- The cost of a delivery against its pitch's appetite: MIS-0139.
- Updating `current` from a measure the CLI runs: this mission stores the history and the command an agent uses to set it; which measures exist comes with Health.

**Accepted risks.**
- A clone that has not synced since the renaming still reads `INI-NNNN` as a delivery through the alias until it syncs. Accepted: the alias is read-only and the next sync rewrites.

**Review focus.**
- An agent moving a delivery or an initiative past `draft`, or changing a target: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The plan decision and the target in the model.** A decision can name the delivery or the strategic initiative it authorizes `draft → planned` for. A strategic initiative gets a `Retargeted` event, the human's alone, so an agent changes its `current` (`Measured`) and never its target.
2. **The server applies the plan decision.** Accepting a decision that authorizes a record writes the `Planned` event of that record in the same transaction, under the same `syncId`; rejecting it leaves the record in `draft`; an acceptance whose record cannot move is refused whole.

## Deferred

The commands `minifactory delivery` and `minifactory initiative` (`list`, `show`, `new`, `plan`, `start`, `review`, `done`, `abandon`, `achieve`, `drop`, `measure`) and the steward's rule action writing draft deliveries need the CLI as a server client, which MIS-0147 PR 2 rewrites (DEC-0110 sorts the commands). They go to a follow-up slice, MIS-0178b, to be cut once MIS-0147 is merged. The strategic initiative's id is still provisionally `SIN` (MIS-0177).

## Checklist

- [ ] A decision that authorizes a delivery or a strategic initiative round-trips through its serialized form and keeps the authorization when created, shown by model tests.
- [ ] Accepting that decision moves the record to `planned` with the decision as its plan, and rejecting it leaves the record in `draft`, shown by server tests.
- [ ] An acceptance whose record is not a draft is refused and the decision stays `proposed`, shown by a server test.
- [ ] `Retargeted` is refused to every agent role and accepted from the human, shown by model tests; a reading by an agent still works.
- [ ] The report names the deferred commands and steward action.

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
