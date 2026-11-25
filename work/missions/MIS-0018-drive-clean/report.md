Complete: 10 of 10 checklist lines covered; format, lint and tests pass on `6c51e2b`.

Started 2026-11-25T16:45:59Z. Blocked at 16:58Z. Resumed at 17:00Z after the widening. Finished at 17:15Z.

## Widening of `touches`

The first pass stopped on two files outside `touches`:
- `crates/minifactory-store/src/write.rs`: the guard test `nothing_writes_a_ref_but_the_one_transaction` (`tests/store/append.rs`) keeps every ref write in its one transaction, and that transaction could not delete a ref.
- `crates/minifactory-model/src/progress.rs`: `Snapshot::apply` returns `Refusal`, and no variant of it names a drive.

Commit `5a1a0c0` on the base branch added both files to `touches`. I merged it (`5bb734d`) and read the mission file there before relying on it. The guard test is unchanged and passes.

## What was built

**Milestone 1, the model** (`crates/minifactory-model/src/drive.rs`, `progress.rs`).
- `Drive` gains `cleaned: Option<Timestamp>`. It is not written when `None`, so drives stored before read back and write back the same.
- `DriveEvent` gains `Cleaned { at }`. Applying it records the time; applying it to a drive already cleaned returns the new `Refusal::DriveCleaned { drive, at }`, which names the first clean.
- `Drive::may_clean(&[(MissionId, MissionState)])` returns a `CleanRefusal`: `Permanent`, `Cleaned { at }`, `NoMission` or `Unfinished { mission, state }`, checked in that order.

**Milestone 2, the store** (`drive.rs`, `write.rs`, `error.rs`).
- `Store::clean_drive(id, at, remote)` takes the store-wide lock and reads every mission that owns the drive (its own drive or one in its `drives` list). It checks `may_clean`, appends `Cleaned`, then deletes the content ref.
- Deletion goes through the store's one transaction. `write.rs`'s `transact` and the new `delete_refs` both build steps for one private `apply_steps`, the only place the transaction is used.
- `save_drive`, `restore_drive` and `drive_save_files` refuse a cleaned drive with `StoreError::DriveCleaned { drive, at }`, after the role check.
- New `StoreError` variants `DriveCleaned`, `NotCleanable` and `CleanNotPushed` each have an arm in every exhaustive match in the CLI (`failure.rs`, `drive.rs`, `init.rs`, `read.rs`, `diff.rs`).

**Milestone 3, the authority and the other clones** (`transport.rs`, `drive.rs`).
- With an authority, `clean_drive` fetches first. It then pushes the drive ref alone (`push_clean`), then deletes the content ref there in a second push, then deletes it here.
- If either push fails, `CleanNotPushed` says which one, and the content ref here is kept. A refused first push deletes nothing anywhere.
- `fetch` (and so `sync`) deletes the local content ref of every cleaned drive in one transaction, and reports it in the new `Fetched::dropped` rather than in `forwarded`.
- `push` excludes the local content ref of a cleaned drive with a negative refspec.
- `sync`, after its fetch, also deletes on the authority the content ref of any drive cleaned here, in the same atomic push as the drive refs. This finishes a clean the authority did not see.

**Milestone 4, the command** (`crates/minifactory-cli/src/drive.rs`, `cli.rs`, `main.rs`, `sync.rs`, `failure.rs`).
- `minifactory drive clean [<DRV-ID>]` is a human gate.
- With an identifier, a refused drive exits 1 with one line giving the reason.
- Without one, it cleans every eligible drive and lists each other drive as `skipped` with its reason.
- Each cleaned line names the content ref deleted, the folder left on disk, and either "`<authority>` reached" or "no authority configured, so it was cleaned in this clone only". `--json` carries `cleaned`, `skipped`, `authority` and `reached`.
- `drive restore` refuses a cleaned drive before comparing its folder. `drive save` and `diff` print "DRV-… was cleaned on <UTC>".
- `sync` lists the content refs it dropped.

## Checklist, line by line

| Line | Tests | Variants covered | Evidence |
| --- | --- | --- | --- |
| Model allows only a `mission` drive of a done/abandoned mission, refuses each other case with its reason, refuses a second `Cleaned` | `drive/tests.rs`: `a_mission_drive_of_a_done_or_abandoned_mission_may_be_cleaned`, `a_permanent_drive_is_never_cleaned`, `a_drive_of_an_unfinished_mission_is_refused_with_its_state`, `a_drive_no_mission_owns_is_refused`, `a_cleaned_drive_is_refused_as_already_cleaned`, `a_second_cleaned_event_is_refused_naming_the_first`, `a_cleaned_event_records_when_the_drive_was_cleaned`, `a_drive_never_cleaned_reads_and_writes_as_before` | done, abandoned; a shared drive whose lifetime is the mission's; permanent with and without an owner; draft, ready, running, review, problem; no owner; one unfinished owner among finished ones; already cleaned; a second `Cleaned` through `apply` and `replay` | 5 failed at `90ea54c`; 1 failed at `88fb394`. All 8 pass from `1a306ee`. `a_drive_never_cleaned_…` passed on the stub, since it guards preserved behaviour. |
| Cleaning records `Cleaned`, deletes the content ref; history kept | `clean.rs`: `a_done_missions_drive_is_cleaned_and_its_history_kept`, `an_abandoned_missions_drive_is_cleaned`, `a_drive_never_saved_is_cleaned_too` | done, abandoned, never saved; history count +1, first record the creation, last `Cleaned`, `verify` clean | Failed at `9624bac`; pass from `1a50452`. |
| Every refused clean writes nothing | `clean.rs`: `every_refused_clean_writes_nothing`, `every_mission_state_but_done_and_abandoned_is_refused`; `cli/clean.rs`: `a_permanent_drive_is_refused`, `a_drive_of_a_ready_mission_is_refused` | permanent (notebook, and a declared permanent drive with a done owner); no owner; each of the 5 unfinished states; already cleaned | All refs compared before and after. Failed at `9624bac`; pass from `881896d`. |
| `drive save`, `drive restore`, `diff` refuse a cleaned drive with one line, in the store and through the binary | `clean.rs`: `save_restore_and_reading_a_save_refuse_a_cleaned_drive`, `a_drive_cleaned_by_its_event_alone_is_refused_too`; `cli/clean.rs`: `restore_save_and_diff_refuse_a_cleaned_drive` | store: save from a head and from nothing, as coder and human; restore as reviewer and human; save 0 and 1. Binary: `drive restore`, `drive save`, `diff`, and `diff --from 0 --to 1`, each exiting 1 with one line | Store failed at `9624bac`; binary failed at `805a535`. All pass at `6c51e2b`. |
| With an authority: the event reaches it before the content is deleted there; another clone's sync drops its content ref; the authority never gets it back | `clean.rs`: `a_clean_with_an_authority_sends_the_event_then_deletes_the_content_there`, `a_refused_event_push_deletes_nothing_and_a_sync_finishes_the_clean`, `a_clean_here_alone_is_finished_on_the_authority_by_the_next_sync`, `a_fetch_drops_the_content_of_a_cleaned_drive`, `another_clone_syncs_and_loses_the_content_and_the_authority_never_gets_it_back`, `a_push_never_sends_the_content_of_a_cleaned_drive`; `cli/clean.rs`: `with_an_authority_the_clean_reaches_it` | Order checked by an `update` hook on the bare authority logging each update: the drive ref, then the deletion. First push refused: nothing deleted. Clone B: fetch, sync, then save refused, then sync again with the authority still empty. Plain push from a clone holding the stale ref. | Real git, two clones, bare authority. 6 failed at `a37ddb3`; pass at `a6c240b`. |
| `drive clean` refused to `author`, `coder`, `reviewer`, `fixer`, nothing written | `cli/clean.rs`: `drive_clean_is_a_human_gate_refused_to_every_agent_role` | 4 roles × (with an id, without) | Refs compared; one line naming the command, the role and the gate. Failed at `805a535`, passes at `6c51e2b`. |
| `drive clean` with no id cleans every eligible drive and lists each skipped one with its reason; permanent drives, the notebook included, are never cleaned | `cli/clean.rs`: `all_eligible_drives_are_cleaned_and_the_others_listed`, `a_permanent_drive_is_refused` | done and abandoned cleaned; ready and notebook skipped with their reasons; a second run lists all four as skipped (two already cleaned), in text and JSON | Failed at `805a535`, pass at `6c51e2b`. |
| Preserved behaviour: existing drive tests pass, assertions unchanged | The whole suite | — | No existing assertion changed (see "Commits that changed tests"). |
| fmt, clippy, tests; sync and race tests 5 times | — | — | See "Commands". |
| Report maps each line to evidence | This table | — | — |

## Commands on the final commit (`6c51e2b`)

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| `cargo test --workspace --no-fail-fast` | pass. CLI: 71 unit, 178 end-to-end. Model: 182. Store: 134, plus 1 and 2 doc tests. |
| Store `sync:: clean:: lock::` and CLI `sync:: race:: clean::`, 5 runs in a row | 5 × (24 store, 26 CLI) pass; `notes/five-runs.txt` |

28 tests are new: 8 in the model, 13 in the store, 7 through the binary.

## Tests run against the code before the change

No test guards a fix of earlier behaviour, so no old-code run was required. Each tests commit compiles alone on stubs, and its new tests fail there for the reason their requirement gives: `90ea54c`, `88fb394`, `9624bac`, `a37ddb3`, `805a535`.

## Commits that changed tests

- `90ea54c`: one comment in `drive/tests.rs` that had become untrue ("The model defines no drive event yet"). No assertion changed.
- `a6c240b`: in my own new test `a_refused_event_push_deletes_nothing_and_a_sync_finishes_the_clean`, written at `a37ddb3`, one assertion expected the authority hook's own message in the error. The store's existing `reason()` keeps only git's `error:`, `fatal:` and rejected lines, and no requirement asks for the hook's text. It now asserts that the line names the drive and the authority, next to the existing check for "deleted nowhere". This narrows a check of my own test; no requirement's assertion was weakened.
- Every other test change adds a new test.

## Decisions where the mission left room

- **Several owners must all be finished**; otherwise the first unfinished one is named. Why: content a running mission still reads is never deleted, and the Scope excludes shared drives whose missions differ. Cost if wrong: such a drive is refused when it could have been cleaned.
- **Order of reasons: permanent, already cleaned, no owner, unfinished.** A second human is told the drive was cleaned whatever the missions are now.
- **`Cleaned` carries `at`**, since DEC-0014 asks the refusal to say when.
- **A clean with an authority fetches first**, so a second human is refused as "already cleaned", which is the accepted risk's outcome. Cost: a refused clean with an authority may have forwarded refs from the authority, as `sync` does. The clean itself writes nothing, and the refused-clean tests run without an authority.
- **When an authority step fails, the content ref here is kept**, and `sync` finishes the clean. It deletes the authority's content ref of a drive cleaned here, in the same atomic push as the drive ref. Why: otherwise an interrupted clean would leave the content on the authority for good, against DEC-0014. Cost if wrong: `sync` does one kind of deletion the mission does not name.
- **The deletion on the authority runs only when the last fetch saw the ref there** (its tracking ref). Some git versions refuse to delete a remote ref that does not exist.
- **The `drive clean` gate checks the role before anything is read**, so an agent learns nothing of the drives.
- **The cleaned check follows the role check** in save, restore and read, so a role refused before keeps its refusal.
- **Without an identifier, already-cleaned drives are listed as skipped**, since the mission asks to list every other drive. Cost: that list grows with every mission.

## Assumptions that turned out false

- The first `touches` assumed a ref could be deleted from `drive.rs` and `transport.rs`, and that a drive event could be refused within `drive.rs`. Both needed the files added at `5a1a0c0`.

## Not done, and why

Nothing in the mission. `drive status` on a cleaned drive was not changed, since the mission does not name it. It reports the folder against a head that no longer exists.

## Notebook candidates

- `Stored for Drive` uses the definition as the snapshot (`crates/minifactory-store/src/stored.rs`, `create`). A creation record whose `cleaned` is set would create a drive that is cleaned already. Every creation path builds drives with `Drive::new`, so none does today. (`6c51e2b`)
- `reason()` in `transport.rs` drops a remote hook's own message (`remote: …` lines) and keeps only git's summary, so a refusal by an authority hook reads as "failed to push some refs". (`6c51e2b`)
- `minifactory drive status` on a cleaned drive does not say it was cleaned. (`crates/minifactory-cli/src/drive.rs`, `6c51e2b`)
