Blocked: milestone 2's "then deletes the content ref" (and with it milestones 3 and 4); question: may MIS-0018 change `crates/minifactory-store/src/write.rs` so the store's one ref transaction can delete a ref, and `crates/minifactory-model/src/progress.rs` to add a `Refusal` variant for a second `Cleaned`?

Started 2026-11-25T16:45:59Z, stopped 2026-11-25T16:58Z. Branch `claude/mis-0018-drive-clean`, last code commit `881896d`.

## Why it is blocked

Two changes the mission needs are in files outside its `touches`:

1. **Deleting a ref.** `crates/minifactory-store/tests/store/append.rs` `nothing_writes_a_ref_but_the_one_transaction` allows ref writes (`update-ref`, `.transaction()`, `edit_reference`…) only in `write.rs`. That transaction, `Store::transact`, takes `Move`s whose `new` is a head: it can create or move a ref but cannot delete one. Deleting the content ref here (milestone 2), dropping a stale one on `fetch` (milestone 3), and therefore the command end to end (milestone 4) all need it. I tried `git update-ref -d` from `drive.rs` first: the guard test failed (`["drive.rs:623", "write.rs:190"]`), so I removed it. A `git push . :ref` would pass the guard's text but not its intent, so I did not use it.
2. **Refusing a second `Cleaned`.** `Snapshot::apply` returns `progress::Refusal`, defined in `progress.rs`. None of its variants names a drive, so a refusal needs a new one.

The smallest change for each, if allowed: let `Move` carry `new: Option<Head>` (or a separate deletion list) and map `None` to `Change::Delete` with `PreviousValue::MustExistAndMatch`; add `Refusal::DriveCleaned { drive: DriveId, at: Timestamp }`.

## What was built

**Milestone 1 (model), all but one line.** `Drive` gains `cleaned: Option<Timestamp>`. It is not written when `None`, so drives stored before read back and write back the same. `DriveEvent` gains `Cleaned { at }`, and applying it records the time. `Drive::may_clean(&[(MissionId, MissionState)])` returns `CleanRefusal`: `Permanent`, `Cleaned { at }`, `NoMission` or `Unfinished { mission, state }`, checked in that order. A second `Cleaned` is accepted and keeps the first time, because it cannot be refused (see above).

**Milestone 2 (store), all but the deletion.** `Store::clean_drive(id, at, remote)` takes the store-wide lock and reads every mission that owns the drive (its own drive or one in its `drives` list). It checks `may_clean`, refuses with `StoreError::NotCleanable` and writes nothing, otherwise appends `Cleaned` to the drive's ref. `save_drive`, `restore_drive` and `drive_save_files` refuse a cleaned drive with `StoreError::DriveCleaned { drive, at }`, after the role check. Both new variants have an arm in every exhaustive match in the CLI (`failure.rs`, `drive.rs`, `init.rs`, `read.rs`, `diff.rs`); `drive save` and `diff` print "DRV-… was cleaned on <UTC>". `remote` is not used yet.

**Milestones 3 and 4.** Not started: both depend on deleting a ref.

## Checklist, line by line

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Model allows only a `mission` drive of a done/abandoned mission, refuses each other case with its reason, refuses a second `Cleaned` | `drive/tests.rs`: `a_mission_drive_of_a_done_or_abandoned_mission_may_be_cleaned`, `a_permanent_drive_is_never_cleaned`, `a_drive_of_an_unfinished_mission_is_refused_with_its_state`, `a_drive_no_mission_owns_is_refused`, `a_cleaned_drive_is_refused_as_already_cleaned`, `a_cleaned_event_records_when_the_drive_was_cleaned`, `a_drive_never_cleaned_reads_and_writes_as_before` | done, abandoned; permanent with and without an owner; draft, ready, running, review, problem; no owner; one unfinished among finished owners; already cleaned | 5 of the 7 failed at `90ea54c`, and all pass at `65b783a`. **Second `Cleaned` refused: blocked**, no test. |
| Cleaning records `Cleaned` and deletes the content ref; history kept | `clean.rs`: `a_done_missions_drive_is_cleaned_and_its_history_kept`, `an_abandoned_missions_drive_is_cleaned`, `a_drive_never_saved_is_cleaned_too` | done, abandoned, never saved | Event and history: pass. **Deletion: blocked.** The first two fail at `881896d` on `ref_target(content_ref) == None` only (lines 110 and 132). |
| Every refused clean writes nothing | `clean.rs`: `every_refused_clean_writes_nothing`, `every_mission_state_but_done_and_abandoned_is_refused` | permanent (notebook, and a declared permanent drive with a done owner); no owner; each of 5 unfinished states; already cleaned | Refs compared before and after. Fail at `9624bac`, pass at `881896d`. |
| `drive save`, `drive restore`, `diff` refuse a cleaned drive, in the store and through the binary | `clean.rs`: `save_restore_and_reading_a_save_refuse_a_cleaned_drive`, `a_drive_cleaned_by_its_event_alone_is_refused_too` | save from a head and from nothing, as coder and human; restore as reviewer and human; save 0 and 1 | Store: fail at `9624bac`, pass at `881896d`. **Through the binary: not done** (milestone 4). |
| With an authority: event before deletion; other clone drops; authority never gets it back | — | — | Not done: milestone 3 depends on deleting a local ref. |
| `drive clean` refused to each agent role | — | — | Not done (milestone 4). |
| `drive clean` with no id; permanent drives never cleaned | Store and model only, as above | — | Command not done (milestone 4). |
| Preserved behaviour: existing drive tests unchanged and passing | The whole workspace | — | No existing test changed, except one comment line in `drive/tests.rs` (below). All earlier tests pass. |
| fmt, clippy, test | — | — | fmt and clippy pass. Tests: 2 failures, both on the blocked deletion. The sync and race tests were not run five times, since milestone 3 was not built. |
| Report maps each line to evidence | This table | — | — |

## Commands on the final commit (`881896d`)

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo test --workspace` | cli: 71 unit and 171 end-to-end pass; model: 181 pass; store: 126 pass and 2 fail (`clean::a_done_missions_drive_is_cleaned_and_its_history_kept`, `clean::an_abandoned_missions_drive_is_cleaned`, both on the content ref still existing); store doc tests: 1 and 2 pass |

## Commits that changed tests

`90ea54c` changes one comment in `crates/minifactory-model/src/drive/tests.rs`: "The model defines no drive event yet" became untrue. No assertion changed. Every other test change adds new tests.

## Decisions where the mission left room

- **Several owners must all be finished.** If one is unfinished, the first such mission is named. Why: content a running mission still reads is never deleted, and the Scope excludes shared drives whose missions differ. Cost if wrong: such a drive is refused when it could have been cleaned.
- **Order of reasons: permanent, already cleaned, no owner, unfinished.** A second human is told the drive was cleaned whatever the missions are now.
- **`Cleaned` carries `at`.** DEC-0014 asks the refusal to say when the drive was cleaned.
- **The cleaned check comes after the role check** in save, restore and read. A role refused before keeps its refusal.
- **A mission that cannot be read stops `clean_drive`.** It does not decide without that mission.
- **Not done, but planned for milestone 3 (contract in `notes/milestones/3/contract.md`).** `clean` with an authority fetches first. When an authority step fails, the local content is kept and `sync` deletes the authority's content ref of a drive cleaned here, in the same atomic push. Git 2.43 accepts negative refspecs in a push, for `push` to skip a stale content ref (checked by hand).

## Assumptions that turned out false

- The mission's `touches` assume a ref can be deleted from `drive.rs` and `transport.rs`. The store's guard puts every ref write in `write.rs`.
- The mission assumes `Drive`'s `apply` can refuse within `drive.rs`. Its error type is in `progress.rs`.

## Not done, and why

- The second-`Cleaned` refusal, the content-ref deletion, all of milestone 3 and all of milestone 4: blocked, as above.

## Notebook candidates

- `Stored for Drive` uses the definition as the snapshot (`stored.rs`, `create` returns it as it is). A creation record whose `cleaned` is set would create a drive that is cleaned already. Every creation path builds the drive with `Drive::new`, so none does today. (`stored.rs`, commit `881896d`)
