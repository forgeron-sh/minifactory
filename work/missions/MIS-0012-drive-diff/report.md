Blocked: milestone 1's new `StoreError` variant; question: may this mission add one arm for the new variant to the exhaustive `StoreError` matches in `crates/minifactory-cli/src/drive.rs`, `init.rs` and `read.rs`, which are outside `touches`, or should the out-of-range save be reported through an existing variant instead?

Started 2026-11-25 13:15 UTC, finished 13:21 UTC (the time on the commits is the reference). Milestone 2 is complete. Milestones 1 and 3 are not started.

## Why it is blocked

Milestone 1 asks for "a new `StoreError` variant that names the drive and the number of saves (in `error.rs`, with its arm in the exhaustive match of `crates/minifactory-cli/src/failure.rs`, the only change allowed in that file)". `failure.rs` is not the only exhaustive match on `StoreError` in the binary. A probe in a throwaway worktree on `dd5564e` added the variant with its arms in `error.rs` and `failure.rs`, and `cargo check -p minifactory-cli` failed with E0004 (pattern not covered) at:

- `crates/minifactory-cli/src/drive.rs:190` (`save_failure`)
- `crates/minifactory-cli/src/init.rs:61`
- `crates/minifactory-cli/src/read.rs:481` (`board`)

None of these files is in `touches`. The mission's notes say, for NB-0046: "if another match outside `touches` stops compiling, stop and say so in the report". A catch-all or `#[non_exhaustive]` would break the `CLAUDE.md` rule on exhaustive matches. So the variant cannot be added as written. Milestone 3 reads saves through `drive_save_files`, so it waits too.

Two ways forward, for the human: widen `touches` to those three files (one arm each, joining the group that already gives the generic failure), or name an existing variant for the out-of-range case. The first keeps the mission as written. In both cases, milestone 1's contract (`notes/milestones/1/contract.md`) already lists the tests to write.

## What was built

Milestone 2. `crates/minifactory-cli/src/diff.rs` is a pure module. `compare(old, new)` takes the files of two saves as `(path, bytes)` and returns a `FileDiff` for each changed file, in path order: `path`, `change` (`Change::Added`, `Removed`, `Modified`), `binary`, and `hunks`. A file is text when both sides are UTF-8. Hunks come from `similar::TextDiff::from_lines` with three lines of context (`grouped_ops(3)`), each a `Hunk` with `old_start`, `old_lines`, `new_start`, `new_lines` and `lines`. Each `Line` has `kind` (`LineKind::Context`, `Removed`, `Added`), `text` and `no_newline`. `text(file)` renders the file's line (`added <path>`, `removed <path>`, `modified <path>` or `binary <path> differs`), then each hunk in the unified form, with `\ No newline at end of file` after a last line without a line break. Until the command uses it, `main.rs` declares the module with `#[expect(dead_code, reason = ...)]`.

## Checklist, line by line

| Line | Tests | Variants covered | Evidence |
| --- | --- | --- | --- |
| `drive_save_files` returns the files of a save | none | none | Blocked (milestone 1) |
| Readers rule in the store and the binary | none | none | Blocked (milestones 1 and 3) |
| Save numbers past the last, never saved | none | none | Blocked (milestones 1 and 3) |
| Defaults of `--from` and `--to` | none | none | Blocked (milestone 3) |
| Each changed file listed once, in path order; unchanged absent | `diff::tests::added_removed_and_modified_files_in_path_order_and_an_unchanged_one_absent`, `the_order_of_the_input_does_not_change_the_path_order`, `an_unchanged_file_is_absent` | added, removed, modified, binary; input out of order; unchanged text and binary; both empty | Unit part done. They fail on the stub of `f96ad52`, except `an_unchanged_file_is_absent` (the stub returns nothing). The end-to-end part is blocked. |
| Hunks: context 3, headers from 1, 7 apart two hunks, 5 apart one, first and last line, added all `+`, removed all `-` | `three_lines_of_context_on_each_side`, `two_changes_seven_unchanged_lines_apart_give_two_hunks`, `two_changes_five_or_six_unchanged_lines_apart_give_one_hunk`, `a_change_on_the_first_line`, `a_change_on_the_last_line`, `an_added_file_is_one_hunk_of_added_lines`, `a_removed_file_is_one_hunk_of_removed_lines` | gaps 7, 6 (edge) and 5; 10-line added and removed files (longer than a hunk gap) | All fail on `f96ad52` and pass on `dd5564e` |
| `\ No newline at end of file`; final line break only change is modified | `a_last_line_without_a_line_break_is_marked`, `a_file_whose_only_change_is_its_final_line_break_is_modified` | marker on the removed side, the added side and both; break added and break removed | Fail on `f96ad52`, pass on `dd5564e` |
| Non-UTF-8 is `binary <path> differs`, no hunk, never printed | `a_file_that_is_not_utf8_is_binary_with_no_hunk`, `an_added_or_removed_binary_file_has_no_hunk` | binary modified, text becoming binary, binary added, binary removed; text output is exactly the one line | Unit part done. They fail on `f96ad52`. The end-to-end part and JSON are blocked. |
| Two equal saves; unknown and malformed drive | none | none | Blocked (milestone 3) |
| Text and `--json` carry the same data | none | none | Blocked (milestone 3) |
| Nothing written by `diff` and `drive_save_files` | none | none | Blocked (milestones 1 and 3) |
| Preserved behaviour of `drive save`, `restore`, `status` | the existing suite | all | `cargo test --workspace` passes on `dd5564e`. No existing test changed. |
| Only new dependency is `similar`, MIT or Apache-2.0, reason in `Cargo.toml` | `cargo tree -p similar -e normal` | its licence; transitive crates | `similar` 2.7.0. Its `Cargo.toml` says `license = "Apache-2.0"`. With `default-features = false, features = ["text"]` it has no dependency. The reason is the comment above it in `crates/minifactory-cli/Cargo.toml`. |
| fmt, clippy, tests pass; code rules hold | commands below | whole workspace | Pass on `dd5564e` |
| Report maps each line to evidence | this table | | |

## Commands on the final commit

On `dd5564e`:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: 47, 124, 174, 0, 114, 0, 1 and 2 tests per target, 462 in all, 0 failed |
| `cargo test -p minifactory-cli --bin minifactory diff::` | 14 passed |

The mission is in the `full` lane, but it adds no concurrency test, so nothing was rerun several times.

## Tests run against the code before the change

The tests commit is `f96ad52`. It declares `compare` and `text` returning empty vectors. 13 of the 14 new tests fail there. `an_unchanged_file_is_absent` passes there, because an empty result is what it asserts. It guards against listing unchanged files once the code exists. No test guards a fix, so no old-code worktree run was needed.

## Commits that changed tests

None. No existing test was edited.

## Decisions where the mission left room

- **Start of an empty side.** When a side of a hunk has 0 lines, its start is the line before (`@@ -0,0 +1,3 @@` for an added file), as git prints it. Every hunk with lines on a side starts from 1, as the mission says. If this is wrong, one line of `start` changes.
- **Counts in headers.** Both counts are always printed, even 1 (`@@ -1,1 +1,1 @@`), as the mission writes the form. git leaves out `,1`. If this is wrong, the format string in `text` changes.
- **Line text.** A line's `text` drops its `\n` only. A `\r` stays, so a CRLF change stays visible. If this is wrong, one `strip_suffix` changes.
- **Binary line.** A binary file prints the single line `binary <path> differs`, whatever its change, because the mission lists that as one of the four forms. `change` keeps added, removed or modified for the JSON.
- **The no-newline marker in the data.** `Line::no_newline` carries the marker, so the JSON of milestone 3 can carry it too.
- **`similar` 2.7.0, not 3.x.** Cargo picked the newest version compatible with `rust-version = 1.93`.
- **The unused module.** `mod diff` has `#[expect(dead_code, reason = ...)]` because the command that uses it is blocked and clippy denies warnings. Milestone 3 removes it.

## Assumptions that turned out false

The mission assumes `failure.rs` holds the only exhaustive `StoreError` match that a new variant affects. Three more are in the binary, listed above.

## Not done, and why

- Milestones 1 and 3, because of the block above.
- Checklist lines 1 to 4 and 9 to 11, and the end-to-end and JSON parts of lines 5 and 8, which depend on those milestones.

## Notebook candidates

- The binary has four exhaustive `StoreError` matches that map variants to failures (`failure.rs`, `drive.rs:190`, `init.rs:61`, `read.rs:481`). Every new store error then touches four files, which missions so far do not list. A future author should either list them in `touches` whenever a variant is added, or a decision should settle where a variant's mapping lives. Seen at commit `13fd7c1`.
