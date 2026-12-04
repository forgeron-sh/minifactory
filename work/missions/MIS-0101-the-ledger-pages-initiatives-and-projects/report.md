# MIS-0101 report

Complete: 17 of 17 checklist lines covered; format, lint and tests pass on the commit that carries this report (`git log -1` of the branch `claude/mis-0101-coder`).

## What was built

**Milestone 1.** `view/ledger.rs`: `Ledger` (read into `Snapshot.ledger` from `read::listed`, `notes::notebook`, `drive_history`), the row types and the pure functions `initiatives`, `drives`, `notes`, `decisions`, `questions`, `bar` and `initiative_glyph`. `Page` has nine pages with the digits of DEC-0060; `Sidebar` gains `ledger` and the five counts. `read::missions_of` (shared with `show` of an initiative) and `notes::notebook` are the two small exposures.

**Milestone 2.** `draw.rs` draws the Initiatives entry, the Ledger section and five lists in the Linear row form; `app.rs` has the cursors, `Origin::{Decision, Question, Record}`, and binds `v` `x` on a proposed decision and `a` on an open question from their pages and tickets.

**Milestone 3.** `view/selector.rs` (`Choice`, `ProjectList`, `Switcher`); `Focus::Project`, `Chooser`, `Flow::{Projects, Switch}` in `app.rs`; `World` gained `context`, `projects` and `switch` (defaults: none); `Live` is now testable (`Live::new` takes the raised closure and the file). `Context { selector, back }`: `view` has the selector, a project of `view --all` has none and says `q back`.

**Milestone 4.** The `view` and `view --all` rows of `docs/getting-started.md`.

## Checklist

| Line | Test | Variants | Evidence |
| --- | --- | --- | --- |
| Decisions in four states, glyph, state, count | `ledger_tests::a_decision_row_*`, `ledger_draw_tests::decisions_in_all_four_states_*` | 4 states, 120 and 170 wide, order | pass |
| Questions open/answered, blocking or not, pill, open count | `ledger_tests::a_question_row_*`, `the_sidebar_counts_*`, `ledger_draw_tests::questions_open_and_answered_*` | 2x2 | pass |
| Notes of six types, open and closed, live count | `ledger_tests::a_note_row_*`, `notes_are_newest_first`, `the_sidebar_counts_*`, `ledger_draw_tests::notebooks_*` | debt, defect, risk, note, trap, alert; raised, acknowledged, accepted, archived, obsolete, closed | pass |
| Drives of each scope, active and cleaned | `ledger_tests::a_drive_row_*`, `ledger_draw_tests::drives_*` | 4 scopes active; initiative, mission, session cleaned; never saved | pass; no cleaned project drive (permanent) |
| Initiative 2 of 4: half bar and `2/4` | `ledger_tests::an_initiative_row_*`, `the_bar_rounds_*`, `ledger_draw_tests::initiatives_are_listed_*` | 4 statuses, 0/0, 0/1, 2/4 | pass |
| Keys 3, 6-9 | `ledger_draw_tests::keys_3_6_7_8_and_9_*`, `shell_tests::digits_show_the_pages_*` | 5 keys from 9 pages | pass |
| `v` `x` `a` as on Inbox | `ledger_draw_tests::v_and_x_*`, `a_on_an_open_question_*`, `an_act_key_binds_only_*` | row and ticket, read-only, wrong kinds and pages | pass |
| Selector opens a second project | `selector_tests::choosing_another_project_*`, `enter_lists_*` | two entries | pass |
| No act key writes there | same test | `a v x u d h` on Missions and Inbox, refs of three repositories unchanged | pass |
| Back home restores acts | `selector_tests::coming_back_*`, `a_view_started_read_only_*` | `v` confirms and writes; `--read-only` stays | pass |
| No `projects.toml` | `selector_tests::without_a_projects_file_*` | one line naming the path, Enter closes | pass |
| `view --all`: no selector, `q back` | `selector_tests::a_project_of_view_all_*`, `overview::screen_tests::an_opened_project_*` | draw, key line, Tab Up | pass |
| pty Ctrl-C | `tests/cli/view.rs` `view_all_answers_ctrl_c_*`, `view_all_stays_after_*` | confirm, second Ctrl-C exit 0, other key stays then `q`, terminal restored | pass |
| Unreadable entry | `selector_tests::an_unreadable_entry_*` | listed, Enter opens nothing, next entry opens | pass |
| MIS-0100's tests | see below | | pass |
| fmt, clippy, tests | below | | pass |

NB-0150: **fixed** (pty tests). NB-0151: **fixed** (`q back`, no selector).

## Commands on the final commit

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 547 + 929 (1 ignored) + 677 + 401 + 1 + 2 passed, 0 failed.
- The cli test binary as uid 65534 (`setpriv`, path made traversable), filter `view`: 53 passed.

## Tests that pass on the declarations

`the_pages_have_the_digits_of_dec_0060`, `keys_3_6_7_8_and_9_*` (pages declared with milestone 1), `a_view_started_read_only_stays_read_only_*` and the two pty tests (behaviour that already holds). The pty tests were not run on the code before the mission: no fix is behind them.

## Commits that changed tests

MIS-0100 tests, expected values only: `shell_tests::digits_show_*` (renamed; `3 6-9` now show pages, `0` still does nothing), the sidebar test (the new entries), the Down count of `tab_moves_*` (Initiatives sits between), the two key-line strings (`1-9 pages`), `pages_tests` sidebar entries. No assertion about acts, records or counts was weakened.

## Decisions where the mission left room

See `notes/notes.md`: order of rows, cleaned drive shows no last save, half-to-even bar, 80x20 hides the two bottom counts, `1-9 pages` key line, unreadable entry keeps the list open, invalid file is one line, no dedup of the start, switch lands on Home.

## Outside the touches

None.

## Not done

Nothing of the mission. The prototype could not be run (curses needs a terminal); its source was read instead. Pills of the prototype beyond the mission's fields (running and need-you counts on initiatives, drive lifetime and layout) are not drawn.

## Notebook candidates

None.
