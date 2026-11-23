# MIS-0008 report

## What was built

A drive is now a real folder, `.minifactory/drives/<DRV>/` at the root of the working tree, saved as a chain of commits on `refs/minifactory/drive-content/<DRV>` and carried by `sync`. The drive's entity ref still holds its definition, so listing drives never reads a folder. Each milestone has a tests commit followed by a code commit. After milestone 5, two commits add a test that a local ref at a blob in any folder does not stop a fetch, then the fix it needed (see "Decisions" below). A last test commit adds the hand-made tree test of the restore, which milestone 2 had missed. On the final commit, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass: 174 model tests, 113 store tests, 91 CLI end-to-end tests, 9 CLI unit tests and 3 doc tests. The concurrency tests passed five runs in a row (table below).

**Milestone 1, the rules in the model.** A new module, `drive/content.rs`, holds them:

- `check_path` accepts a relative path with no `..`, `.` or empty segment.
- `Layout::allows` checks a path's validity first. `Free` then allows it. `Imposed` allows only `milestones/<MIL-NNNN>/…`, `fixes/<round>/…` and `findings/…`, each with at least one name below the folder. Its refusal names the three allowed folders.
- `EntryKind::of_bytes` says whether bytes are text: valid UTF-8 without a NUL byte.
- `DriveLimits` holds the size cap (2 MiB) and the file cap (200). Its `check` returns every issue of a list of entries, in entry order, then the totals. The issues are a symbolic link, something that is not a regular file, anything under `.git`, a NUL byte, invalid UTF-8, a file named like a secret, the size and the file count.
- `Drive::content_issues` joins the layout's issues and the limits'.
- `Drive::may_save` and `Drive::may_restore` add the human to the drive's writers and readers.

`Mission` gains `drive: Option<DriveId>`, its own drive. The field is not written when it is `None`, so a mission snapshot from before this mission reads back the same.

**Milestone 2, the content ref in the store.**

- `layout::content_ref` names the content ref, and `layout::named` recognizes it as `Named::Content(DriveId)`. No entity folder's prefix covers it, so `list` never sees it.
- `Store::save_drive` works under the store lock: `Writer::save_drive` for a caller that holds it. In order, it reads the drive, checks the role, and compares the content ref with `expected`. A ref that moved is refused with `DriveMoved`, which names the new head, before any object is written. Only then does it read the folder, apply the layout and the limits, write the tree and, unless the tree equals the head's, write one commit and move the ref by compare-and-swap.
- `Store::restore_drive` checks the role. It then checks the head's whole tree against the drive's rules before anything is written. The files go into a sibling folder that is then renamed into place, read-only when asked.
- `drive_head`, `drive_size`, `drive_history` (the saves, oldest first, with their messages) and `drive_changes` (what a folder adds, modifies or removes compared to a head) complete the API.
- `fetch` moves content refs forward only, like every ref. It keeps out a content ref that is not a commit. A content commit that cannot be restored is stored, and reported in a new `Fetched::contents`.
- `push` sends content refs, since its refspec already covers `refs/minifactory/`.
- `verify_contents` reports every ref under `drive-content/` that cannot be restored: a name the layout would not write, a symbolic ref, no commit, no drive, or a tree that breaks its drive's rules.

**Milestone 3, the commands.**

- `drive create` is a human gate.
- `drive save` reads the head the folder was restored at from `.minifactory/heads/<DRV>` and saves. It prints `DRV-0001 saved at <head>: N files, M bytes`, or `unchanged`.
- `drive restore` writes the latest save into the folder. A role that may read but not write gets it read-only.
- `drive status` lists what was added, modified and removed since the folder's head, and whether the ref has moved since.
- `list drives` and `show <DRV>` give each drive's head, file count and size. `list drives` also reports, among its strays, the content refs that `verify_contents` flags.
- `init` adds `/.minifactory/` to `info/exclude` in the common git directory, once, so every worktree shares it.

**Milestone 4, every mission has a drive.** `mission new` allocates a drive identifier, then writes the mission and `Drive::for_mission` in one ref transaction through `Store::create_mission_with_drive`. The mission names the drive in its `drive` field. `board` prints `drive DRV-NNNN` on its first line and `mission.drive` in JSON. `list missions` reports `no drive MIS-NNNN` for a mission created before, in text and under `without_drive`, and never fails on it.

**Milestone 5, boundaries and sync.** `milestone start`, `milestone done`, `review not-valid` and `fix done` save the mission's drive after their own write, when its folder exists in this working tree. A failed save adds one line to stderr through a new `Output::warn`. Stdout and the exit code stay what the command's own work made them. `sync` names a fix for a diverged content ref: `git update-ref <ref> <tracking ref>`, which takes the authority's content and drops the saves made here. It also prints the content refs it fetched that cannot be restored, in text and under `contents`.

## Checklist, line by line

Model tests are in `crates/minifactory-model/src/drive/content/tests.rs`, store tests in `crates/minifactory-store/tests/store/<file>.rs`, CLI tests in `crates/minifactory-cli/tests/cli/<file>.rs`.

| Line | Tests |
| --- | --- |
| The model refuses a path outside the imposed layout, naming the allowed ones; every limit has a test at its edge | model: `the_imposed_layout_refuses_every_other_path_naming_the_allowed_ones`, `exactly_two_mebibytes_is_allowed_and_one_byte_more_is_refused`, `two_hundred_files_are_allowed_and_one_more_is_refused`, `a_symbolic_link_is_refused_naming_it`, `a_nul_byte_or_invalid_utf8_is_refused_naming_the_file`, `a_file_named_like_a_secret_is_refused_naming_it`, `nothing_under_git_is_allowed`, `an_absolute_path_dot_dot_and_empty_segments_are_refused`. Store, through a real folder: `drives.rs` `a_save_at_the_size_cap_is_written_and_one_byte_over_is_refused`, `a_save_of_two_hundred_files_is_written_and_one_more_is_refused`, `a_save_is_refused_naming_every_file_outside_the_rules` (a link, a NUL byte, Latin-1, `.env`, `.git`, a path outside the layout) |
| A save writes one commit whose tree equals the folder; a restore reproduces it byte for byte; two saves of an unchanged folder write no second commit | `drives.rs` `a_save_writes_one_commit_whose_tree_equals_the_folder`, `a_restore_reproduces_the_folder_byte_for_byte`; `drive.rs` `a_save_writes_the_folder_and_a_restore_elsewhere_reproduces_it` |
| A stale `expected` is refused naming the new head and writes nothing; two writers racing through the binary never corrupt the ref | `drives.rs` `a_save_whose_expected_head_is_stale_is_refused_naming_the_new_head_and_writes_nothing` (refs and `git count-objects` unchanged); `drive.rs` `a_save_from_a_folder_restored_before_another_save_is_refused_naming_the_new_head`, `two_writers_racing_on_one_drive_never_corrupt_its_ref` (two worktrees, five rounds: one save wins, the other is refused, the ref has one commit whose tree is the winner's, `git fsck` passes) |
| A role outside `writers` cannot save, one outside `readers` cannot restore, one line naming the command and the role; the human does both; `drive create` refused to every agent role, with `MINIFACTORY_ROLE` | `drive.rs` `a_save_or_restore_by_a_role_the_drive_does_not_allow_is_refused_naming_it`, `drive_create_is_a_human_gate_refused_to_every_agent_role`; `drives.rs` `a_role_outside_writers_cannot_save_and_one_outside_readers_cannot_restore`; model `a_writer_or_the_human_may_save_and_a_reader_or_the_human_may_restore` |
| `list`, `read_board`, `fetch` and `verify` stay correct when a content ref is a non-text commit, a blob, a tree, a symbolic ref, or has no drive; `list drives` lists every drive | `contents.rs`: `bad_content_refs_stored_by_hand_stop_no_listing_or_board_and_are_reported`, `a_fetch_carries_good_content_and_sets_bad_content_aside`, `bad_content_pushed_by_a_clone_stops_none_of_its_reads_or_transport`, `a_local_content_ref_that_is_no_commit_does_not_stop_a_fetch`, `good_content_refs_are_neither_strays_nor_entities_of_any_folder`, `a_content_commit_under_any_entity_folder_is_a_stray_of_it` and `a_local_ref_that_is_no_commit_in_any_folder_does_not_stop_a_fetch` (NB-0022: every folder); `drive.rs` `list_drives_and_show_give_the_head_and_the_size` (a tree and a drive-less ref among the strays, both drives listed) |
| A restore never writes outside its destination (`..` or an absolute path in a hand-made tree) | `drives.rs` `a_restore_never_writes_outside_its_destination`: a `..` tree written with `git mktree`, an absolute name and a `../` name written as objects with gix, since git refuses them, and a link |
| `mission new` creates the mission drive in the same group, atomically; a failure leaves neither | `drives.rs` `a_mission_and_its_drive_are_created_in_one_transaction`, `a_mission_creation_that_fails_leaves_neither_the_mission_nor_its_drive`, `a_mission_is_created_only_with_the_drive_it_names`; `drive.rs` `mission_new_creates_the_mission_drive_with_the_mission`, `a_mission_new_that_fails_leaves_neither_the_mission_nor_its_drive` |
| A failed boundary save leaves the exit code and stdout unchanged | `boundary.rs` `a_failed_boundary_save_leaves_the_exit_code_and_stdout_unchanged`: two repositories run the same commands in text and JSON. One has a `.env` in its drive, so every save fails. Stdout and exit codes are equal, the failing one has exactly one stderr line naming the drive and the file, and both boards read the same. `the_coders_boundaries_save_the_mission_drive_when_its_folder_exists` checks which commands save |
| `sync` carries a drive's content to a second clone and the restored folders are equal; a diverged content ref is reported and left alone | `boundary.rs` `sync_carries_a_drive_to_a_second_clone_whose_restore_equals_it` (the end-to-end case of milestone 5), `a_diverged_content_ref_is_reported_by_sync_and_left_alone`, `sync_reports_content_that_cannot_be_restored`; store `contents.rs` `a_fetch_moves_content_forward_only_and_reports_a_diverged_ref` |
| `.minifactory/` is excluded after `init`, and `git status` stays clean after a restore | `drive.rs` `init_excludes_the_drives_folder_from_the_code_once` (once after two runs, shared by a worktree), `a_save_writes_the_folder_and_a_restore_elsewhere_reproduces_it` (status empty in three worktrees after restores); `boundary.rs` `sync_carries_…` |
| anyhow in the CLI, thiserror in the libraries; no unwrap, panic, unchecked index or `let _ =` outside tests; exhaustive matches; clippy | Clippy with the workspace lints. A grep of the added non-test lines finds no `unwrap`, `expect`, `panic!`, `let _ =`, `#[allow]` or literal index. Its two `_` arms match a `&str` and a slice pattern in `drive/content.rs`, not an enum of this project. Every new `StoreError` variant and `Named::Content` is listed in each exhaustive match of the CLI and the store. No dependency was added |

## Tests run against the code before the change

Most tests of this mission cover new behaviour, and they cannot compile on `main`, which has no drive API. Each tests commit compiles on its own and its new tests fail there. These passed at their tests commit, and why:

- `drives.rs` `a_save_or_restore_of_a_drive_that_does_not_exist_is_refused` passed at `781c926`, because the stub returned `Missing` for every call.
- `drive.rs` `a_mission_new_that_fails_leaves_neither_the_mission_nor_its_drive` failed at `cb471c0` only on its second half. Its first half (no mission ref, no drive ref after a locked creation) held before, since the old `mission new` made no drive.

One fix guards behaviour from before this mission. A local ref under any folder that points at a blob stopped every `fetch` with a git error: fetch walked it as a commit, then the board read reported a git failure instead of what the ref holds. A scratch copy of the entity case, run on `main` (`9ec1429`) in a worktree outside the repository with its own `CARGO_TARGET_DIR`, failed with `Git { context: "cannot read a commit", … was supposed to be of kind commit, but was kind blob }`. On this branch, `a_local_ref_that_is_no_commit_in_any_folder_does_not_stop_a_fetch` failed at its tests commit `09810ac` with the same error, after the fetch part of the fix and before the read part. It passes after `adbcc9f`.

`drives.rs` `a_restore_never_writes_outside_its_destination` was written after the code it covers, since milestone 2's tests had missed it. To show it guards something, I removed the content check from `Store::restore_drive` in the working tree. The test then failed: the restore of the `..` tree returned `Ok`. I then put the check back.

## Concurrency tests, in a row

The CLI's `race::` tests and `drive::two_writers_racing_on_one_drive_never_corrupt_its_ref` (6 tests), and the store's `lock::`, `writer::`, `drives::a_writer_saves_under_the_store_lock` and `sync::two_clones…` (8 tests), five times in a row:

| Run | CLI (6 tests) | Store (8 tests) |
| --- | --- | --- |
| 1 | ok, 10.20 s | ok, 51.07 s |
| 2 | ok, 10.36 s | ok, 46.72 s |
| 3 | ok, 10.20 s | ok, 52.29 s |
| 4 | ok, 10.22 s | ok, 52.17 s |
| 5 | ok, 10.21 s | ok, 50.64 s |

## Decisions where the mission left room

- **The head a folder was restored at** is kept in `.minifactory/heads/<DRV>`, beside the folder and not inside it, so a save never saves it. A folder written by hand, never restored, expects nothing. Its first save is accepted only while the content ref does not exist yet.
- **A restore refuses to drop changes never saved.** It compares the folder with the head it was restored at and names the changed files. This is not in the mission. Without it, a writer who restores to pick up another clone's save would silently lose its own work.
- **The reviewer's boundary save is skipped.** The mission drive's writers are the coder and the fixer, so a save at `review not-valid` run by the reviewer would always be refused. I skip it in silence when the actor may not write the drive, rather than print a refusal on every verdict. When the human runs `review not-valid`, it saves. **A human should say whether the reviewer is meant to write the mission drive**: DEC-0005 has the reviewer read it, and the mission asks for a save at that boundary.
- **A successful boundary save prints nothing**, so stdout is the same whether or not a drive was saved.
- **Read-only** means every file and folder of the restore has its write bits removed. Root writes through them, so the store test tries a write only where a probe shows permissions are enforced. The bits are always checked. DEC-0004 also speaks of mounting the folder read-only, which is not built.
- **What a tree keeps.** Every file is saved as a non-executable blob, and empty folders are not kept, since git does not keep them. So a restore reproduces the files byte for byte, not their modes.
- **The secret-name rule** is applied to the file name, case-insensitively, since `.ENV` is `.env` on a case-insensitive file system. `.git` is refused as any segment of a path, in any case. A `.git` folder is listed as one entry and never walked.
- **A round** in `fixes/<round>/` is a number from 1 to `MAX_FIX_ROUNDS`, written as it prints, so `01` is not a round.
- **A content ref on fetch.** A ref that is not a commit is kept out (`refused`). A commit that cannot be restored is stored and reported (`contents`), as a tampered entity ref is. Nothing about a commit says it is not a folder. A content ref at an entity's commit is therefore refused for the mission drive, by its layout, but reads as text files for a free drive.
- **The content hash leaves out `.minifactory/` at the root** of the working tree, so a coder's `implementation-done --files .` does not cover the drive's notes. A folder of that name elsewhere is hashed like any other. This changes `Store::content_hash`; `hash.rs` `the_drives_folder_at_the_root_is_not_hashed` covers it.
- **A ref at an object that is not a commit reads as corrupt**, not as a git failure, in the store's commit reader and in `fetch`. This was needed for the NB-0021 cases of this mission, and it applies to every folder.
- **`drive status` needs read access**, as a restore does, since it shows file names.
- **The new store errors** are `DriveRefused`, `DriveContent`, `DriveMoved` (distinct from `Conflict`, so the CLI's retries never retry a stale save) and `DriveFolder`.

## Not done, and why

- The watch daemon, the edit signals, removal by lifetime and the lease, as the mission says.
- **No `drive log` command.** `Store::drive_history` exists and is tested, and the mission's commands do not list one.
- **The mission's context names two files that do not exist**: `DEC-0004-drives-are-entities.md` and `DEC-0005-findings-and-the-notebook.md`. I read `DEC-0004-drives.md` and `DEC-0005-findings.md`, the only decisions with those numbers.
- **A mission created before this mission has no drive**, and nothing gives it one: `list` reports it, as the mission asks.
- **A content ref holding a symbolic ref on the authority** arrives as a direct ref holding its target's content, which is a good folder. It is fetched as such. Nothing in a content commit says which drive it was saved for.

## Commits that changed tests

- `167b5bf` (milestone 1 code): `cargo fmt` rewrapped lines of the new model tests. No assertion changed.
- `4128fb3` (milestone 2 code): the read-only restore test's write attempt runs only where permissions are enforced, since the tests run as root here. Its permission-bit assertions run everywhere. The new hash test uses `slice::from_ref` for clippy.
- `7d37a2d` (milestone 3 tests): `assert_eq!(…, true)` became `assert!` for clippy, before the commit was pushed.
- `0b324f8` (milestone 3 code): the invalid-value case of `drive_create_records_the_fields_given` replaces the option it tests instead of giving it twice. clap refused the doubled option before reading the value, so the test failed for the wrong reason.
- `drive/tests.rs` `no_library_source_names_the_notebook` scans the new `drive/content.rs` too.
