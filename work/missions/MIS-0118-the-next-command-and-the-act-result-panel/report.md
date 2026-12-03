# MIS-0118 report

Complete: 11 of 11 checklist lines covered; format, lint and tests pass on bf4ad7e (the full record is `notes/checks.md`). One file outside `touches` changed, a test, for a reason the mission's own notes allow (see "Commits that changed tests"); the reviewer must judge it.

## What was built

1. `status::next_command(found, orphans, id)` is the one source of a record's next command: `Waiting::command` for a gathered item, `minifactory run <MIS-ID>` for an orphan, none otherwise. `waiting_output` calls it for the orphans, `Snapshot::next_command` calls it for the view, and the orphan line of `view/model.rs` uses it.
2. The Inbox draws two lines a record (`→ <command>` under the title, dimmed; scrolling by record). The selected board card shows it in place of its last line, the selected list row in place of its pills (cut with `…` where the title keeps 20 columns). `draw_props` ends the properties card with `next <command>` wrapped on spaces. `keys_of` adds `next <command>` after the act keys through `App::next_command` (ticket on top, else the selected record of the content, Home included); `put_hints` leaves it out whole when it does not fit and the screen keys give way to it. `App::keys()` is unchanged.
3. `sync::unsent_in(output, store)`; `sync::unsent` opens the store and calls it. `Act::run` passes its command's output through it on the store it ran on. `App.panel` (`Panel { title, lines }`) is set by `show_panel` in the event loop from `act::result_lines` (plain lines, then `warning: <line>`, or the one error line) and is cleared at the next key by `press`. `draw_panel` draws it above the key line (inside the card when a ticket is open), wrapping on spaces and ending with `+N more` when too tall. `result_line` is gone.

## Checklist

| Line | Tests (`crates/minifactory-cli/src/view/`) | Variants | Evidence |
|---|---|---|---|
| 1. nine records equal status's `next`, eight have none | `next_tests::the_views_next_command_of_each_record_is_the_next_line_of_status`, `a_record_outside_the_next_set_has_no_next_command` | the nine kinds, held with recorded next, orphan; the eight, plus an unknown id | first fails before the change (tests commit ffd320d); the second passes on the stub by design (preserved behaviour) |
| 2. one source of the orphan command, outputs unchanged | `git grep` and `tests/cli/status.rs` | | one hit, `status.rs:95`; `tests/` has no diff, 1050 cli tests pass |
| 3. Inbox row's second line | `next_tests::each_inbox_row_has_its_next_command_on_the_line_under_its_title`, `the_inbox_still_moves_one_record_at_a_time_with_two_lines_a_row` | nine kinds, column under the title, one record a move | first fails before the change; second is preserved behaviour |
| 4. selected card or row | `next_tests::the_selected_card_of_the_board_...`, `the_selected_row_of_each_list_...` | board (draft, problem, held, orphan), list of Missions, Decisions, Questions (blocking and not), Initiatives, Notes; ready mission, accepted decision, answered question, active initiative, acknowledged alert show none; the card has its last line back when not selected | fail before the change |
| 5. ticket property | `next_tests::the_ticket_of_each_record_in_the_next_set_...`, `a_ticket_of_a_ready_mission_and_of_a_session_has_no_next_property` | draft, problem, held, orphan, proposed, question, initiative, alert at 28 columns; ready mission and session none | first fails before the change; second preserved |
| 6. key line | `next_tests::the_key_line_shows_the_next_command_of_the_selected_record_after_the_act_keys`, `..._names_the_ticket_record_when_the_selection_is_another_record`, `read_only_still_shows_...`, `..._shows_none_for_a_record_outside_the_next_set`, `a_long_command_is_whole_at_200_columns_and_left_off_the_key_line_when_it_does_not_fit` | nine kinds on Inbox, Home, ticket over another selection (made by a refresh), read-only, outside the set, 200 and 100 columns | fail before the change except the "none" one (preserved) |
| 7. panel after `y` | `act_tests::accepting_with_an_authority_...`, `accepting_without_an_authority_...`, `a_refused_act_shows_its_error_as_one_line`, `the_next_key_removes_the_panel_...`, `a_line_wider_than_the_panel_wraps_...`, `a_panel_taller_than_the_content_...`, `the_panel_lists_the_warnings_...` | four lines in order, two lines, agent refused (one line, same text as the error), next key (`4`, `n`), wrap at 100 columns, overflow, warnings | six fail on the code of milestone 2 (checks.md) |
| 8. `Act::run` ends with the unsent lines | `act_tests::each_act_ends_with_the_unsent_line_and_the_next_command_on_a_store_with_an_authority` | seven acts, with and without an authority, the output with an authority equals the output without plus the two lines | fails before the change |
| 9. preserved behaviour | the existing view tests; `git diff --stat` | | all pass; one file outside `touches` (below) |
| 10. fmt, clippy, tests | `notes/checks.md` | | exit 0, 0 failed |
| 11. report maps each line | this table | | |

## Commands on the final commit

`cargo fmt --check` 0; `cargo clippy --workspace --all-targets -- -D warnings` 0; `cargo test --workspace --no-fail-fast -- --test-threads=2` 0 (766 unit, 1050 cli, 724 model, 425 store, 4 doc; 1 ignored as before).

## Tests run against the code before the change

Milestone 3: the five source files put back to milestone 2, 8 of 23 selected tests fail (listed in `notes/checks.md`). Milestones 1 and 2 were run on the stub and on the unchanged drawing; the tests that pass there by design are `a_record_outside_the_next_set_has_no_next_command`, `the_inbox_still_moves_one_record_at_a_time...`, `a_ticket_of_a_ready_mission_and_of_a_session_has_no_next_property` and `the_key_line_shows_none_for_a_record_outside_the_next_set`, all guards of preserved behaviour.

## Commits that changed tests

- `shell_tests::the_key_line_has_the_prototypes_order...` second assertion (assertion, as the mission's notes say): `a answer   next minifactory answer QST-0001 <text>   1-9 pages   , settings   Tab sidebar   ↑↓←→ move   q quit`; the keys that no longer fit at 140 columns are `⏎ open` and `? help`. The first assertion is unchanged.
- `shell_tests::the_mission_acts_work_...` (assertion at the old line 603): the result is the first line of the panel titled with the act's command. The confirmation assertion is unchanged.
- `ticket_tests::acts_from_a_ticket_write_what_the_pages_write`: compares the panel's rows (times left out as `last_row` did) instead of the last rows; `last_row` calls the new `without_time`. The confirmation comparison is unchanged.
- `selector_tests` (two assertions): the last row is the confirmation `... [y] run`, which is stronger than `contains` on the whole screen.
- `act_tests::the_result_line_is_the_first_line...` renamed `the_panel_holds_the_first_line...`; no assertion changed.
- `ledger_draw_tests::an_act_key_binds_only_the_record_it_names_on_each_ledger_page` (not named in the mission, and the file is not in `touches`): after a key that is not `a` on an open question it asserted `!screen.contains("answer QST")`; the selected row and the key line now say `answer QST-0004`, so it asserts `!screen.contains("Enter submits")` (no input line is open), which is the intent of the line. The notes' "mechanical check" allows a test that fails only because of the key line or the Inbox row; `touches` and `git diff --stat` did not foresee this file. Revert it and the test fails on the new, specified text.

No other existing test changed.

## Decisions where the mission left room

- The key line's `next` is a `("next", command)` hint after the act keys: `put_hints` already drops a hint that does not fit and keeps the way out. A later, shorter screen key can still show after a skipped long `next`; cost if wrong: one extra hint on a narrow screen.
- The panel is inside the card, above its key line, when a ticket is open, and over the content otherwise; it needs at least 12 columns and leaves the page's title rows.
- On a list row the command replaces the pills and is cut with `…` where the title keeps 20 columns (the mission's accepted risk); the `+N more` of the Inbox moved to the last line of the room.
- The fixture of an authority adds the remote, opens the store again, sets the authority and opens it again, since `Store` reads its config when opened.

## Assumptions that turned out false

None. The line numbers the mission names moved with MIS-0116 and MIS-0117; the code was followed as it is.

## Not done, and why

Nothing of the mission. The `+N more` of the Inbox is untested (unchanged behaviour).

## Notebook candidates

- `draw_inbox` puts `+N more` over the row text at column 4 (`view/draw.rs`, `draw_inbox`), as before the change; at three digits it would reach the title column.
