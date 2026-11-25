+++
id = "MIS-0018"
title = "Drives: the human cleans the content of finished mission drives"
status = "ready"
lane = "full"
difficulty = "high"
model = "opus"
decided = ["DEC-0004", "DEC-0009", "DEC-0010", "DEC-0014"]
context = ["CLAUDE.md", "work/decisions/DEC-0004-drives.md", "work/decisions/DEC-0014-cleaning-mission-drives.md", "work/missions/MIS-0008-drives/mission.md", "crates/minifactory-model/src/drive.rs", "crates/minifactory-store/src/drive.rs", "crates/minifactory-store/src/transport.rs", "crates/minifactory-cli/src/drive.rs"]
touches = ["crates/minifactory-model/src/drive.rs", "crates/minifactory-model/src/drive/**", "crates/minifactory-store/src/drive.rs", "crates/minifactory-store/src/transport.rs", "crates/minifactory-store/src/error.rs", "crates/minifactory-store/src/write.rs", "crates/minifactory-model/src/progress.rs", "crates/minifactory-store/tests/store/clean.rs", "crates/minifactory-store/tests/store/main.rs", "crates/minifactory-cli/src/**", "crates/minifactory-cli/tests/cli/clean.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/tests/cli/common.rs"]
drives = []
+++

## Objective

Drives have a lifetime (DEC-0004), but nothing acts on it: the content of every mission drive stays in a content ref forever. After this mission, per DEC-0014, `minifactory drive clean [<DRV-ID>]` lets the human clean the content of mission drives whose mission is `done` or `abandoned`: it records a `cleaned` event on the drive, deletes its content ref in the clone and on the authority, and from then on `drive save`, `drive restore` and `diff` refuse that drive, and `sync` in another clone drops its stale content ref instead of pushing it back. Permanent drives, the notebook included, are never cleaned.

## Scope

**Out of scope.**
- Deleting the drive entity, its ref or its history: DEC-0014 keeps them.
- Removing the drive's folder from the working tree: the folder is the user's; `clean` says where it is and leaves it.
- Cleaning shared drives of lifetime `mission` whose missions differ: a drive is cleaned when the mission that owns it (`Mission::drive` or its `drives` list) is finished; a drive no finished mission owns is refused.
- Garbage collection of the objects the deleted ref pointed to: git's own `gc` does it.
- Cleaning without an authority configured beyond the local clone: `clean` works locally and says the authority was not reached.

**Accepted risks.**
- A clone that never syncs keeps the content ref of a cleaned drive: DEC-0014 only promises it is never pushed back.
- Two humans cleaning the same drive at once: the second sees the `cleaned` event and is told so; no other outcome is guaranteed.

**Review focus.**
- A cleaned drive whose content comes back: through `sync` from a clone that had it, through `drive save`, or through `restore` (milestones 3 and 4).
- An agent role running `drive clean`, or a permanent drive or an unfinished mission's drive being cleaned (milestone 4).
- The order of the two writes: the `cleaned` event must be on the authority before the content ref is deleted there, so no clone sees the content gone without the reason (milestone 3).

## Milestones

1. **The cleaned state in the model, tests first.** In `crates/minifactory-model/src/drive.rs` (exists), `DriveEvent` (empty today) gains `Cleaned`, and the drive snapshot records that it was cleaned. A pure function says whether a drive may be cleaned given its lifetime and the state of the mission that owns it, returning the reason when not: permanent; no finished owning mission (with the mission's state); already cleaned. Applying `Cleaned` twice is refused. Unit tests written first: each reason, a `done` and an `abandoned` mission accepted, each other mission state refused, the double clean refused. Leaves the store to milestone 2.

2. **The store records the clean and refuses later use, tests first.** In `crates/minifactory-store/src/drive.rs` (exists), a method cleans a drive under the store-wide lock: it checks milestone 1's rule against the stored mission, appends `Cleaned` to the drive's ref, then deletes the content ref. `save_drive`, `restore_drive` and `drive_save_files` refuse a cleaned drive with a new error that names the drive and says it was cleaned. A new `StoreError` variant gets its own arm in every exhaustive match on `StoreError` in the CLI (`failure.rs`, `drive.rs`, `init.rs`, `read.rs`, `diff.rs`, and any other the compiler names, all inside `crates/minifactory-cli/src/**`). Store tests in `tests/store/clean.rs`, written first: a done mission's drive is cleaned and its content ref is gone while the drive ref keeps its history; each refused case writes nothing; save, restore and `drive_save_files` refuse a cleaned drive.

3. **The authority and the other clones, tests first.** `clean` pushes the drive's ref with the `Cleaned` event to the authority first, then deletes the content ref there; if the first push fails, nothing is deleted and the error says so. In `transport.rs` (exists), `fetch` and `sync` delete a local content ref whose drive is cleaned, report it in the result as dropped, and `push` never pushes the content ref of a cleaned drive. Store tests with two clones and a bare authority, real git, written first: clone A cleans; clone B, which held the content, syncs and loses the content ref, and the authority does not get it back; clone B's `save` of that drive is refused.

4. **The `drive clean` command, end to end, tests first.** `minifactory drive clean <DRV-ID>` cleans one drive; `minifactory drive clean` with no identifier cleans every eligible drive and lists the others it skipped with their reason. It is a human gate: each agent role is refused with the one-line gate failure. Text and `--json` output name each drive cleaned, the folder left on disk, and whether the authority was reached. End-to-end tests in `tests/cli/clean.rs`, through the binary, written first: one drive cleaned; all eligible cleaned and the others listed; a permanent drive (the `notebook` drive created with `drive create`) refused; a drive of a `ready` mission refused; each of the four agent roles refused, nothing written; after a clean, `drive restore`, `drive save` and `diff` on that drive each exit 1 with one line.

## Checklist

- [ ] The model allows cleaning only a `mission` drive whose owning mission is `done` or `abandoned`, refuses each other case with its reason, and refuses a second `Cleaned`, shown by unit tests that fail before the code.
- [ ] Cleaning records `Cleaned` on the drive ref and deletes the content ref; the drive ref keeps its history, shown by a store test.
- [ ] Every refused clean writes nothing, shown by store tests comparing refs before and after.
- [ ] `drive save`, `drive restore` and `diff` refuse a cleaned drive with one line, in the store and through the binary, shown by tests.
- [ ] With an authority: the `Cleaned` event reaches the authority before its content ref is deleted there; another clone's `sync` drops its stale content ref and the authority never gets it back, shown by a store test with two clones and a bare authority.
- [ ] `drive clean` is refused to each of `author`, `coder`, `reviewer`, `fixer`, with nothing written, shown by end-to-end tests.
- [ ] `drive clean` with no identifier cleans every eligible drive and lists each skipped drive with its reason; permanent drives, the `notebook` drive included, are never cleaned, shown by end-to-end tests.
- [ ] Preserved behaviour: the existing tests of drives (save, restore, status, diff, sync) pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold. In the `full` lane, the sync and race tests pass five times in a row.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

DEC-0014 is the rule. MIS-0008 built drives and their content refs; `transport.rs` is where fetch, push and sync handle refs, and MIS-0005's notes on junk refs and diverged refs (NB-0026, NB-0027) explain why sync is careful. A new `StoreError` variant breaks every exhaustive match on it in the CLI: they are all inside `touches` here, add one arm each, never a catch-all (NB-0046).

Choices made by the author:
- The event first, then the deletion, on the authority as locally: a clone that sees the content gone can always read why.
- A clone drops a stale content ref on fetch rather than refusing to sync: the human decided to clean, the clone follows.
- The folder on disk is left alone: deleting user files is not the CLI's call.

Widened on 2026-11-25 after the coder stopped: `crates/minifactory-store/src/write.rs`, so the store's one write transaction can delete a ref (ref deletion goes through it like every other ref write, and the guard test `nothing_writes_a_ref_but_the_one_transaction` in `tests/store/append.rs` stays as it is); and `crates/minifactory-model/src/progress.rs`, for one new `Refusal` variant naming a drive. A new `Refusal` variant gets its arm in each exhaustive match the compiler names inside `touches`. If a change is needed outside `touches`, stop and say so in the report.
