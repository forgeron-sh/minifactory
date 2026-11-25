Complete: 15 of 15 checklist lines covered; format, lint and tests pass on `e2df66f`.

The work started 2026-11-25 at 13:15 UTC and finished at 13:37 UTC. At 13:21 it stopped on the blocker described below, and resumed at 13:29 once `df79703` widened `touches`.

## What was built

**Milestone 1.** `Store::drive_save_files(id, save, role)` is in `crates/minifactory-store/src/drive.rs`. It reads the drive and checks `may_restore` first, refusing with `DriveRefused { action: "read" }`. Save 0 returns no file. Any other number is read through `drive_history` and `checked_files`, as a restore reads a save, and the files come back sorted by path. A new variant, `StoreError::NoSuchSave { drive, save, saves }`, prints `<DRV> has no save <n>: it has <m> saves`. Its arm sits in each exhaustive `StoreError` match of the CLI: `failure.rs`, `drive.rs`, `init.rs` and `read.rs`.

**Milestone 2.** `crates/minifactory-cli/src/diff.rs` holds the pure functions. `compare` returns the changed files in path order, as `FileDiff` values: path, `Change`, `binary` and `Hunk`s of `Line`s. The hunks come from `similar` with three lines of context. `text` renders one file in git's unified form.

**Milestone 3.** `minifactory diff <DRV-ID> [--from N] [--to N]` is declared in `cli.rs` and runs `diff::run`. It first reads save 0 as the caller's role (`drive::role_of`). That checks the drive exists and the role may read it before any save is counted. It then reads both saves through `drive_save_files` and prints the result as text, or as one JSON value with `--json`. Errors map to one line through `Failure`, with an exhaustive match on `StoreError`.

## Checklist, line by line

Test files: S is `crates/minifactory-store/tests/store/diffs.rs`, U is the `tests` module of `crates/minifactory-cli/src/diff.rs`, and E is `crates/minifactory-cli/tests/cli/diff.rs`. Each new test was run on its tests commit before the code existed and failed there, with the exceptions noted below.

| Line | Tests | Variants covered | Evidence |
| --- | --- | --- | --- |
| `drive_save_files` returns the exact files and bytes, sorted, for save 0, 1 and the last | S `each_save_returns_exactly_its_files_and_bytes_sorted_by_path`, `files_come_sorted_by_path_whatever_the_order_of_the_tree` | save 0, 1, 2 (the last); a file added, modified and removed; a nested path; a tree whose git order could differ from path order | Fail on `5cc17ae` (the stub returns nothing); pass on `bd6dbf1` |
| Readers rule in the store and the binary | S `a_role_outside_the_readers_reads_nothing_and_a_reader_reads`, `on_a_drive_everyone_reads_every_role_reads`; E `an_agent_role_outside_the_readers_reads_nothing_and_the_human_and_a_reader_read`, `an_agent_role_outside_the_readers_is_refused_on_a_drive_never_saved`, `on_a_drive_everyone_reads_the_human_and_every_agent_role_read` | Readers only `reviewer`. Store: coder, author and fixer refused with `DriveRefused`, `action: "read"`, at saves 0 to 3; reviewer, human terminal and human MCP accepted. Binary: author, coder and fixer refused with exit 1 and one line, by default, at 0/0 and out of range, with nothing printed; reviewer and human accepted; coder refused on a never-saved drive too. Readers everyone: every role of `Role::ALL` in the store; human, author, coder, reviewer and fixer in the binary | Store tests fail on `5cc17ae`, end-to-end tests on `219124b`; all pass on `e2df66f` |
| Past the last refused, naming the drive and its saves; never saved prints the line and exits 0 | S `a_save_number_past_the_last_is_refused_naming_the_drive_and_its_saves`, `a_drive_never_saved_returns_nothing_for_save_zero_and_refuses_save_one`; E `a_save_number_past_the_last_is_refused_naming_the_drive_and_its_saves`, `a_drive_never_saved_says_so_and_exits_zero` | One past, two past and `usize::MAX` in the store; `--to 4`, `--from 4`, `--from 5 --to 1` and `--to 99` in the binary, as text and as JSON; never saved with no option, with 0/0 and with `--json`; `--to 1` on it is out of range (0 saves) | Fail on the stubs; pass |
| Defaults; `--to 1` gives 0 -> 1; `--from 3 --to 1` reversed | E `with_no_option_the_save_before_the_last_is_compared_with_the_last`, `from_zero_and_to_one_compare_with_the_empty_content`, `from_a_later_save_to_an_earlier_one_shows_the_changes_reversed` | Exact output for each; 3 -> 1 against 1 -> 3 | Fail on `219124b`; pass on `e2df66f` |
| Each changed file listed once, in path order, unchanged absent | U `added_removed_and_modified_files_in_path_order_and_an_unchanged_one_absent`, `the_order_of_the_input_does_not_change_the_path_order`, `an_unchanged_file_is_absent`; E the exact-output tests above | Added, removed, modified, binary; input out of order; an unchanged file (`keep.md`) absent end to end | `an_unchanged_file_is_absent` passed on the stub, as expected: the stub returns nothing. The others fail on `f96ad52` and pass |
| Hunks: context 3, headers from 1, 7 apart gives two hunks and 5 apart one, first and last line, added all `+`, removed all `-` | U `three_lines_of_context_on_each_side`, `two_changes_seven_unchanged_lines_apart_give_two_hunks`, `two_changes_five_or_six_unchanged_lines_apart_give_one_hunk`, `a_change_on_the_first_line`, `a_change_on_the_last_line`, `an_added_file_is_one_hunk_of_added_lines`, `a_removed_file_is_one_hunk_of_removed_lines` | Gaps of 7, 6 (the edge) and 5; 10-line added and removed files | Fail on `f96ad52`; pass |
| `\ No newline at end of file`; a change of the final line break only is a modification | U `a_last_line_without_a_line_break_is_marked`, `a_file_whose_only_change_is_its_final_line_break_is_modified`; E default pair and reversed pair | Marker on the removed side, the added side and both; a break added and a break removed | Fail on the stubs; pass |
| Non-UTF-8 file listed as `binary <path> differs`, no hunk, bytes never printed, in text and JSON | U `a_file_that_is_not_utf8_is_binary_with_no_hunk`, `an_added_or_removed_binary_file_has_no_hunk`; E `a_save_holding_a_file_that_is_not_utf8_is_refused_and_its_bytes_never_printed` | Unit: binary modified, text becoming binary, binary added, binary removed. End to end: a hand-built save holding a non-UTF-8 file, with text and `--json`, its bytes absent from stdout and stderr (see "Assumptions that turned out false") | Fail on the stubs; pass |
| Equal saves print `no change ...` and exit 0; unknown and malformed drive exit 1 with one line | E `two_equal_saves_print_no_change`, `an_unknown_drive_and_a_malformed_identifier_exit_one_with_one_line` | 2/2, 0/0 and 3/3 as text and JSON; `DRV-0009`, `DRV-x`, `MIS-0001` and an empty identifier | Fail on `219124b`; pass |
| Text and `--json` carry the same data; the JSON parses | E `text_and_json_carry_the_same_data` | Four pairs, including an equal pair. The JSON is rendered back to text and must equal the text output line for line. Fields of `from`/`to` (save 0 alone), of a file, a hunk and a line are checked | Fails on `219124b`; passes |
| Nothing written | S: `written()` (refs, object count, `git status --ignored`) before and after, in every store test, refusals included. E: `state_of` before and after every run, through the `diff` and `diff_as` helpers | Every form and every refusal | Pass |
| Preserved behaviour of `drive save`, `restore` and `status` | Existing `tests/store/drives.rs`, `tests/cli/drive.rs` | All | `cargo test --workspace` passes on `e2df66f`; no existing test changed |
| Only new dependency is `similar`, MIT or Apache-2.0, reason in `Cargo.toml` | `cargo tree -p similar -e normal`; its `Cargo.toml` | Licence; transitive crates | `similar` 2.7.0 is `license = "Apache-2.0"` and has no dependency with `default-features = false, features = ["text"]`. Its reason is the comment above it in `crates/minifactory-cli/Cargo.toml` |
| fmt, clippy and tests pass; the code rules hold | Commands below | Whole workspace | Pass on `e2df66f`. No unwrap, panic or unchecked index outside tests; every new match is exhaustive without `_` |
| The report maps each line to its evidence | This table | | |

## Commands on the final commit

On `e2df66f`:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0. The targets ran 47, 136, 174, 0, 121, 0, 1 and 2 tests: 481 in all, 0 failed |

The mission adds no concurrency test, so nothing in the `full` lane was rerun several times.

## Tests run against the code before the change

Each milestone has a tests commit that declares the new items empty, followed by its code commit:

| Milestone | Tests commit | Code commit | New tests |
| --- | --- | --- | --- |
| 1 | `5cc17ae` | `bd6dbf1` | 7 |
| 2 | `f96ad52` | `dd5564e` | 14 |
| 3 | `219124b` | `e2df66f` | 12 |

On each tests commit, every new test failed except `an_unchanged_file_is_absent`. That one asserts an empty result, which is exactly what the stub returns.

One end-to-end test passed on the stub at first: `on_a_drive_everyone_reads_the_human_and_every_agent_role_read`, because empty output equals empty output. I strengthened it before the tests commit by asserting the human's file lines, and it then failed on the stub.

No test guards a fix, so there was no run in a separate worktree.

## Commits that changed tests

None changed an existing test.

## Decisions where the mission left room

- **Widening of `touches` (`df79703`).** The coder stopped at 13:21: the new variant broke three exhaustive matches outside `touches`. Those were `crates/minifactory-cli/src/drive.rs:190`, `init.rs:61` and `read.rs:481`, all rustc E0004, found with a probe build. The orchestrator widened `touches` to those files, "for the arm of the new StoreError variant only", and the branch merged it in `c383aae`. Each of the three files changed by exactly one arm, joining the group that already gives its generic failure.
- **Variant `NoSuchSave`.** Its `is_about_content` is false, because it is about the request and not about what a ref holds. If that is wrong, one arm changes.
- **Readers before the save number.** The store checks the readers before the number, and `diff` reads save 0 before counting saves. A refused role learns nothing of the saves, not even that the drive was never saved. If that is wrong, two lines move.
- **Never saved with a save number.** A drive never saved prints `<DRV-ID> was never saved` only when no save above 0 is asked for. `--to 1` on it is out of range, as the store refuses save 1. If that is wrong, one condition changes.
- **Equal saves.** They print the first line, then `no change between save <from> and save <to>`, so the output still says which saves were compared. If that is wrong, one line goes.
- **Save messages.** They appear in the JSON only (`from`/`to` `message` and `at`), because the text's first line is the one the mission gives. If that is wrong, one format string changes.
- **`no_newline` in the JSON.** Each JSON line carries `no_newline` besides `kind` and `text`, so the JSON carries the marker the text prints. If that is wrong, one field goes.
- **Hunk numbering.** A side with 0 lines starts at the line before it (`@@ -0,0 +1,3 @@`), as git prints it. Headers always carry both counts, even 1, as the mission writes the form.
- **Line text.** A line's `text` drops its `\n` only; a `\r` stays.
- **Binary line.** A binary file prints only `binary <path> differs`, whatever its change. The JSON keeps the change.
- **`similar` 2.7.0, not 3.x.** It is the newest version compatible with `rust-version = 1.93`.

## Assumptions that turned out false

- The mission took `failure.rs` to be the only exhaustive `StoreError` match a new variant touches. Three more were in the CLI. `df79703` widened the mission to cover them.
- The mission asks for an end-to-end test of a non-UTF-8 file listed as binary. No such file can reach `compare` through the store: `drive save` refuses it, and `checked_files` refuses a save holding one (`ContentIssue::NotUtf8`, `crates/minifactory-model/src/drive/content.rs:185`). This is the mission's accepted risk: such a save is refused with restore's error. So the end-to-end test builds that save by hand with git and shows `diff` refuses it, naming the file, without printing its bytes, in text and in JSON. The `binary` listing is shown by the unit tests. It is reachable only once drives accept files that are not text.

## Not done, and why

Nothing.

## Notebook candidates

- The CLI has five exhaustive `StoreError` matches that turn variants into failures: `failure.rs`, `drive.rs` `save_failure`, `init.rs`, `read.rs` `board` and now `diff.rs` `failure`. Each new store error touches all of them. Future missions that add a variant should list them in `touches`. Seen at `13fd7c1`.
- `diff`'s `binary` branch cannot be reached while drives hold text only (DEC-0004). If drives ever accept binary files, an end-to-end test of that branch becomes possible. Seen at `e2df66f`.
