+++
id = "MIS-0002"
title = "Model: global identifiers, per-entity events and the mission flow"
status = "ready"
difficulty = "high"
model = "opus"
decided = ["DEC-0002", "DEC-0003", "DEC-0004", "DEC-0005", "DEC-0008", "DEC-0009"]
context = ["CLAUDE.md", "docs/direction.fr.md", "work/decisions/DEC-0003-structured-progress.md", "work/decisions/DEC-0004-drives.md", "work/decisions/DEC-0009-one-ref-per-entity.md", "work/missions/MIS-0001-model-entities-and-progress/mission.md", "work/missions/MIS-0001-model-entities-and-progress/report.md", "work/missions/MIS-0001-model-entities-and-progress/review.md", "work/notebook/README.md"]
touches = ["crates/minifactory-model/**", "Cargo.lock"]
drives = []
+++

## Objective

`minifactory-model` follows DEC-0009: every entity has a global identifier, milestones and fix items are entities of their own, and each entity has its own events and a snapshot of its state. The mission's flow, up to a reviewer verdict and its end states, is a pure function of those events. Nothing reads a file, a ref or the network.

Start by merging `origin/claude/mis-0001-model` into your branch: it holds the MIS-0001 code this mission builds on. The review of MIS-0001 and its nine non-blocking findings are in `review.md`. Findings 1, 2, 3, 5, 6, 7, 8 and 9 are part of this mission; finding 4 is kept as a note in the notebook.

## Milestones

1. **Global identifiers.** `MIS`, `MIL`, `FIX`, `DEC` and `DRV` identifiers of the form `PREFIX-NNNN` that parse and print the same text. An identifier is safe to use as a folder name: no `.`, `..`, separator or empty part is accepted (finding 1). A pure `next` function gives the identifier after the highest one seen, which is the rule a counter ref will apply with compare-and-swap. A number is never reused.
2. **Entities and links as fields.** A milestone carries `mission` and `position`; a fix item carries `mission` and `round`; a mission holds the ordered list of its milestone identifiers. A pure check reports a plan with a gap or a duplicate position, and a milestone started out of order is refused with a refusal that names the expected one (finding 7). The refusal for a second open milestone names the rejected one as well (finding 9).
3. **Per-entity events and snapshot.** The progress steps of DEC-0003 become events that carry the entity identifier they concern (`MIL-NNNN` or `FIX-NNNN`). Each entity has a `Snapshot` of its current state, derived by a pure fold of its events and equal to what a replay gives. The test hash recorded at "tests written" is part of it. The remaining test gaps of the review are closed: the hash is asserted between steps, and `ItemDone` on a pending item while another is in progress is refused and tested (findings 2 and 3). The unreachable branch of finding 5 is restructured.
4. **Mission flow and verdict.** Mission-level events and a pure state function over them: draft, ready, running, review, done, problem. A reviewer verdict (`valid` or `not valid`) is an event on the mission; `valid` ends the flow in done, `not valid` opens a fix round, and a refusal after the third round ends in problem (finding 8). A transition that touches several entities, such as the last milestone done and the mission moving to review, is returned as one group of events meant to be pushed together. A drive whose writers cannot read it is reported by a pure validation function, so a human validating the mission can reject it (finding 6).

## Checklist

- [ ] Every global identifier round-trips through text, and `.`, `..`, empty and separator-bearing text are refused.
- [ ] `next` never returns an identifier already seen and a gap in the numbers does not make it reuse one.
- [ ] A plan with a gap or a duplicate position is reported; a milestone started out of order is refused, naming the expected one.
- [ ] Folding an entity's events gives the same snapshot as incremental application, and the test hash survives the close of its milestone.
- [ ] The refusal for a second open milestone names both the open one and the rejected one.
- [ ] A `valid` verdict ends in done, a `not valid` verdict opens a fix round, and the fourth round is refused with the mission in problem.
- [ ] The group of events for "last milestone done, mission to review" contains both changes and nothing else.
- [ ] A drive whose writers cannot read it is reported by the validation function.
- [ ] The notebook is still an ordinary drive value and no library source names it.
- [ ] No I/O, no unwrap, panic or unchecked index outside tests, exhaustive matches without `_` on this project's enums, `clippy -p minifactory-model --all-targets -- -D warnings` passes.
- [ ] A dependency is added only for the snapshot format (`serde`, derive only), with its reason in `Cargo.toml`. No copyleft licence.

## Notes for the coder

Tests first, then code, at every milestone, as in MIS-0001. Do not weaken an assertion in a code commit: if a type moves data from variants to fields, keep one assertion per intermediate state (see the notebook). Do not generate any I/O: the counter ref, the push and the snapshot file format belong to the store and CLI missions that come after this one.
