# MIS-0102 report

Complete: 15 of 15 checklist lines covered; format, lint and tests pass on the commit that carries this report (`git log -1` of the branch `mis-0102-coder-local`). One file outside the touches was edited, see "Outside the touches".

## What was built

**Milestone 1.** `view/ticket.rs` holds the data of a ticket (`Kind`, `Ticket`, `Body`, the tabs of each kind) and `view/ticket_draw.rs` draws it: `card_of` (4 columns and 1 row in, 1 and 0 below 100 columns), the breadcrumb, a rule, the title with its state glyph, the tab strip, a properties card (`draw_props`, its text column at the widest glyph of its rows) and the key line inside the card. `fade` repaints every cell outside the card in the faint colour (`Pal::backdrop`). `App.detail` is replaced by `App.tickets`, a stack: Enter pushes, Esc pops, Tab and Shift-Tab (`Action::BackTab`) change tab. The old detail screen, its list of commands and `split_log` are gone; `model::detail` stays as the text of a record that has no ticket (a milestone, a fix item), so every Inbox row opens something.

**Milestone 2.** The mission ticket has Overview (body, milestones under "Done when" with boxes, fix items under "Fix round N" or "Merge round N"), Activity (`read::events_in`, the events `log` reads, newest first), Sessions (a board of the four columns, Enter opens the session's ticket over it), Live (the end of the live session's log, read again with every reading through `logs::shown`, which reads the file and then the log kept in the store, as `logs` does) and Drive. The session ticket is its log. The initiative ticket has its goal and bar, and its missions as rows. On a mission's ticket `a` answers its oldest open question (`App::oldest_open_question`).

**Milestone 3.** The drive ticket has Files (`ticket::tree`, folders first and closed; `Ticket::enter`, `left`, `right`) and History (newest first, commit, role, moment, message), read from the commits with `drive_read`: no folder is made. The mission's Drive tab is the same browser on its own drive. Decision, question (text, proposals, answer or the answer line, with what is typed in it) and note tickets (`read::note_view_in`: body, links, properties of the type) show their text; a note's link opens the ticket of what it names.

**Milestone 4.** The `view` row of `docs/getting-started.md` names tickets, their tabs, Tab and Shift-Tab.

## Checklist

| Line | Tests (`view/ticket_tests.rs`, `view/ticket_draw_tests.rs`) | Variants | Evidence |
| --- | --- | --- | --- |
| Enter on a row of each of the seven kinds opens its ticket, title and glyph on the first lines | `enter_opens_the_ticket_of_each_kind_with_its_glyph_and_title_on_the_first_lines`, `an_inbox_row_that_is_no_listed_kind_opens_a_ticket_too`, `every_kind_of_ticket_draws_its_title_and_its_tabs_at_80_by_24` | mission (ready, draft), session (running, ended), drive, decision, question (open, answered), initiative (active, draft), notes (debt, alert), a draft initiative from Inbox; 170x40 and 80x24 | pass |
| Frame at column 4 row 1 at 170x40, column 1 row 0 at 80x24 | `the_card_is_inset_by_four_and_one_above_100_columns_and_by_one_and_zero_below` | 170x40, 100x30, 99x30, 80x24, both corners | pass |
| Outside the card only the faint colour | `outside_the_card_only_the_faint_colour_is_used` | every cell outside the card at 170x40 and 80x24: fg, bg and modifiers; at 170x40 the page is there (more than 10 non-blank cells) | pass |
| Tab and Shift-Tab wrap on a mission ticket | `tab_and_shift_tab_wrap_on_a_mission_ticket`, `the_current_tab_is_the_one_highlighted` | six presses each way | pass (on milestone 1's frame, before milestone 2's code) |
| Activity lists the events `log` prints, newest first | `the_activity_tab_lists_the_events_of_log_newest_first` | compares each `event <id> <name> <time> <head> <actor>` of `minifactory log MIS-ID` with the screen, in reverse; three missions (in review, ready with a live session and two questions, in problem with three fix rounds) | pass |
| Enter on a session opens its ticket, Esc to the mission, Esc to the page | `enter_on_a_session_of_the_sessions_tab_opens_its_ticket_and_esc_goes_back_twice`, `a_mission_without_a_session_says_so_in_its_sessions_tab` | two sessions (Down selects the second); the mission ticket keeps its tab | pass |
| Live shows lines appended after the ticket opened | `the_live_tab_follows_the_log_of_a_running_session`, `the_live_tab_says_so_when_no_session_runs` | appended between two refreshes, order kept; done and draft missions | pass |
| Drive `a/b/c.txt` and `d.txt`: `a` closed first, Enter shows `b`, Enter on `c.txt` its text, Esc the tree | `the_checklists_drive_with_a_b_c_and_d_shows_a_closed_first_then_b_then_the_text_of_c`, `the_drive_tree_shows_folders_first_closed_and_opens_with_enter_then_a_file_with_enter_and_esc_goes_back`, `the_mission_drive_tab_browses_the_drive_and_esc_goes_from_a_file_to_the_tree_then_the_page`, `a_long_file_of_a_drive_scrolls` | folders first even with `0.txt`; Left and Right; Esc from a file, then from the ticket; the mission's own drive | pass |
| A cleaned drive says it is cleaned, History lists its saves | `a_cleaned_drive_says_it_was_cleaned_and_its_history_still_lists_its_saves`, `a_drive_cleaned_with_drive_clean_says_so_and_has_no_save_left_to_list`, `an_empty_drive_and_a_drive_never_saved_say_so` | content ref still there (cleaned by another clone, not yet synced); `drive clean` (no save left, which the ticket says); never saved; saved empty | pass; see "Assumptions that turned out false" |
| Two open questions: `a` answers the older | `a_on_a_mission_ticket_answers_its_oldest_open_question`, `a_on_a_mission_ticket_with_no_open_question_does_nothing`, `a_mission_with_sessions_a_fix_round_and_an_open_question_shows_each_of_its_five_tabs` | older with the higher identifier; asked together (lower id); none open (draft, done) | pass |
| `v` on a draft mission's ticket and `a` on an open question's: confirmation lines and the same records | `acts_from_a_ticket_write_what_the_pages_write` | all eight acts (answer, ready, accept, reject, release, done, abandoned, hold), page against ticket on twin stores: confirmation line, result line (time left out), records | pass (on milestone 1's code) |
| `--read-only`: `a v x u d h` write nothing from any ticket | `read_only_binds_no_act_key_on_any_ticket` | 12 rows over the seven kinds; control: the same keys start the right acts when not read-only; refs unchanged | pass |
| `log`, `logs`, `drive` print unchanged | their existing tests (`read::tests`, `logs::tests`, `tests/cli`) | only extractions: `read::events_in`, `logs::shown` are new functions | see commands |
| fmt, clippy, test | below | | below |
| This report maps each line | this table | | |

Other tests: `the_overview_reads_the_store_of_the_snapshot_and_not_the_process_directory`, the overview and snapshot tests of `view::tests` and `overview::screen_tests` (the ticket reads the repository of the snapshot, not the directory the process is in), `the_ticket_of_a_drive_reads_its_last_save_and_writes_nothing_nor_restores_it` (the stop condition: no write, no folder), `the_overview_shows_the_body_the_milestones_with_their_boxes_and_the_fix_items_under_their_round`, `a_mission_ticket_has_its_eight_properties_in_order_and_none_where_a_value_is_absent`, `the_properties_text_column_is_aligned_on_the_widest_glyph`, `an_initiative_ticket_has_its_overview_and_its_missions`, `a_session_ticket_shows_its_log_and_its_facts` (log from the file, from the store, no log), `the_history_tab_lists_each_save_with_its_commit_the_role_its_moment_and_its_message`, `a_decision_ticket_shows_its_text_and_the_acts_of_a_proposed_one`, the two question tests, `a_note_ticket_shows_its_title_body_and_type_properties_for_each_of_the_six_types`, `a_link_of_a_note_opens_the_ticket_of_the_record_it_names`.

## Commands on the final commit

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 588 (binary) + 928 (cli, 1 ignored) + 677 (model) + 401 (store) + 1 + 2 passed. One test of the cli binary, `checks::an_interrupt_just_after_a_check_ends_prints_the_summary_and_exits_130`, failed once while the machine ran other builds (a timing test of `minifactory checks`, outside the view) and passed alone, in 1.76 s: 929 in all. The model and store tests were run in a second command, since the first stopped at that failure.

## Tests run against the code before the change

None: no fix is behind them. Tests that pass before the code of their milestone and why: milestone 2, `tab_and_shift_tab_wrap_on_a_mission_ticket`, `the_current_tab_is_the_one_highlighted`, `a_mission_ticket_has_its_eight_properties_*` and `acts_from_a_ticket_write_what_the_pages_write` (milestone 1's frame already carries tabs, properties and the acts of a record); milestone 3, `the_ticket_of_a_drive_reads_its_last_save_and_writes_nothing_nor_restores_it` (nothing reads yet; it guards the mission's stop condition).

## Commits that changed tests

Commit `MIS-0102 milestone 1: the ticket's frame` (`App.detail` became `App.tickets`; the commit message lists them): the tests below keep one assertion per state and lose only what the detail screen showed and a ticket does not.
- `view::tests::the_screen_opens_and_refreshes_a_detail_from_its_own_repository`: it compared the detail's text with `show` and `board`. A question's ticket reads its text from the snapshot, so it now asserts the ticket's id, and a milestone's ticket (which still holds `show`) against `show`; milestone 2 brought back the mission side: the milestones of MIS-0006 read by the ticket equal those of `board_in`, before and after a refresh, from another process directory.
- `view::shell_tests::enter_opens_the_detail_inside_the_frame_...`: it asserted every line of `show` and the command `minifactory answer QST-0001` on the screen, which were the detail's text and its list of commands (DEC-0060 removes it). Now the id and title on the card, and the page's frame and the sidebar's mark behind it.
- `overview::screen_tests::a_detail_opened_in_a_project_...`: it asserted four lines of the board text. Now the crumb of the ticket and every milestone id of the board, read from that project's store while the directory is another repository.
- `view::ledger_draw_tests::enter_opens_the_detail_of_the_selected_row_...`, `act_tests::act_keys_work_from_the_detail_...`, `shell_tests::...`: `app.detail` became `app.tickets`; the text of the detail containing the id became the screen containing it.

## Decisions where the mission left room

- Properties card: 38 columns from 110 inner columns, else 28, under the tab strip; if wrong, a narrow terminal clips long values (the branch at 80 columns).
- Folders of a tree start closed (the checklist says `a` is shown closed first); a file's text is shown instead of the tree, Esc returns.
- History is newest first; a save by a role the store did not record shows `-`.
- Activity shows the mission's own events, without the finding lines of a verdict that `log` prints under an event.
- `a` on a mission's ticket takes the oldest open question by (time asked, identifier), blocking or not.
- Live follows the mission's latest live session, as `logs MIS-ID` resolves it; the 500 last lines are kept to scroll back through.
- A note's links are lines in its body; the ones that name a record are selected with the arrows and opened with Enter.
- The scroll bound is kept by the drawing (`Ticket.reach`, a `Cell`), the only place that knows the room.
- Old tests that use a ticket as a detail: see above.

## Assumptions that turned out false

The checklist line "A cleaned drive's ticket says it is cleaned, and its History still lists its saves" is true only for a drive cleaned by another clone, whose content ref this clone still has (DEC-0014: on `sync` it is deleted). A drive cleaned with `drive clean` loses its content ref, so `drive_history` returns no save and the ticket says "No save is kept: the content was deleted when the drive was cleaned." Both cases are tested; the first needs the history written with git, as the store's own tests do, because the store's `append` refuses `Cleaned`. If the mission meant that the saves outlive a clean, DEC-0014 would have to keep them somewhere.

## Outside the touches

`crates/minifactory-cli/src/overview/screen_tests.rs`, one test (`a_detail_opened_in_a_project_...`), whose subject, the detail screen of a project of `view --all`, is replaced by this mission. Without the edit `cargo test --workspace` fails.

## Not done

Nothing of the mission. Not run on a terminal: the screens were checked on ratatui's test backend only, as the mission's tests do.

## Notebook candidates

- `crates/minifactory-cli/src/notes.rs` `Entry` keeps a note's links and properties private, so `read::note_view_in` repeats the list of properties of each type (priority, effort, severity, evidence, actor, level). A pub(crate) accessor would remove the copy (outside the touches).
- `crates/minifactory-cli/src/view/shell_tests.rs` and `ticket_tests.rs`: the view's unit tests take about four minutes together; `acts_from_a_ticket_write_what_the_pages_write` alone takes about 35 seconds because it builds 16 stores.
