+++
id = "MIS-0179"
title = "View: the Initiatives and Deliveries boards, `s` to start a delivery, and their Inbox rows"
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
  "crates/minifactory-cli/src/status.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
# Nanofactory 0.3.0 (migration of 2026-12-06):
delivery = "DLV-0001"
mode = "afk"
review = []
depends_on = ["MIS-0177", "MIS-0178", "MIS-0238"]
budget = 240
+++

## Objective

This mission delivers the pages. It is one slice of the feature below, first written as one mission, MIS-0126, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0177, MIS-0178 merged first.

The feature as a whole, of which this slice does only its own milestones:

> The entity that groups missions is called initiative (DEC-0048), and nothing holds the result aimed at over a period. After this mission the grouping entity is a **delivery** (`DLV`), with every property DEC-0048 gave it plus `origin` and an optional `initiative`, and the life cycle `draft → planned → active → review → done | abandoned`. A new strategic **initiative** (`INI`) holds why, a measure, a target, `current` with its history, a period, and the life cycle `draft → planned → active → review → achieved | dropped`. Existing `INI-NNNN` records become `DLV-NNNN` once, with links rewritten and the old id kept as an alias in the event log; the `INI` counter restarts after the renaming. `minifactory delivery` serves deliveries and `minifactory initiative` the new entity. `plan` on either writes a proposed decision that authorizes `draft → planned`, and accepting that decision moves it (DEC-0068). The steward proposes draft deliveries with `origin = steward`, never initiatives. The view gets the Initiatives page (top group) and the Deliveries page (Build), each a board with the saved views, tabs, life line and act keys of DEC-0082 and DEC-0084, and their rows in the Inbox (DEC-0083 kinds 2 and 3).

## Scope

**Out of scope.**
- The two kinds, their moves and their gates: MIS-0177.
- The commands: MIS-0178 and MIS-0238.
- The decision template and deltas (gain, risk, size, delta): MIS-0133. Here the plan decision is the existing decision record with a field naming what it authorizes.
- Pitches and the bet that creates a delivery: MIS-0138.
- The cost of a delivery against its pitch's appetite: MIS-0139.
- Updating `current` from a measure the CLI runs: this mission stores the history and the command an agent uses to set it; which measures exist comes with Health.

**Accepted risks.**
- A clone that has not synced since the renaming still reads `INI-NNNN` as a delivery through the alias until it syncs. Accepted: the alias is read-only and the next sync rewrites.

## Milestones

Each milestone is a commit, tests first.

1. **The view.** Initiatives and Deliveries pages, boards, saved views, life lines, tabs, act keys (`p`, `s`, `v`, `x` in the states DEC-0082 lists), Inbox rows.

## Checklist

- [ ] The Initiatives page shows a board with columns draft, planned, active, review, achieved and the five saved views of DEC-0084; Deliveries likewise with its columns and views, shown by draw tests.
- [ ] `s` on a planned delivery starts it through the CLI command and `s` on a draft one does nothing and says so, shown by key tests.
- [ ] The Inbox lists initiatives in review, then draft deliveries with no plan proposed, then deliveries in review, shown by a test.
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
