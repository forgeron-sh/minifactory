# Contract of MIS-0101

Where a reading is mine, it is marked `ruling`.

## Milestone 1: the model (`view/ledger.rs`, `Snapshot.ledger`, `Page`)

| Requirement | Variants | Test |
| --- | --- | --- |
| Initiative rows: glyph by status, id, title, ten-cell bar, `done/total` | draft, active, done, abandoned; 0 missions; 2 of 4 done; bar rounds as the prototype (half to even) | `ledger_tests::initiative_rows_*` |
| Drives rows: id, name, scope, active/cleaned, last save | project, initiative, mission, session x active, cleaned; never saved | `ledger_tests::drive_rows_*` |
| Notes: id, type, status, scope, title, as `notes` reads them | NTE, DEF, DBT, RSK, TRP, ALR x one open-ish and one closed status | `ledger_tests::note_rows_*` |
| Decisions: id, state, title | proposed, accepted, superseded, rejected | `ledger_tests::decision_rows_*` |
| Questions: id, open/answered, blocking pill, scope or mission, text | open, answered x blocking, not; mission, initiative, project scope | `ledger_tests::question_rows_*` |
| Counts: all initiatives, all drives, notes not closed, all decisions, open questions | closed notes excluded; answered excluded | `ledger_tests::sidebar_counts_*` |
| Newest first; decisions by id, highest first | ruling: notes and questions by time then id; initiatives, drives by id descending | `ledger_tests::*_newest_first` |
| `Page` gains five pages, digits 3 and 6-9 | | `pages_tests` |

## Milestone 2: pages drawn and reached

| Requirement | Variants | Test |
| --- | --- | --- |
| Sidebar: Initiatives under Workshop; Ledger with four entries | 120, 170, 200 wide | `ledger_draw_tests::sidebar_*` |
| Pages list rows, Linear form | 120x40, 170x40, each of five pages | `ledger_draw_tests::*` |
| Initiative 2 of 4 done: half bar and `2/4` | | `ledger_draw_tests::initiative_half_bar` |
| Decisions in four states with glyph and state; count of all four | | model + draw tests |
| Keys 3, 6, 7, 8, 9 | each, from another page | `ledger_draw_tests::digits_show_the_ledger_pages` |
| `v`, `x` on proposed decision (Decisions); `a` on open question (Questions): same confirmation lines, same records as Inbox | v, x, a; non-proposed decision and answered question bind nothing | `ledger_act_tests` |
| Enter opens the existing detail | each of the five | `ledger_draw_tests` |
| Sidebar at 80x20 | ruling: bottom counts hidden when they would cover an entry | `ledger_draw_tests::small` |

## Milestone 3: the selector

| Requirement | Variants | Test |
| --- | --- | --- |
| Project row takes focus (up from first entry), chevron | with and without selector | `selector_tests` |
| Enter lists: starting repo, then `projects.toml` | two entries | `selector_tests` |
| Choose another: its pages read-only; key line names project and `read-only`; none of `a v x u d h` writes | six keys, refs unchanged | `selector_tests::other_project_*` |
| Choose the start: acts return (`v` on a draft mission) | | `selector_tests::coming_back_*` |
| No `projects.toml`: only the start, one line with the path | | `selector_tests::no_file_*` |
| Unreadable project: `unreadable` + error, Enter does not open | | `selector_tests::unreadable_*` |
| `view --all` project: no selector, `q back` | draw + key | `overview::screen_tests` |
| pty: Ctrl-C asks, second ends with 0, terminal restored | | `tests/cli/view.rs` |

## Milestone 4: guide
`docs/getting-started.md` view paragraph; checked by reading.
