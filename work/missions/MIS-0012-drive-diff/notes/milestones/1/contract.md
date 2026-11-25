# Milestone 1 contract: the files of one save

Blocked first on a new `StoreError` variant breaking three exhaustive matches outside `touches`; unblocked by df79703, which adds `crates/minifactory-cli/src/drive.rs`, `init.rs` and `read.rs` to `touches` for that arm only.

Tests in `crates/minifactory-store/tests/store/diffs.rs`.

| Requirement | Variants | Test |
| --- | --- | --- |
| every file of save `save` with its bytes, sorted by path | save 0, save 1, last save (2); added, modified, removed between them; a nested path | `each_save_returns_exactly_its_files_and_bytes_sorted_by_path` |
| sorted by path | a tree whose git order could differ (`a.md`, `a/x.md`, `a0.md`) | `files_come_sorted_by_path_whatever_the_order_of_the_tree` |
| save 0 is the empty content | saved drive; never-saved drive | the two tests above and `a_drive_never_saved_returns_nothing_for_save_zero_and_refuses_save_one` |
| `may_restore` refusal gets `DriveRefused` with `action: "read"`, checked first | readers only `reviewer`: coder, author, fixer refused at saves 0, 1, 2 and 3 (past the last); reviewer, human terminal and human MCP accepted | `a_role_outside_the_readers_reads_nothing_and_a_reader_reads` |
| readers everyone | every role of `Role::ALL` | `on_a_drive_everyone_reads_every_role_reads` |
| past the last: new variant naming the drive and the number of saves | one past (3), two past, `usize::MAX`; save 1 of a never-saved drive (0 saves); one line | `a_save_number_past_the_last_is_refused_naming_the_drive_and_its_saves`, `a_drive_never_saved_...` |
| unknown drive gets the error `restore_drive` gives | saves 0 and 1; same variant and same message as restore | `a_drive_that_does_not_exist_gets_the_error_of_a_restore` |
| the content check is `checked_files` | reuse | by construction (the code calls it) |
| nothing is written | refs, object count, `git status --ignored`, before and after, in every test above, refusals included | `written` in each test |
| new variant's arm in each exhaustive CLI match | `failure.rs`, `drive.rs`, `init.rs`, `read.rs` | compile; no catch-all |

Rulings:
- Variant `StoreError::NoSuchSave { drive, save, saves }`, message `<DRV> has no save <n>: it has <m> saves`. `is_about_content` is false: it is about the request, not what a ref holds. In the CLI it joins each match's generic group. If wrong: one arm each.
- The readers check comes before the save number, so a refused role learns nothing about how many saves exist. If wrong: reorder two lines.
