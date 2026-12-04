# Report: MIS-0123, the factory shell

The view now has the shell of DEC-0076, DEC-0081, DEC-0082 and DEC-0083. A page is declared once in `pages.rs`, as the table `SLOTS` of DEC-0076 (name, section, key, built page or none, ticket type), and the sidebar, the digit keys and the help all read it. The built pages are Home, Inbox, Initiatives, Decisions, Missions, Sessions, Drives and Preferences; every other slot is hidden from the sidebar and its key says it is not built yet. Notes, Questions and the Project page are gone, and DEC-0062's Settings is Preferences at the bottom of the sidebar (`settings_draw.rs` and `settings_tests.rs` were moved to `preferences_draw.rs` and `preferences_tests.rs`, keeping their history). The keys follow DEC-0082, with one act table in `act.rs` (`ACTS`, keyed by record and state) that every page reads; a key the table does not bind for the selection says why on the key line. `status` and the Inbox share one order, the twelve kinds of DEC-0083 in `status.rs` (`InboxKind`), oldest first within a kind. The screen keeps a one-row top margin, the shared drawing parts of DEC-0081 (block head, figures, solid cells, framed file) are in `blocks.rs`, a view holding a record off the board is drawn as a list, and no card, row, ticket property or filter shows a lane.

The work went in as two commits rather than four pairs: one with every test (new and changed), then one with the code. The four milestones touched the same files (`app.rs`, `pages.rs`, `draw.rs`) so tightly that splitting them would have left commits that do not build.

## Checklist

- **The sidebar order, at 120x40 and at a height where the blank rows go.** `shell_keys_tests::the_sidebar_lists_home_inbox_a_blank_row_the_built_pages_by_section_and_preferences_last` draws at 120x40 and checks Home, Inbox, a blank row, Initiatives, Decisions, Build, Missions, Factory, Sessions, Drives, then Preferences above the counts, with a blank row before each section title and before Preferences; at 120x20 every entry is still there and the blank rows are gone. `shell_tests::the_sidebar_lists_only_the_pages_that_exist_with_their_counts` checks that Workshop, Ledger, Notes, Questions, Project, Settings and the unbuilt pages are absent.
- **Keys `1` to `0`.** `shell_keys_tests::keys_1_to_0_open_the_built_pages_and_say_when_a_page_is_not_built_yet`: `1`, `2`, `3` and `7` open Home, Inbox, Initiatives and Missions; `4`, `5`, `6`, `8`, `9` and `0` leave the page as it was and the key line says, for example, `5 Product: not built yet`.
- **No Notebooks, Questions, Notes or Project page.** `shell_keys_tests::no_page_is_named_notebooks_questions_notes_or_project` walks `Page::ALL` and `SLOTS`. Questions is still a word of DEC-0076's table as a ticket type under Tickets, not built; the test allows that slot only.
- **Tab, Shift-Tab and `<`.** `shell_keys_tests::tab_and_shift_tab_step_the_saved_views_of_missions_and_sessions_and_brackets_no_longer_do` (both wrap; `[`, `]` and `f` change nothing) and `shell_keys_tests::lt_moves_the_focus_between_the_sidebar_and_the_content_from_any_page`. `shell_tests::lt_moves_between_the_sidebar_and_the_content_and_the_arrows_follow` adds Left on the first column to the sidebar and Right back.
- **An act key in a state the table does not list.** `shell_keys_tests::an_act_key_in_a_state_the_table_does_not_list_writes_nothing_and_the_key_line_says_why`: `v` on a running mission says `v does nothing on MIS-0009, which is running: it acts when draft`, `h` on a done one says `... which is done: it acts when ready, running, review, queued`, and the refs of the store are unchanged after a `y`.
- **`--read-only` walks the table.** `shell_keys_tests::read_only_binds_no_act_of_the_table_on_any_record` opens the ticket of every record of two stores in a read-only view, presses each key the table binds for its state, and checks that nothing starts, the key line says `<key> does nothing: the view is read-only`, and the store is unchanged; it then asserts that every row of `ACTS`, in every state the row names, was pressed.
- **`status` and the Inbox.** `shell_keys_tests::status_and_the_inbox_list_the_same_records_in_the_same_order` on a store with a held, a draft and a problem mission: same ids in the same order, the question first, then the decision, then the draft, the held and the problem mission. `tests::waiting_is_the_inbox_in_its_order_and_its_words` keeps the text form in step.
- **`t`, `view.toml` and the Done view.** `preferences_tests::t_on_missions_is_kept_and_a_restart_on_the_same_directory_shows_a_list` (renamed file, same test) and `shell_keys_tests::the_done_view_holds_records_off_the_board_and_is_drawn_as_a_list` (stored layout Board, shown layout List, no column heads, the abandoned mission listed, selected with Down and opened with Enter).
- **No lane.** `shell_keys_tests::no_mission_card_row_or_filter_shows_a_lane` draws the board, the list and the view editor over a fully described mission; none says lane. MIS-0124, merged while this mission ran, took the lane out of the model, so no snapshot can hold one any more and the test stands on the mission that used to carry it. `ticket_draw_tests::a_mission_ticket_has_its_seven_properties_in_order_and_none_where_a_value_is_absent` covers the ticket.
- **Preferences.** The settings tests, now in `preferences_tests.rs`, open the page through the sidebar and still cover theme, motion, backdrop and icons; `preferences_closes_the_sidebar_above_its_counts` replaces the old Settings placement test.
- **Shared drawing parts.** `blocks_tests.rs` draws the block head, the figures, the solid cells and the framed file alone.
- **Checks.** After the merge of main and the fix round, `cargo fmt -p minifactory-cli` and `cargo clippy --workspace --all-targets -- -D warnings` are clean. `cargo test -p minifactory-cli --bins`: `test result: ok. 853 passed; 0 failed`. `cargo test -p minifactory-cli --test cli`: `test result: ok. 1056 passed; 0 failed; 1 ignored`.

## Choices made where the decisions left room

- The Initiatives page of DEC-0048 stays in the Initiatives slot on key `3` until MIS-0126 replaces it.
- No mission is in a `human` or `checks` state yet; `problem` is taken as the human gate in the Inbox order and in the tests.
- An abandoned mission is off the board. The Missions Done view holds done and abandoned missions, and any view holding an abandoned mission, All included, is drawn as a list.
- The Inbox count in the sidebar is the number of distinct records it lists (DEC-0076). The `need you` count of Home and `status` still counts missions (NB-0214), unchanged.
- Non-blocking questions now come right after the blocking ones, as questions are the first kind of DEC-0083, rather than last of all.
- An orphan mission is still appended after the records found in both `status` and the Inbox.
- The Preferences glyph is `≡` in the Unicode set, not the prototype's `☰`, which ratatui draws two cells wide.
- Saved views of the retired pages (`notes`, `notebooks`, `questions`) and a `lane` field in a Missions filter are dropped when `view.toml` is read, without a note.
- The warning line under the project row no longer ends with `· Project`, as there is no Project page to name.
- A raised alert's Inbox line names its level (`raised critical`), which keeps the alert level read from the note.
- An open risk and an acknowledged alert are on no page until Health is built: their act keys work from their ticket, reached from a link.

## The act table against DEC-0082

The table holds the acts the records have today, not DEC-0082's table, whose states (a mission at `human`, an initiative `planned` or in `review`, deliveries, tickets, pitches and the rest) the model does not have yet; the later missions fill it. Where today's acts met DEC-0082's keys, the keys follow DEC-0082: the review round moved the settling of a mission in `problem` (DEC-0028) and the finishing of an active initiative from `d` to `v`, as DEC-0082 puts the human gate's approval and an active initiative's next step on `v`. `d` is now only the deletion of a saved view, on every row, as DEC-0082 lists it among the browsing keys. A question's `a` answer, an alert's `v` acknowledge and `x` close, and a risk's `v` accept are acts DEC-0082's table does not list; they stay until the pages that own those records are built.

## Outside the touches

`crates/minifactory-cli/src/overview/screen_tests.rs` is outside the mission's touches. Four of its tests opened the Project page with `0` or Missions with `4`, which this mission removes and moves. Ely agreed to adapt them: `7` opens Missions, and the two Project page tests now check that `0` says `0 Cost: not built yet` and that the warning line carries the facts (`a_project_opened_from_view_all_without_init_has_no_project_page_and_warns_in_the_sidebar`, `a_project_opened_from_view_all_after_init_has_no_warning_line`); the row 4 warning test reads one row lower, under the margin.

## Existing tests made false, by file

- `act_tests.rs`: page digits follow DEC-0076 (`7` for Missions). The notes page places are gone: a raised alert is reached from the Inbox, so `accept a risk` and `close` left the key-driven cases. The Inbox count of the seeded store is 3, not 2. `v` on a draft mission is still labelled `validate`. `v`, not `d`, settles MIS-0007 and finishes INI-0002, and `d` is no longer an act key.
- `icons_tests.rs`: rows move down one for the margin; the Settings and Lane icons are gone, Preferences has its own.
- `ledger_draw_tests.rs`: the Notes and Questions page tests are removed; the page title is on row 2.
- `ledger_tests.rs`: note and question row tests are removed; the sidebar counts initiatives, drives and decisions only.
- `next_tests.rs`: questions and notes are selected on the Inbox, where every row shows its command, so they left the list case; the key line reads `1-0 pages`; the alert is no longer the first Inbox row.
- `pacing_tests.rs`: Missions is `7`, and the slow rate is checked on every built page.
- `pages_tests.rs`: the Missions table has an off-board group; a free question comes right after the blocking ones.
- `place_tests.rs`: the sidebar Inbox count is the number of records.
- `preferences_tests.rs` (was `settings_tests.rs`): Preferences is reached through the sidebar, not `,`; the Settings placement test became `preferences_closes_the_sidebar_above_its_counts`.
- `project_draw_tests.rs`: removed with the Project page.
- `saved_tests.rs`: `[`, `]` and `f` became Tab and Shift-Tab; notes and notebooks views are dropped, not read as notes.
- `selector_tests.rs`: `<` moves the focus, Missions is `7`, the project row is one row lower.
- `shell_tests.rs`: rows move down one for the margin; the sidebar holds the built pages of DEC-0076; the digit test moved to `shell_keys_tests.rs`; Tab became `<`; the key line reads `1-0 pages   < sidebar   ↑↓←→ move   ⏎ open   t list/board   ? help   q quit`; with an abandoned mission the Missions page is a list.
- `tabs_tests.rs`: Tab and Shift-Tab step the views; the hint reads `Tab view`, and always `d delete`.
- `ticket_facts_tests.rs`: the Touches card gets six rows at 170x32, one fewer for the margin.
- `tests.rs`: Inbox order of DEC-0083 (draft before held, questions first).
- `ticket_draw_tests.rs`, `ticket_tests.rs`: the ticket starts under the margin; the lane property is gone (seven properties, six `none`).
- `views_tests.rs`: the notes and questions filters are removed with their pages.
- `tests/cli/status.rs`: eight tests take the DEC-0083 order: questions, then initiatives, tickets (alerts), decisions, missions (draft, held, problem), oldest first within a kind.
