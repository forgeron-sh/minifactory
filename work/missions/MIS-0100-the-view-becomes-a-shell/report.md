# MIS-0100 report

Complete: 17 of 17 checklist lines covered; format, lint and tests pass on the commit that carries this report (see the commit message of the push).

## What was built

**Milestone 1.** `view/pages.rs` holds the pure page models: `Page`, `Layout`, `sidebar`, `counts`, `inbox` (from `Snapshot.waiting` and `orphans`, so in `status`'s order), `missions` (five columns, `mission_column`, `mission_glyph`), `sessions` (four columns, `session_column`) and `running_now`. `Snapshot` gained `sessions` (every session); `base` and the old `Selection` and `Panel` were removed as dead.

**Milestone 2.** `view/draw.rs` draws the shell on ratatui: the sidebar (22, 28 or 32 columns), the rounded content frame, the title bar with Board and List, the rule joined to the frame, boards and lists, Home's two cards, the detail inside the frame, the help and the key line. Accent fixed at colour 208. Below 80x20 one line is drawn.

**Milestone 3.** `view/app.rs` holds the keys: `1 2 4 5`, Tab, arrows and `j k`, Left and Right on a board, `t`, Enter, Esc, `?`, `r`, `q`. The acts of DEC-0028 are untouched (`act.rs` unchanged); `App::target` finds the item from Inbox, Home, Missions (board and list) or the open detail.

**Milestone 4.** The `view` row of `docs/getting-started.md` describes the pages and keys.

## Checklist

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| One mission per MissionState in its column, own glyph | `pages_tests::every_mission_state_lands_in_its_column_with_its_own_glyph`, `the_missions_board_puts_each_mission_in_its_column_with_its_state_glyph` | 8 states, table written apart from the code, then on a store | pass |
| Sessions land as DEC-0060 says | `pages_tests::every_session_end_lands_in_its_column` | Running, Stale, Waiting, Exited 0, Exited 1, TimedOut, Interrupted, Failed, Lost | pass |
| Sidebar Inbox, running and queued equal `status` and `view --all` | `place_tests::status_view_and_view_all_give_the_same_four_counts_and_each_mission_one_place` (adapted to the sidebar and Home), `pages_tests::the_sidebar_and_home_count_what_status_and_the_overview_count` | seeded store | pass |
| Sidebar 22, 28, 32 at 120, 170, 200; first rows | `shell_tests::the_sidebar_is_22_28_and_32_columns_wide_and_starts_with_...` | widths 120, 170, 200 and the breaks 139, 140, 189, 190 | pass |
| 80x20 draws; 79x20 and 80x19 one line | `shell_tests::the_shell_draws_at_80_by_20_and_only_a_request_for_room_below` | 80x20, 79x20, 80x19, 79x19, 60x10 | pass |
| `1 2 4 5` show pages; `3 6-9 0` nothing | `shell_tests::digits_show_home_inbox_missions_and_sessions_and_the_other_digits_do_nothing` | every digit from every page | pass |
| `t` switches, title bar `Board  List` highlighted; none on Home and Inbox | `shell_tests::the_title_bar_shows_board_and_list_...` | Missions and Sessions both ways, Home, Inbox | pass |
| Running session card has no "running"; corner is duration | `shell_tests::a_session_card_in_the_running_column_...` | live and silent session | pass |
| State glyphs on rows and cards | `shell_tests::rows_and_cards_show_the_prototypes_state_glyphs_in_both_layouts` | 8 states, board and list | pass |
| Answer line: digits fill the proposed answer, no page change | `shell_tests::with_the_answer_line_open_...`, `act_tests::a_digit_fills_the_answer_...` | answer and hold lines | pass |
| Each act, same confirmation and result line, from Inbox and Missions in both layouts | `act_tests` (from Inbox, adapted `goto`), `shell_tests::the_mission_acts_work_from_missions_in_both_layouts_...` | ready, release, done, abandoned, hold x board, list; answer, accept, reject from Inbox | pass |
| Read-only binds no act key on any page, key line says so | `shell_tests::read_only_binds_no_act_key_on_any_of_the_four_pages_...` | every Inbox row, every mission (both layouts), Home, Sessions, six keys, then `y` | refs unchanged |
| Inbox lists what `status` lists; `v` on a draft initiative writes nothing; non-blocking question once | `pages_tests::the_inbox_lists_what_status_lists_in_its_order`, `shell_tests::a_draft_initiative_and_a_non_blocking_question_...`, existing `tests.rs` and `act_tests` | | pass |
| `view` refuses without a terminal, restores, rereads | existing `signal_tests`, `screen_tests`, `tests/cli/view.rs` (24) | | pass; also as uid 65534 |
| Project from `view --all` shows the shell read-only, `q` returns | `overview::screen_tests::enter_opens_the_project_read_only_q_comes_back_and_q_quits` | | pass |
| fmt, clippy, tests | below | | |
| This report | | | |

## Commands on the final commit

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 509 + 885 (1 ignored) + 676 + 385 + 1 + 2 passed, 0 failed.
- The cli test binary as uid 65534 (`setpriv`, repository made traversable), `view::`: 24 passed.

## Commits that changed tests

Deleted: `layout_tests.rs`, `draw_tests.rs` (the four-section layout, replaced by `shell_tests.rs`). In `tests.rs` the tests of `Selection` and of the opening selection and the right panel went with those types. In `screen_tests.rs` the four-section screen tests went and the `action` table gained the new keys. Adapted, setup only: `act_tests::goto` (keys to reach an item), the section loop of `a_key_acts_only_on_the_item_kind_...` (now Inbox rows and Missions cards, same expectations); `waiting_count` reads the sidebar. Adapted, one assertion changed in wording: `a_draft_initiative_offers_no_key...` asserted `!contains("ready")`, which the Inbox row now says ("waits for ready"); it asserts `!contains("mission MIS-0005 ready")`, the result line it meant. `place_tests` and the two `overview` tests read the sidebar and Home instead of section titles. No assertion on acts, records, counts or terminal handling was weakened.

## Decisions where the mission left room

- Row order: glyph, id, title (DEC-0060 and the mission) rather than the prototype's id then glyph. Cost if wrong: swap two columns.
- Sidebar: `Minifactory` on row 1, blank row 2, project row 3 (the prototype's), row 0 is the margin. A reading of "first rows" as rows 0 to 2 would move it up one row.
- The confirmation, input and result lines replace the key line, over the full width, so a confirmation stays whole at 80 columns. The key line keeps `q quit` and drops other hints that do not fit.
- On Missions, the acts follow the mission's state (draft, held, problem, queued). `a` is bound on Inbox and Home only, as the mission lists.
- Digits do nothing while a detail is open. Acts are bound only with the content focused or a detail open.
- Home selects among the Inbox rows, and acts apply there.
- Mission cards show lane and difficulty, not milestone counts (these need the board read); the corner is the live duration, `queued 1st`, the head of a merge, or `round N`.

## Not done, and why

Milestone counts on cards, the prototype's pill caps and nerd glyphs, themes, tabs and the project selector are out of scope (MIS-0101 to MIS-0105).

## Outside the touches (smallest changes)

- `crates/minifactory-cli/src/status.rs`: `Waiting::line` and its `utc` import are `#[cfg(test)]` (only the old row text used it).
- `crates/minifactory-cli/src/ui.rs`: `mark_span` removed (only the old drawing used it).
- `crates/minifactory-cli/tests/cli/view.rs`: the pty tests waited for the word `QUEUED` in the first drawing; they wait for `Minifactory`.

## Process deviation

The tests commit did not precede the code commit: the shell and the adapted tests were committed together, then the new tests. The new tests all passed on first run except three whose cause was the test (a title containing "Running", the key line cut at 80 columns, a lost session that was not silent); the key line one led to a real change (`q quit` is always kept).

## Notebook candidates

None.
