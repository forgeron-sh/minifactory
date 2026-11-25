# Milestone 3 contract: the `diff` command

Tests in `crates/minifactory-cli/tests/cli/diff.rs`, through the compiled binary. Each run goes through `diff`/`diff_as`, which compare `state_of` before and after: every form, refusals included, is checked for writing nothing.

| Requirement | Variants | Test |
| --- | --- | --- |
| no option: save before the last against the last; exact text | three saves | `with_no_option_the_save_before_the_last_is_compared_with_the_last` |
| `--from 0`; `--to 1` with no `--from` gives 0 -> 1 | both | `from_zero_and_to_one_compare_with_the_empty_content` |
| `--from` greater than `--to` accepted, changes reversed | 3 -> 1 against 1 -> 3 | `from_a_later_save_to_an_earlier_one_shows_the_changes_reversed` |
| equal saves print `no change between save <from> and save <to>`, exit 0 | 2/2, 0/0, 3/3; text and JSON | `two_equal_saves_print_no_change` |
| out of range exits 1 with one line naming the drive and the number of saves | `--to 4`, `--from 4`, `--from 5 --to 1`, `--to 99`; text and JSON | `a_save_number_past_the_last_is_refused_naming_the_drive_and_its_saves` |
| never saved prints `<DRV-ID> was never saved`, exit 0 | no option, `--from 0 --to 0`, JSON; `--to 1` is out of range (0 saves) | `a_drive_never_saved_says_so_and_exits_zero` |
| unknown or malformed drive exit 1, one line | `DRV-0009`, `DRV-x`, `MIS-0001`, empty | `an_unknown_drive_and_a_malformed_identifier_exit_one_with_one_line` |
| readers only reviewer: agent roles outside refused (exit 1, one line), reviewer and human accepted | author, coder, fixer, each with default, 0/0 and an out-of-range number; nothing of the content printed | `an_agent_role_outside_the_readers_reads_nothing_and_the_human_and_a_reader_read`, `an_agent_role_outside_the_readers_is_refused_on_a_drive_never_saved` |
| readers everyone: human and every agent role accepted | human, author, coder, reviewer, fixer | `on_a_drive_everyone_reads_the_human_and_every_agent_role_read` |
| role is the caller's, as `role_of` derives it | `MINIFACTORY_ROLE` set and unset | the two readers tests |
| text and JSON carry the same data; JSON parses; its fields | four pairs; `drive`, `from`/`to` (`save`, `at`, `message`; save 0 alone), `files`, hunks, lines | `text_and_json_carry_the_same_data` |
| binary never printed, in text and JSON | a hand-built save holding a non-UTF-8 file, text and `--json`; restore refuses the same save | `a_save_holding_a_file_that_is_not_utf8_is_refused_and_its_bytes_never_printed` |
| `state_of` unchanged after every form | every run of the file | `diff`/`diff_as` helpers |

Rulings:
- Equal saves print the first line, then the no-change line. The mission names the line to print; the first line still says which saves were compared. If wrong: drop one line.
- A drive never saved prints `<DRV-ID> was never saved` when no save above 0 is asked for; `--to 1` on it is out of range like any other number past the last, as the store refuses save 1 (milestone 1). If wrong: one condition.
- The messages of the two saves are in the JSON only: the text's first line is the one the mission gives. If wrong: one format string.
- Each JSON line carries `no_newline` besides `kind` and `text`, so the JSON carries the marker the text prints (checklist line on text and JSON carrying the same data). If wrong: one field.
- `drive save` refuses a file that is not UTF-8, and `drive_save_files` refuses a save holding one (`checked_files`), so the binary branch of milestone 2 cannot be reached through the binary. The end-to-end test shows such a save is refused with restore's error and its bytes are never printed (accepted risk of the mission).
