# MIS-0012 review

Reviewed head: `4856fad2abe64b1f3a3669fef72110ce0338be09` on `claude/mis-0012-drive-diff` (base `claude/charming-keller-nq6s5p`, pull request #27). The standard is `mission.md` at that head, with `touches` as widened in `df79703`. Lane `full`.

Review started 2026-11-25 14:27 UTC, finished 14:31 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands.

## Commands

At `4856fad`:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: 47, 136, 174, 0, 121, 0, 1 and 2 tests, 481 in all, 0 failed |

## Checklist

S is `crates/minifactory-store/tests/store/diffs.rs`, U the `tests` module of `crates/minifactory-cli/src/diff.rs`, E `crates/minifactory-cli/tests/cli/diff.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| `drive_save_files` returns exact files and bytes, sorted, for save 0, 1 and the last | S `each_save_returns_exactly_its_files_and_bytes_sorted_by_path`, `files_come_sorted_by_path_whatever_the_order_of_the_tree` | yes |
| Readers rule in the store and through the binary | S `a_role_outside_the_readers_reads_nothing_and_a_reader_reads`, `on_a_drive_everyone_reads_every_role_reads`; E `an_agent_role_outside_the_readers_reads_nothing_and_the_human_and_a_reader_read`, `an_agent_role_outside_the_readers_is_refused_on_a_drive_never_saved`, `on_a_drive_everyone_reads_the_human_and_every_agent_role_read` | yes |
| Past the last refused naming drive and count; never saved prints the line, exit 0 | S `a_save_number_past_the_last_is_refused_naming_the_drive_and_its_saves`, `a_drive_never_saved_returns_nothing_for_save_zero_and_refuses_save_one`; E `a_save_number_past_the_last_is_refused_naming_the_drive_and_its_saves`, `a_drive_never_saved_says_so_and_exits_zero` | yes |
| Defaults, `--to 1`, `--from 3 --to 1` reversed | E `with_no_option_the_save_before_the_last_is_compared_with_the_last`, `from_zero_and_to_one_compare_with_the_empty_content`, `from_a_later_save_to_an_earlier_one_shows_the_changes_reversed` | yes |
| Each changed file once, path order, unchanged absent | U `added_removed_and_modified_files_in_path_order_and_an_unchanged_one_absent`, `the_order_of_the_input_does_not_change_the_path_order`, `an_unchanged_file_is_absent`; E exact-output tests (`keep.md` absent) | yes |
| Hunks: context 3, headers from 1, 7 apart two hunks, 5 apart one, first and last line, added all `+`, removed all `-` | U `three_lines_of_context_on_each_side`, `two_changes_seven_unchanged_lines_apart_give_two_hunks`, `two_changes_five_or_six_unchanged_lines_apart_give_one_hunk`, `a_change_on_the_first_line`, `a_change_on_the_last_line`, `an_added_file_is_one_hunk_of_added_lines`, `a_removed_file_is_one_hunk_of_removed_lines` | yes |
| `\ No newline at end of file`; a change of the final line break only is modified | U `a_last_line_without_a_line_break_is_marked`, `a_file_whose_only_change_is_its_final_line_break_is_modified`; E default and reversed pairs | yes |
| Non-UTF-8 listed as `binary <path> differs`, no hunk, bytes never printed | U `a_file_that_is_not_utf8_is_binary_with_no_hunk`, `an_added_or_removed_binary_file_has_no_hunk`; E `a_save_holding_a_file_that_is_not_utf8_is_refused_and_its_bytes_never_printed` | yes, see note NB-0059: end to end such a save is refused by the content check (accepted risk), so the `binary` line itself is shown by unit tests only |
| Equal saves print `no change ...`, exit 0; unknown and malformed drive exit 1, one line | E `two_equal_saves_print_no_change`, `an_unknown_drive_and_a_malformed_identifier_exit_one_with_one_line` | yes (the `no change` line follows the `<DRV>: save a -> save b` line) |
| Text and `--json` carry the same data, JSON parses | E `text_and_json_carry_the_same_data` (JSON rendered back to text, compared line for line) | yes |
| Nothing written | S `written()` (refs, `count-objects`, `status --ignored`) around every call; E `diff_as` compares `state_of` around every run | yes |
| Preserved behaviour of save, restore, status | existing `tests/store/drives.rs`, `tests/cli/drive.rs`, unchanged in the diff, pass | yes |
| Only new dependency `similar`, MIT or Apache-2.0, reason in `Cargo.toml` | `Cargo.lock` adds `similar` 2.7.0 only; `default-features = false, features = ["text"]`, no transitive crate; reason comment present | yes |
| fmt, clippy, tests, code rules | commands above; new non-test code has no unwrap, panic, `let _ =` or unchecked index; `diff::failure` matches `StoreError` without catch-all (NB-0046) | yes |
| Report maps lines to evidence | `report.md` table | yes |

## What I tried to break

Through the binary (`target/debug/minifactory` at the reviewed head), on a drive read by `reviewer` only:

- Readers rule, normal use: `MINIFACTORY_ROLE=coder` is refused with exit 1 and one line, on a never-saved drive too, before any save count leaks. Holds.
- Readers rule, plausible misuse: `MINIFACTORY_ROLE` set to `Coder`, `CODER`, ` coder`, empty or `bogus` reads the drive as the human. Pre-existing (`Actor::from_marker` in `actor.rs`); `drive restore` behaves the same. Note NB-0058, not a block: not introduced by the mission and the fix is outside `touches`.
- Save numbers: `--to 18446744073709551615` gives `DRV-0001 has no save 18446744073709551615: it has 2 saves`, exit 1; `18446744073709551616` is refused by clap on one line. Holds.
- Hunks: a 20-line file changed at lines 1, 10 and 20 gives three hunks `@@ -1,4 +1,4 @@`, `@@ -7,7 +7,7 @@`, `@@ -17,4 +17,4 @@`, as git prints them; a file going from empty to one line gives `@@ -0,0 +1,1 @@`; a CRLF line keeps its `\r` in text and JSON; a file whose text is the line `\ No newline at end of file` prints as `-\ No newline at end of file`, distinct from the marker. Holds.

From a scratch crate depending on the crates by path, on the same repository:

- `drive_save_files` for every role of `Role::ALL` at saves 0, 1, 2, 3 and `usize::MAX`: author, coder and fixer get `DriveRefused` at every number, never `NoSuchSave` (15 calls); reviewer and both humans read or get `NoSuchSave` (15 calls). Holds.
- Four threads reading the latest save in a loop while ten `drive save` runs of the binary land: 86 reads, no error. Holds.

## Process checks

- Tests before code: `f96ad52` before `dd5564e` (milestone 2), `5cc17ae` before `bd6dbf1` (milestone 1), `219124b` before `e2df66f` (milestone 3).
- New tests on the code before the change, each in its own worktree and build directory under the scratchpad: at `5cc17ae` the 7 store tests fail; at `f96ad52` 13 of 14 unit tests fail, `an_unchanged_file_is_absent` passes on the stub that returns nothing (it can still fail on a code that lists unchanged files); at `219124b` the 12 end-to-end tests fail. Each tests commit compiles alone.
- Touches: every changed file is in `touches` or in the mission's folder. `cli/src/drive.rs`, `init.rs` and `read.rs` each change by the one `NoSuchSave` arm only, as the widening allows.
- No existing test changed; no assertion weakened.
- Dependency: `similar` only, with its reason.
- No concurrency test is added by the mission, so none was rerun five times.
- Bypass of the readers rule through a function the mission adds: none. `drive_save_files` checks `may_restore` before the save number, as `restore_drive` does. `drive_history` (pre-existing) takes no role; it exposes save messages and count, not content, and is out of this mission's scope.

## Notebook candidates

```markdown
+++
id = "NB-0058"
status = "open"
source = "MIS-0012 review 1, note 1"
file = "crates/minifactory-cli/src/actor.rs"
commit = "4856fad"
kind = "risk"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

A role marker that is not exactly an agent role name (`Coder`, `CODER`, ` coder`, empty, a typo) makes `Actor::from_marker` return the human, so an agent session launched with such a marker passes every readers rule and human gate: `MINIFACTORY_ROLE=Coder minifactory diff DRV-0001` and `drive restore DRV-0001` both read a drive whose readers are only `reviewer`, exit 0. Pre-existing, not introduced by MIS-0012, and `actor.rs` is outside its touches.

A later mission could refuse an unknown non-empty marker on one line instead of treating it as the human; small, but every command's role derivation goes through it.
```

```markdown
+++
id = "NB-0059"
status = "open"
source = "MIS-0012 review 1, note 2"
file = "crates/minifactory-cli/src/diff.rs"
commit = "4856fad"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The `binary <path> differs` branch of `diff` cannot be reached through the store: `drive save` refuses a non-UTF-8 file and `checked_files` refuses a save holding one (`ContentIssue::NotUtf8`). The checklist line asking for an end-to-end test of the binary listing is met only by unit tests plus an end-to-end test that the refused save never prints its bytes, under the mission's accepted risk on the content check.

If drives ever accept binary files (DEC-0004 would change), add the end-to-end test of the binary listing; one test.
```

```markdown
+++
id = "NB-0060"
status = "open"
source = "MIS-0012 review 1, note 3"
file = "crates/minifactory-cli/src/diff.rs"
commit = "4856fad"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`diff::run` walks the content ref's history three times (`drive_history`, then once inside each `drive_save_files` call) and checks the readers rule three times. Correct, and consistent under concurrent saves since saves are only appended, but linear work repeated for a long-lived drive.

A later mission could add a store call that returns both saves from one history walk; small.
```

## Notebook upkeep

- NB-0046 (catch-all bindings on `StoreError`): stays `open`. The new `diff::failure` match has no catch-all, but `other =>` remains in `cli/src/drive.rs:383` and `mission.rs:207`, and `Err(err) => Err(err)` in `store/src/drive.rs:675` and `:859`.
- NB-0043, NB-0044, NB-0045 (`store/src/drive.rs`), NB-0048 (`cli/src/drive.rs`), NB-0057 (`cli/src/main.rs`): untouched by this mission's changes; stay `open`.
- The coder's candidate on the five exhaustive `StoreError` matches overlaps NB-0046; record it as a comment there rather than a new note.
