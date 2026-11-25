# Milestone 2 contract: comparing two sets of files

All tests are unit tests in `crates/minifactory-cli/src/diff.rs`, module `tests`.

| Requirement | Variants | Test |
| --- | --- | --- |
| changed files in path order, each added, removed or modified | one of each kind; input not in path order | `added_removed_and_modified_files_in_path_order_and_an_unchanged_one_absent`, `the_order_of_the_input_does_not_change_the_path_order` |
| unchanged files are absent | text, binary, both sides empty | `an_unchanged_file_is_absent` (passes on the stub: an empty result is the stub's; it guards absence once the code exists) |
| text when UTF-8, binary otherwise; a binary file has a change and no hunks | binary modified; text becoming binary; binary added; binary removed | `a_file_that_is_not_utf8_is_binary_with_no_hunk`, `an_added_or_removed_binary_file_has_no_hunk` |
| `similar`, three lines of context | context before and after a middle change | `three_lines_of_context_on_each_side` |
| header `@@ -<old start>,<old count> +<new start>,<new count> @@`, from 1 | first line, last line, middle, added, removed | all hunk tests assert the header |
| lines marked ` `, `-`, `+` | each mark | `a_change_on_the_first_line`, `a_change_on_the_last_line`, `three_lines_of_context_on_each_side` |
| added text file is one hunk of `+` | 10 lines, more than two hunks' gap | `an_added_file_is_one_hunk_of_added_lines` |
| removed text file is one hunk of `-` | 10 lines | `a_removed_file_is_one_hunk_of_removed_lines` |
| change on the first line; on the last line | both | `a_change_on_the_first_line`, `a_change_on_the_last_line` |
| seven unchanged lines apart: two hunks; five apart: one | 7 (split), 6 (edge, joined), 5 (joined) | `two_changes_seven_unchanged_lines_apart_give_two_hunks`, `two_changes_five_or_six_unchanged_lines_apart_give_one_hunk` |
| `\ No newline at end of file` after a last line without a break | on the removed side, the added side, both | `a_last_line_without_a_line_break_is_marked`, `a_file_whose_only_change_is_its_final_line_break_is_modified` |
| a file whose only change is its final line break is modified | break added; break removed | `a_file_whose_only_change_is_its_final_line_break_is_modified` |
| each file's line: `added`, `removed`, `modified <path>` or `binary <path> differs` | each | the tests above assert `text` |
| `similar` only new dependency, MIT or Apache-2.0, reason in `Cargo.toml` | licence, transitive crates | `cargo tree -p similar` (none), its `Cargo.toml` (Apache-2.0) |

Rulings:
- A count of 0 gives the line before as its start (`@@ -0,0 +1,3 @@` for an added file), as git prints it; the mission says "from 1", which holds for every hunk with lines on that side. If wrong: one line of `hunk_start`.
- Hunk headers always carry both counts, even 1, as the mission writes the form; git drops `,1`. If wrong: the header format string.
- A line's `text` drops its `\n` only; a `\r` before it stays, so a CRLF change is visible. If wrong: one `strip_suffix`.
- Text output of a binary file is the single line `binary <path> differs`, whatever its change, as the mission lists it among the four forms.
- `Line::no_newline` carries the marker in the data, so the JSON of milestone 3 can carry it too.
- The module is declared with `#[expect(dead_code)]` in `main.rs` until the command uses it: milestone 3 is blocked, and clippy denies warnings.
