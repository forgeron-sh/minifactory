# MIS-0008 review (full lane)

Reviewed head: `66cf5ba483d497e3e27b52719efecc79696558b0` of `claude/mis-0008-drives` (PR #20), based on `main` at `9ec1429`.

## Verdict: valid

No blocking finding. Every checklist line has a test that reads true and fails without the code; every attack below held. The CI failure of PR #20 is not this mission's: it is the store push bug that MIS-0009 fixes (see "CI").

## Commands

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | exit 0: model 174, store 113, CLI end to end 91, CLI unit 9, doc 3 (0 + 1 + 2), all passed, 0 ignored |

Local git is 2.43.0.

## CI

PR #20's `check` job (run 45284800765, git 2.55.0) failed on one test: `race::a_sync_never_pushes_part_of_a_mission_creation` at `crates/minifactory-cli/tests/cli/race.rs:181`, with `cannot push to origin: ... fatal: the remote end hung up unexpectedly`. 90 of 91 CLI tests passed. This failure comes from the push bug fixed by MIS-0009, not from this mission:

- the test and the push code it hits are unchanged by this branch (`race.rs` is not in the diff; `transport.rs` only changes fetch and its report);
- MIS-0009's fix commit `aa4be97` names this exact test: since git 2.49, `git push --atomic --porcelain` with no local ref under `refs/minifactory/` fails with "No refs in common" and a hung-up receive-pack, so a sync that races ahead of the first write fails;
- `main` at `9ec1429`, which this branch is based on, also fails CI (run 45278088665);
- the branch does not carry the MIS-0009 fix, and the test passes locally on git 2.43 in every run here.

The branch should be re-run in CI once MIS-0009 is merged and merged into it.

## Checklist

| Line | Covering tests (read) | Holds |
| --- | --- | --- |
| Imposed layout refuses naming the allowed ones; every limit at its edge | model `the_imposed_layout_refuses_every_other_path_naming_the_allowed_ones`, `exactly_two_mebibytes_is_allowed_and_one_byte_more_is_refused`, `two_hundred_files_are_allowed_and_one_more_is_refused`, `a_symbolic_link_is_refused_naming_it`, `a_nul_byte_or_invalid_utf8_is_refused_naming_the_file`, `a_file_named_like_a_secret_is_refused_naming_it`; store `drives::a_save_at_the_size_cap_is_written_and_one_byte_over_is_refused`, `drives::a_save_of_two_hundred_files_is_written_and_one_more_is_refused`, `drives::a_save_is_refused_naming_every_file_outside_the_rules` | yes |
| One commit whose tree equals the folder; byte-for-byte restore; unchanged folder writes no second commit | `drives::a_save_writes_one_commit_whose_tree_equals_the_folder`, `drives::a_restore_reproduces_the_folder_byte_for_byte`, CLI `drive::a_save_writes_the_folder_and_a_restore_elsewhere_reproduces_it` | yes |
| Stale `expected` refused naming the new head, writes nothing; two writers through the binary never corrupt | `drives::a_save_whose_expected_head_is_stale_is_refused_naming_the_new_head_and_writes_nothing` (refs and object count unchanged), CLI `drive::two_writers_racing_on_one_drive_never_corrupt_its_ref` (two worktrees, five rounds, one winner, chain of one, fsck) | yes |
| Role outside writers / readers refused naming command and role; human does both; `drive create` refused to every agent role with `MINIFACTORY_ROLE` | CLI `drive::a_save_or_restore_by_a_role_the_drive_does_not_allow_is_refused_naming_it`, `drive::drive_create_is_a_human_gate_refused_to_every_agent_role`; store `drives::a_role_outside_writers_cannot_save_and_one_outside_readers_cannot_restore` | yes |
| `list`, `read_board`, `fetch`, `verify` stay correct for a non-text commit, blob, tree, symbolic ref, no drive; `list drives` lists every drive | `contents::bad_content_refs_stored_by_hand_stop_no_listing_or_board_and_are_reported`, `contents::a_fetch_carries_good_content_and_sets_bad_content_aside`, `contents::bad_content_pushed_by_a_clone_stops_none_of_its_reads_or_transport`, `contents::a_local_content_ref_that_is_no_commit_does_not_stop_a_fetch`, `contents::a_content_commit_under_any_entity_folder_is_a_stray_of_it`, `contents::a_local_ref_that_is_no_commit_in_any_folder_does_not_stop_a_fetch` (NB-0022, every folder), CLI `drive::list_drives_and_show_give_the_head_and_the_size` | yes |
| A restore never writes outside its destination (hand-made `..` and absolute) | `drives::a_restore_never_writes_outside_its_destination` | yes |
| `mission new` creates the drive in the same group, atomically; failure leaves neither | `drives::a_mission_and_its_drive_are_created_in_one_transaction`, `drives::a_mission_creation_that_fails_leaves_neither_the_mission_nor_its_drive` (drive ref locked), CLI `drive::a_mission_new_that_fails_leaves_neither_the_mission_nor_its_drive` (mission ref locked) | yes |
| A failed boundary save leaves exit code and stdout unchanged | CLI `boundary::a_failed_boundary_save_leaves_the_exit_code_and_stdout_unchanged` (two repositories, text and JSON, every boundary command, one stderr line, equal boards) | yes |
| `sync` carries content to a second clone, folders equal; diverged ref reported and left alone | CLI `boundary::sync_carries_a_drive_to_a_second_clone_whose_restore_equals_it`, `boundary::a_diverged_content_ref_is_reported_by_sync_and_left_alone`; store `contents::a_fetch_moves_content_forward_only_and_reports_a_diverged_ref` | yes |
| `.minifactory/` excluded after `init`; `git status` clean after a restore | CLI `drive::init_excludes_the_drives_folder_from_the_code_once`, `drive::a_save_writes_the_folder_and_a_restore_elsewhere_reproduces_it` | yes |
| anyhow / thiserror; no unwrap, panic, unchecked index, `let _ =`; exhaustive matches; clippy | clippy passes with the workspace lints; a grep of the added non-test lines finds no `unwrap`, `expect`, `panic!`, `let _ =`, `#[allow]` or literal index; the two `_` arms are on `&str` and a slice in `drive/content.rs:47,67`. See notebook item 4 on a catch-all binding | yes |

## What I tried to break

All from a scratch crate outside the repository depending on the crates by path, on real repositories, real clones and real threads.

1. **Restore escaping its destination**, twelve hand-made trees written with gix (bypassing git's checks), each on a free drive: an entry named `..` holding a file, an entry named `.`, a blob named `../../pwned`, a blob named `/tmp/pwned-mf`, a link to `/etc`, a link `d` beside a tree `d` holding a file, an empty name, `.GIT/config`, a submodule entry, a file and a folder of the same name, a tree entry pointing at a blob, a binary blob. Every restore was refused before writing; no file appeared outside the destination; `list` still listed the drive. `verify_contents` flagged eleven of twelve: the file-and-folder collision was not flagged and its restore failed with `File exists (os error 17)` (notebook item 1).
2. **Compare-and-swap under real threads**: eight threads, each with its own `Store`, saving different folders with the same `expected`, five rounds. Every round: exactly one save won, seven got `DriveMoved`, no other error, the head was the winner's and its parent the expected head. Chain length 6 as expected; `git fsck --strict` clean.
3. **Through the binary**: a coder in worktree `a` with an unrestored folder runs `milestone start` after worktree `b` saved the drive. Exit 0, stdout unchanged, one stderr line naming the moved ref and the new head. A reviewer restore came out read-only (`r--`/`r-x`), `git status --porcelain` empty; reviewer `drive save` and `drive create` were refused on one line naming the command and the role.
4. **Forward-only fetch with real clones**: clone `a` force-pushed a sibling save over `b`'s base on the authority. `b`'s fetch reported the content ref as diverged and kept its own save; `b`'s sync refused to push it, and the authority kept `a`'s head.
5. **Tree order**: a folder holding `a.txt`, `a/x`, `a-b`, `a0` saved to a tree in git's order (`a-b`, `a.txt`, `a`, `a0`), `fsck --strict` clean, and a second save wrote nothing.
6. **Model edges**: `.env`, `.ENV.local`, `x.PEM`, `id_rsa.pub`, `MIL-1`, `fixes/0`, `fixes/4`, `Findings/x`, `findings/x/.Git/y` all refused; `milestones/MIL-0001/x` and `fixes/1/x` allowed. `findings/.env/notes.md` and `findings/id_ed25519` are allowed (notebook item 5).
7. **A symbolic link as the drive's folder itself**: `.minifactory/drives/DRV-0001` a link to a folder outside the working tree. The save followed it and saved the outside folder's files (notebook item 2). The restore replaced the link with a real folder and left the outside folder untouched.
8. **The API around the mission drive**: `Store::create_mission_with_drive` accepted a drive with a free layout and the reviewer as its only writer (notebook item 3).

## Tests against the code before the change

Each tests commit run in a worktree outside the repository with its own `CARGO_TARGET_DIR`, `cargo test --workspace --no-fail-fast`. Every one compiles.

| Tests commit | New tests failing there | New tests passing there |
| --- | --- | --- |
| `f619175` (M1) | 16 model tests | 5: `a_relative_path_without_dot_dot_or_an_empty_segment_is_valid`, `the_default_limits_are_two_mebibytes_and_two_hundred_files`, `the_free_layout_allows_every_valid_path`, `the_imposed_layout_allows_the_three_folders_of_the_mission_drive` (acceptance halves, whose refusal counterparts fail), `entity::a_mission_records_its_own_drive_and_an_older_one_reads_without` (the field ships with the tests commit) |
| `781c926` (M2) | 22 store tests, `hash::the_drives_folder_at_the_root_is_not_hashed` included | 1: `drives::a_save_or_restore_of_a_drive_that_does_not_exist_is_refused` (stub returns `Missing`; disclosed) |
| `7d37a2d` (M3) | 12 | 0 |
| `cb471c0` (M4) | 6 | 0 |
| `0868f1e` (M5) | 5 | 0 |
| `09810ac` | 1: `contents::a_local_ref_that_is_no_commit_in_any_folder_does_not_stop_a_fetch` | 0 |
| `66cf5ba` | 0 | 1: `drives::a_restore_never_writes_outside_its_destination`, written after the code (disclosed; the coder showed it fails with the check removed) |

`main` (`9ec1429`) passes all of its 321 tests in the same setup.

## Changed existing tests

Only additions: `entity/tests.rs` gains one test, `drive/tests.rs` adds `content.rs` to the sources scanned by `no_library_source_names_the_notebook` (widens it), `hash.rs` gains one test, and `main.rs` of each test binary declares the new modules. No existing assertion was removed or weakened; the existing CLI and store tests pass unchanged.

## Public API read for bypasses

`save_drive`, `Writer::save_drive`, `restore_drive`, `drive_changes`, `drive_head`, `drive_size`, `drive_history`, `verify_contents`, `create_mission_with_drive`, `exclude_local_dir`, and the `DriveLimits` value. No trait or closure is taken. The store always applies `DriveLimits::default()` to saves and restores; the open limits in `drive_changes` only compare. The role and `expected` are the caller's, as every role in this project is (DEC-0010), so the compare-and-swap protects the ref but cannot tell a restored head from one the caller looked up. The content ref is written only by `save_drive`; `transact` is crate-private. The one bypass of a stated rule is item 3 below.

## Concurrency, five runs in a row

CLI: `race::` and `drive::two_writers_racing_on_one_drive_never_corrupt_its_ref` (6 tests). Store: `lock::`, `writer::`, `drives::a_writer_saves_under_the_store_lock`, `sync::two_clones` (8 tests).

| Run | CLI | Store |
| --- | --- | --- |
| 1 | ok, 10.23 s | ok, 46.70 s |
| 2 | ok, 10.25 s | ok, 46.69 s |
| 3 | ok, 10.24 s | ok, 48.80 s |
| 4 | ok, 10.35 s | ok, 48.70 s |
| 5 | ok, 10.27 s | ok, 47.75 s |

## Process

Tests were committed before code at every milestone, with stubs so each tests commit compiles. Every touched file is under `crates/**` or the mission's `report.md`. No dependency was added; `Cargo.lock` is unchanged.

## Notebook candidates

None of these blocks.

1. **`verify_contents` misses a tree that cannot be written to disk** (`crates/minifactory-store/src/drive.rs:443`, `checked_files`). A tree holding a file and a folder of the same name passes every check, is not flagged by `verify` or by a fetch's `contents`, and its restore fails with an I/O error. The restore still writes nothing outside its staging folder. A case collision (`A.md` and `a.md`) would do the same on a case-insensitive file system. The checklist's cases are covered; this one is not among them.
2. **A save follows a drive folder that is itself a symbolic link** (`crates/minifactory-store/src/drive.rs:126`, `std::fs::metadata`). Links inside the folder are refused, but the folder itself is not checked with `symlink_metadata`, so a link at `.minifactory/drives/<DRV>` saves whatever folder it points at.
3. **`Store::create_mission_with_drive` accepts any drive** (`crates/minifactory-store/src/drive.rs:305`). It checks that the mission names the drive, not that the drive is `Drive::for_mission`: a free layout with the reviewer as writer was accepted. Only the CLI builds the right drive.
4. **Catch-all bindings on `StoreError`** in `crates/minifactory-cli/src/drive.rs:382` (`other =>`) and `crates/minifactory-store/src/drive.rs:628` (`Err(err) => Err(err)` after one variant). They keep the letter of the rule (no `_`) but a new variant would fall in silently. `mission.rs:207` has the same pattern from before this mission, so it is a codebase-wide question.
5. **The secret-name rule judges only the file name**: `findings/.env/notes.md` and `findings/id_ed25519` are saved. This is what the mission's list says, so a decision, not a fix.
6. **The report's claim that each tests commit's new tests fail there** misses the five model tests and the entity test that passed at `f619175` (table above). They are acceptance halves with failing counterparts, so nothing is unguarded.
7. **For the human: should the reviewer write the mission drive?** The mission asks for a save at `review not-valid`, but `Drive::for_mission` makes only the coder and the fixer writers, so the reviewer's boundary save is skipped in silence (`crates/minifactory-cli/src/drive.rs:286`) and only a human's `review not-valid` saves. The coder raised this in the report; it needs a decision, not a code change here.
8. **The mission's context names two decision files that do not exist** (`DEC-0004-drives-are-entities.md`, `DEC-0005-findings-and-the-notebook.md`); the files are `DEC-0004-drives.md` and `DEC-0005-findings.md`.
