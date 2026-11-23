+++
id = "MIS-0005"
title = "Store: what the MIS-0003 review left, before the CLI relies on it"
status = "ready"
lane = "full"
difficulty = "medium"
model = "opus"
decided = ["DEC-0006", "DEC-0009"]
context = ["CLAUDE.md", "work/decisions/DEC-0006-content-and-state-in-refs.md", "work/decisions/DEC-0009-one-ref-per-entity.md", "work/missions/MIS-0003-store/mission.md", "work/missions/MIS-0003-store/report.md", "work/missions/MIS-0003-store/review.md", "work/missions/MIS-0003-store/fix-round-1.md", "work/missions/MIS-0003-store/review-3.md", "work/notebook/README.md"]
touches = ["crates/minifactory-store/**", "crates/minifactory-model/**", "Cargo.lock"]
drives = []
+++

## Objective

The store keeps the promises the CLI will lean on, in the places where the review of MIS-0003 found it did not. It starts from `main` once MIS-0003 and its first round of fix are merged. The review's blocking findings (the per-entity path for flow events, and the remote name read as a git option) were handled in that round; this mission takes findings 3 to 12 that matter for a CLI that writes, and the rest stays in the notebook.

## Milestones

1. **A lock around anything that can send a half group (finding 3).** A store-wide lock, a lock file in the git directory, taken inside `write_group` and inside `push` and `sync` themselves, so a caller cannot forget it. While a group is being written, a `push` waits and then sends the whole group or none of it. A test runs group writes and pushes at the same time, many times, and checks that the authority never holds one ref of a group without the others. A lock left by a crashed writer is reported with the name of the file to remove (finding 9) instead of a generic error after ten seconds.
2. **Bad ref names (findings 5 and 12).** `list` skips a ref whose name `layout` would not produce, and a symbolic ref, and returns them in a separate list for the caller to report, instead of failing every read. `fetch` refuses to create a local ref whose name `layout` would not produce, and reports it. A test puts a junk ref in the authority and in the repository and shows that boards still read.
3. **The counter tells the truth (finding 6).** `allocate` refuses a counter whose `last` does not exceed its parent commit's, naming both. `append` of a creation refuses an identifier above its counter's last value, since it was never allocated. `allocate` no longer trusts a caller's own `NumberedId`: the trait is sealed in the model, or `allocate` takes an `EntityKind` and formats the number itself, so a counter cannot be moved back by a type of the caller's. A test hand-writes a lowered counter, a creation above the counter, and a caller type that tries to rewind a counter.
4. **A snapshot is checked against its history (finding 4).** A function `verify` compares an entity's latest snapshot with the replay of its history and returns the mismatch. `fetch` calls it for every ref it moved and reports a tampered one, without refusing to store it. `fetch` also reads the board of every mission whose refs it moved and reports a board that does not read back, so a half transition carried from another clone is visible at once. A test edits a decision's `state.json` by hand and another carries a half transition from a clone.
5. **Smaller things (findings 7 and 11).** The authority's own compare-and-swap gets a deterministic test, with a `pre-receive` hook on the authority that sleeps so both pushes receive the same advertisement. `append` refuses to extend a head that is a merge, and `leads_to` follows every parent, so a merge cannot make `fetch` mistake a diverged ref for one that is behind. A test builds a merge head.

## Checklist

- [ ] A push running during group writes never sends part of a group, in a test that repeats the race many times.
- [ ] A stale lock produces an error that names the lock file.
- [ ] A misnamed ref, a symbolic ref and a nested name do not stop any board from reading, and are reported.
- [ ] `fetch` creates no local ref that `layout` would not name, and reports it.
- [ ] `allocate` refuses a lowered counter, and `append` refuses a creation above the counter.
- [ ] `verify` reports a decision whose `state.json` was edited, and `fetch` reports it.
- [ ] The authority's compare-and-swap refusal is tested with a hook, deterministically.
- [ ] `append` refuses a merge head and `fetch` classifies a diverged ref correctly when the history has a merge.
- [ ] The racing, allocation, group and sync tests of MIS-0003 still pass unchanged, run several times in a row.
- [ ] No unwrap, panic, unchecked index or `let _ =` on a fallible result outside tests; exhaustive matches without `_` on this project's enums; `clippy --workspace --all-targets -- -D warnings` passes; `minifactory-model` still does no I/O.

## Notes for the coder

Tests first, then code, at every milestone, and do not weaken an assertion in a code commit. The store is the only crate that touches refs: keep the one transaction function that every ref move goes through. The CLI missions that follow rely on the lock being inside the store, so do not make it an option. Do not build any CLI command.
