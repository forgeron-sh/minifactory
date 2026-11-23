+++
id = "MIS-0001"
title = "Model: entities, drives and the progress of a work item"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0002", "DEC-0003", "DEC-0004", "DEC-0005", "DEC-0008"]
context = ["CLAUDE.md", "docs/direction.fr.md", "docs/legacy.md", "work/decisions/DEC-0002-flow-and-roles.md", "work/decisions/DEC-0003-structured-progress.md", "work/decisions/DEC-0004-drives.md"]
touches = ["crates/minifactory-model/**", "Cargo.lock"]
drives = []
+++

## Objective

`minifactory-model` describes what Minifactory manipulates and the rules of progress, with no I/O: the entities and their links, the drive entity, and the order in which a coder or a fixer may declare the steps of a work item. Nothing here reads a file, a ref or the network.

## Milestones

1. **Entities and identifiers.** Mission, decision, drive and role types, with typed identifiers (`MIS-0001`, `DEC-0001`) that parse and print the same text. Roles are `author`, `coder`, `reviewer`, `fixer` and the human, in two forms (`human`, `human via mcp`).
2. **The drive entity.** Fields and values of DEC-0004: `scope`, `lifetime`, `layout`, `writers`, `readers`. A pure function that tells whether a role may read or write a drive. The automatic mission drive and the notebook drive are built from it, with no special case.
3. **Progress of a work item.** The steps of DEC-0003 as an event type and a pure function that applies an event to a work item's state and refuses it when it comes out of order, with a refusal that says which step was expected. A work item is a milestone or a review item. A mission with a work item in a `problem` state after the third fix round is representable.

## Checklist

- [ ] Every identifier round-trips through text.
- [ ] A reader role cannot write a drive, a writer can, a role absent from `readers` cannot read when `readers` is set.
- [ ] The notebook is expressed as a plain drive value: no code path mentions the notebook by name.
- [ ] Declaring "implementation done" before "tests written" is refused, and so is a second open milestone, a skipped close, and a round closed with an untreated item.
- [ ] The test hash recorded at "tests written" is part of the state, so a later change can be detected by comparison.
- [ ] No I/O in the crate, no unwrap, panic or unchecked index outside tests, exhaustive matches on the enums.
- [ ] `cargo clippy -p minifactory-model --all-targets -- -D warnings` passes.

## Notes for the coder

The legacy `schema.rs` and `graph.rs` may inspire the entity types. Do not copy the lifecycle guards, tiers or frozen-check logic: they belong to the method this repository leaves behind (`docs/legacy.md`).
