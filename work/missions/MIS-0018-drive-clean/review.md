# MIS-0018 review

Reviewed head: `3e3b621` on `claude/mis-0018-drive-clean` (pull request #37, base `claude/charming-keller-nq6s5p`). The standard is `mission.md` at that head, `touches` as widened at `5a1a0c0`. Lane `full`.

Review started 2026-11-25 17:15 UTC, finished 17:27 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands. Its "Commands" table names `6c51e2b`; the only commit after it (`3e3b621`) touches the mission folder alone, and the results below are at `3e3b621`.

## Commands

At `3e3b621`:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace --no-fail-fast` | exit 0: CLI 71 unit and 178 end-to-end, model 182, store 0 unit and 134 integration, doc tests 0, 1 and 2; 0 failed |
| Store `sync:: clean:: lock::` and CLI `sync:: race:: clean::`, 5 runs in a row | 5 × (24 store, 26 CLI) passed; runs took 75, 66, 66, 64 and 65 s (store part 51 to 54 s, CLI part 11.5 to 11.9 s) |

## Checklist

M is `crates/minifactory-model/src/drive/tests.rs`, S is `crates/minifactory-store/tests/store/clean.rs`, E is `crates/minifactory-cli/tests/cli/clean.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Model: only a `mission` drive of a done/abandoned owner; each other case refused with its reason; a second `Cleaned` refused; tests fail before | M `a_mission_drive_of_a_done_or_abandoned_mission_may_be_cleaned`, `a_permanent_drive_is_never_cleaned`, `a_drive_of_an_unfinished_mission_is_refused_with_its_state`, `a_drive_no_mission_owns_is_refused`, `a_cleaned_drive_is_refused_as_already_cleaned`, `a_second_cleaned_event_is_refused_naming_the_first`. Run by me: 5 fail at `90ea54c`, the double clean fails at `88fb394` | yes |
| Clean records `Cleaned`, deletes the content ref, history kept | S `a_done_missions_drive_is_cleaned_and_its_history_kept` (commit count +1, first record `Created`, last `Cleaned`, `verify` clean), `an_abandoned_missions_drive_is_cleaned`, `a_drive_never_saved_is_cleaned_too` | yes |
| Every refused clean writes nothing | S `every_refused_clean_writes_nothing`, `every_mission_state_but_done_and_abandoned_is_refused` (all `refs/minifactory` compared before and after); E `a_permanent_drive_is_refused`, `a_drive_of_a_ready_mission_is_refused` | yes |
| save, restore, diff refuse a cleaned drive with one line, store and binary | S `save_restore_and_reading_a_save_refuse_a_cleaned_drive` (asserts the variant, the drive, the time and a single line), `a_drive_cleaned_by_its_event_alone_is_refused_too`; E `restore_save_and_diff_refuse_a_cleaned_drive` | yes |
| With an authority: event before deletion there; other clone's sync drops; authority never gets it back | S `a_clean_with_an_authority_sends_the_event_then_deletes_the_content_there` (an `update` hook logs the drive ref update, then the deletion, in that order), `another_clone_syncs_and_loses_the_content_and_the_authority_never_gets_it_back`, `a_push_never_sends_the_content_of_a_cleaned_drive`, `a_refused_event_push_deletes_nothing_and_a_sync_finishes_the_clean`, `a_clean_here_alone_is_finished_on_the_authority_by_the_next_sync`, `a_fetch_drops_the_content_of_a_cleaned_drive`. Real git, two clones, bare authority. 6 fail at `a37ddb3` | yes |
| Refused to each agent role, nothing written | E `drive_clean_is_a_human_gate_refused_to_every_agent_role` (4 roles, with and without an id, refs compared) | yes |
| No id: every eligible cleaned, each skipped listed with reason; permanent and notebook never cleaned | E `all_eligible_drives_are_cleaned_and_the_others_listed` (text and JSON, and a second run), `a_permanent_drive_is_refused` | yes |
| Preserved behaviour: existing drive tests pass, assertions unchanged | full suite passes; the only removed lines in existing test files are a two-line comment in M that had become untrue | yes |
| fmt, clippy, tests, code rules; sync and race tests 5 times | commands above. The added non-test code has no `unwrap`, `expect`, `panic!`, `let _ =`, `_ =>` or `#[allow]`; each new `StoreError` variant has its own arm in the CLI matches | yes |
| Report maps each line to its proof | `report.md`, "Checklist, line by line" and "Commands" | yes |

## What I tried to break

From a scratch crate outside the repository (path dependencies on `minifactory-model` and `minifactory-store`, the store's test helpers included by `#[path]`), real git, a bare authority and two clones:

- **Content back through sync under a race (review focus 1 and 3).** Clone A runs `clean_drive(.., Some("origin"))` while a real thread in clone B loops 15 times over `save_drive` with fresh content then `sync`, with A starting 0, 30, 60, 90 and 120 ms into B's loop; then both clones sync twice. Run three times, 15 rounds in all: every clean returned `Ok`, and afterwards neither the authority, A nor B held `refs/minifactory/drive-content/DRV-0001`. B's saves succeed until its fetch brings the event, then are refused with the cleaned error; once a B sync whose fetch preceded A's event push was refused as a whole by the atomic push (the drive ref behind), and the next one dropped the content. Holds.
- **A stale clone saves, then pushes (misuse) and syncs.** B saves new content after A's clean but before fetching, then calls `push` without fetching: refused atomically ("the remote contains work that you do not have"), authority unchanged. Then `sync`: the content ref is reported dropped, absent in B and on the authority. Holds.
- **A clean without the authority on a clone that has one, then `sync`.** The authority loses the content ref; a second `clean_drive` with the authority is refused `NotCleanable`. Holds.
- **Deleting a ref the authority no longer has** (git 2.43, the version here): `git push --atomic :refs/minifactory/nope` exits 0 with a remote warning, so a concurrent sync that already deleted the content does not make the clean's second push fail here.
- **The gate, through the binary.** `MINIFACTORY_ROLE` set to `author`, `coder`, `fixer`: refused with the one-line gate failure; `Coder`, `REVIEWER`, empty and `bogus`: refused by the marker check (DEC-0012). No ref written.
- **Permanent and ownerless drives, through the binary.** A `permanent` notebook drive and a `mission` drive no mission owns: `drive clean` lists both as skipped with their reason (exit 0); `drive clean DRV-0001` and `DRV-0002` each exit 1 with one line; an unknown `DRV-0099` exits 1 with the missing-drive line. Refs unchanged.

## Process checks

- **Tests before code.** Each tests commit (`90ea54c`, `88fb394`, `9624bac`, `a37ddb3`, `805a535`) built alone in a worktree outside the repository with its own build directory, and its new tests failed there (5, 1, 7, 6 and 7 failures). On the code before the mission (`5a1a0c0`) with the new test files copied in, the model and store tests do not compile (no `clean_drive`, `may_clean`, `CleanRefusal`, `Cleaned`) and the 7 end-to-end tests fail.
- **Touches.** Every changed file is in `touches` as widened at `5a1a0c0`, or in the mission folder. The guard test `nothing_writes_a_ref_but_the_one_transaction` is unchanged and passes; ref deletion goes through the one `apply_steps`.
- **Dependencies.** No `Cargo.toml` or `Cargo.lock` change.
- **Changed existing tests.** Only the comment in M and the two `mod clean;` lines in the test `main.rs` files. The narrowed assertion the report describes at `a6c240b` is in a test new to this mission, and the requirement it covers ("deleted nowhere", names the drive and authority) is still asserted.
- **Bypass.** `Store::append::<Drive>` is public and appends `DriveEvent::Cleaned` without `may_clean`; see the first notebook candidate. The CLI never calls it with an event (its only `append::<Drive>` is the creation in `drive create`), and save, restore and read refuse such a drive all the same (S `a_drive_cleaned_by_its_event_alone_is_refused_too`).
- **Commits.** `90ea54c` to `3e3b621`, 14 commits including the merge `5bb734d` of the base branch at `5a1a0c0`. The branch did not move during the review.

## Notebook candidates

```markdown
+++
id = "NB-0073"
status = "open"
source = "MIS-0018 review 1, note 1"
file = "crates/minifactory-store/src/drive.rs"
commit = "3e3b621"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`Store::clean_drive` checks `Drive::may_clean`, but `Store::append::<Drive>` is public and appends `Record::Event(DriveEvent::Cleaned { .. })` to any drive, a permanent one or one whose mission is running, without that check. Only a library caller written to bypass `clean_drive` does it; the CLI never appends a drive event. The drive's content stays, but save, restore and read then refuse it. Not blocking: a crafted caller the mission does not name.

A later mission could refuse drive events in the generic `append` and keep `Cleaned` to `clean_drive`; small.
```

```markdown
+++
id = "NB-0074"
status = "open"
source = "MIS-0018 review 1, note 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "3e3b621"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`push_clean` deletes the content ref on the authority only if the clean's own fetch saw it there (`tracking_ref`). If another clone first pushes the content ref between that fetch and the clean's event push (its first save of a drive never saved before, concurrent with the clean), the authority keeps the content after `clean` reports success, until the next `sync` of any clone that has the event, which deletes it. DEC-0014's "deletes ... on the authority" is late, not broken. My race attack (drive saved before the clean) never hit this window.

A later mission could make the second push unconditional on git versions that accept deleting an absent ref, or re-fetch before it; small.
```

```markdown
+++
id = "NB-0075"
status = "open"
source = "MIS-0018 review 1, note 3 (coder's report)"
file = "crates/minifactory-cli/src/drive.rs"
commit = "3e3b621"
kind = "defect"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`minifactory drive status` on a cleaned drive does not say it was cleaned and compares the folder against a head that no longer exists. The mission does not name `status`, so it is outside the checklist.

A later mission adds the cleaned time to `drive status` text and JSON; small.
```

```markdown
+++
id = "NB-0076"
status = "open"
source = "MIS-0018 review 1, note 4 (coder's report)"
file = "crates/minifactory-store/src/stored.rs"
commit = "3e3b621"
kind = "trap"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`Stored for Drive` takes the definition as the first snapshot, and `Drive` now carries `cleaned`. A `Record::Created` whose drive has `cleaned` set creates a drive that is cleaned already, without a `Cleaned` event in its history. Every creation path builds drives with `Drive::new`, so none does today.

A later mission could refuse a creation record with `cleaned` set; small.
```

```markdown
+++
id = "NB-0077"
status = "open"
source = "MIS-0018 review 1, note 5"
file = "crates/minifactory-cli/src/drive.rs"
commit = "3e3b621"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`drive clean` without an identifier calls `clean_drive` once per drive, and each call with an authority fetches from it, then pushes twice for each drive cleaned. With many drives that is one fetch per drive, skipped ones included. Correct, only slow; the mission does not ask for one fetch.

A later mission could fetch once and check eligibility before taking each drive; medium, since the lock is held per drive.
```

The coder's second candidate (a hook's own `remote:` lines dropped from a refused push) is NB-0042, already open; no new note.

## Notebook upkeep

Open notes on files this mission touched (`drive.rs`, `transport.rs`, `write.rs`, `error.rs`, `progress.rs`, the CLI sources): none becomes `fixed` or `obsolete` at `3e3b621`. NB-0042 (push error drops remote lines) still holds, and `push_clean` reuses the same `reason`. NB-0046 (catch-all bindings on `StoreError`) still holds as a rule; this mission added no catch-all.
