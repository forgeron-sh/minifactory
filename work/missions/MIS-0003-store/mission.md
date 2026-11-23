+++
id = "MIS-0003"
title = "Store: events as commits on per-entity refs, counters and atomic groups"
status = "running"
difficulty = "high"
model = "opus"
decided = ["DEC-0002", "DEC-0003", "DEC-0006", "DEC-0009"]
context = ["CLAUDE.md", "docs/direction.fr.md", "docs/legacy.md", "work/decisions/DEC-0006-content-and-state-in-refs.md", "work/decisions/DEC-0009-one-ref-per-entity.md", "work/missions/MIS-0002-per-entity-model/mission.md", "work/missions/MIS-0002-per-entity-model/report.md", "work/missions/MIS-0002-per-entity-model/review.md", "work/notebook/README.md"]
touches = ["crates/minifactory-store/**", "crates/minifactory-model/**", "Cargo.lock"]
drives = []
+++

## Objective

A new crate, `minifactory-store`, writes and reads the model of MIS-0002 in real git refs, as DEC-0009 describes: one ref per entity, each event a commit, the latest commit holding a snapshot of the entity's state. It allocates identifiers from counter refs, appends with compare-and-swap, writes a group of events over several refs all or nothing, and moves refs to and from one authority remote. It is the only crate that does I/O besides the future CLI. The model crate stays free of it.

Start by merging `origin/claude/mis-0002-model` into your branch: it holds the MIS-0002 code this mission builds on. The review of MIS-0002 is `work/missions/MIS-0002-per-entity-model/review.md`; its findings 1, 2, 3, 4, 7 and 9 are part of milestone 1 below. Findings 5, 6, 8 and 10 are not part of this mission.

## Milestones

1. **Harden the model for the store.** In `minifactory-model`, with tests first:
   - `next` takes the counter's last value alone (`Option<I>`), so it cannot be given a set from which the highest identifier was removed (finding 1). A test shows the result after the highest has been handed out and removed.
   - `plan_issues` reports a milestone identifier that appears twice (finding 2).
   - `Board::apply` refuses a group that leaves every milestone done with no review requested, and the mission `Running` (finding 3).
   - A fix item is accepted only in the group that carries the verdict that opened its round (finding 4).
   - `from_snapshots` and a `validate` on each snapshot check the invariants of a snapshot read from storage: round at most 3, a test hash present from "tests written" on, a tree hash present once the implementation is done, and fix items that belong to the same mission and to an opened round (finding 7).
   - `MIS-0000` and every `PREFIX-0000` are refused (finding 9).
2. **Layout and objects.** The ref name of every entity and counter, exactly as DEC-0009 gives them (`refs/minifactory/missions/MIS-0001`, `.../milestones/MIL-0001`, `.../fixes/FIX-0001`, `.../decisions/DEC-0001`, `.../drives/DRV-0001`, `.../counters/<type>`). An event is a commit whose tree holds `event.json` and `state.json` (the snapshot after that event); the parent chain is the history. Functions read the snapshot of an entity from its latest commit, replay its events from the commits, and list the entities of one type by listing refs. A reader never trusts a snapshot it cannot validate with milestone 1's checks, and compares it with a replay in a test.
3. **Appending with compare-and-swap.** `append` takes the event, the entity and the head the caller read. It applies the event to the snapshot with the model's pure function first and refuses it with the model's refusal when the model refuses. It moves the ref only if it still points at the head the caller read. Two appenders racing on the same entity: exactly one wins and the other gets a conflict error carrying the new head. Nothing writes a ref by any other path.
4. **Counters and allocation.** `allocate` for each identifier type advances `counters/<type>` by compare-and-swap and returns the new identifier: the writer that wins takes the number, the other retries. A number is never reused, including after the entity that held it is gone. Concurrent allocations from several threads over one repository give distinct identifiers.
5. **Atomic groups and the authority.** A model `Group` of events over several entities is written all or none in one local ref transaction: a conflict on any ref leaves every ref untouched. A `sync` fetches `refs/minifactory/*` from the authority remote and pushes local refs to it in one `--atomic` push, which the authority refuses unless every ref only moves forward, so a push over a stale head fails as a whole. Transport calls the `git` binary (`fetch` and `push`), because gix does not implement push; refs and objects are read and written with gix. Tests use a bare repository in a temporary directory as the authority and two clones that race.

## Checklist

- [ ] `next` takes the counter's last value alone, and a test removes the highest identifier and shows the result.
- [ ] A plan with a duplicated milestone identifier is reported; a group that leaves every milestone done with no review requested is refused; a fix item outside the opening verdict's group is refused.
- [ ] A snapshot with round 9, a milestone in `Done` without a test hash, or a fix item of another mission is refused by validation, both from `from_snapshots` and from the store when it reads a ref.
- [ ] The ref names are exactly those of DEC-0009, and listing a type returns exactly its entities.
- [ ] The latest commit's `state.json` equals the replay of the entity's events, for every entity type, in a test.
- [ ] Two racing appends to one entity: exactly one wins, the loser gets a conflict with the new head, and the ref holds one valid history.
- [ ] An event the model refuses is not written.
- [ ] Concurrent allocations give distinct identifiers, and a deleted entity's number is never handed out again.
- [ ] A group over several refs with one conflicting ref leaves all refs as they were.
- [ ] A push over a stale head is refused as a whole by the authority, and nothing moves, in a test with a bare repository and two clones.
- [ ] `minifactory-model` still does no I/O, and still contains no code path that names the notebook.
- [ ] No unwrap, panic, unchecked index or `let _ =` on a fallible result outside tests; exhaustive matches without `_` on this project's enums; libraries use thiserror; `clippy --all-targets -- -D warnings` passes for both crates.
- [ ] The only new dependencies are gix (already in the workspace) and tempfile for tests, each with its reason in `Cargo.toml`. No copyleft licence.

## Notes for the coder

Tests first, then code, at every milestone, as before, and do not weaken an assertion in a code commit. `docs/legacy.md` describes the legacy store and why it does not copy as is: you write this one from DEC-0009, not from it. Tests that need the `git` binary may assume it is installed. The CLI, the refspec set by an `init` command, and the "last head seen" check of the legacy design belong to later missions; do not build them here. The store never writes a ref except through `append`, `allocate` and the group write, and it never edits the working tree.
