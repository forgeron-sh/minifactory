# MIS-0102 contract

Layout: `view/ticket.rs` holds the data (tickets, tabs, readings, the drive tree) and
`view/ticket_draw.rs` the drawing. `App.detail` becomes `App.tickets`, a stack. The old
`detail()` text stays as the ticket of a kind the mission does not list (a milestone, a fix
item), so every Inbox row opens something.

## Milestone 1: the frame

| Requirement | Variants | Test |
| --- | --- | --- |
| Enter on a row of each of the seven kinds opens its ticket, title and state glyph on the first lines | mission, session, drive, decision, question, initiative, note (6 note types are one kind: tested with a debt and an alert); from a page row and a board card | `ticket_tests::enter_opens_the_ticket_of_each_kind` |
| Frame at column 4 row 1 at 170x40, column 1 row 0 at 80x24 | both sizes, the break at 99 and 100 columns, size of the card | `ticket_draw_tests::the_card_is_inset_by_four_and_one_above_100_columns_and_by_one_and_zero_below` |
| Behind the ticket only the faint colour | every cell outside the card, colour on | `ticket_draw_tests::outside_the_card_only_the_faint_colour_is_used` |
| Breadcrumb, title with glyph, rule | text of the first lines at both sizes | `ticket_draw_tests::the_card_starts_with_a_breadcrumb_the_title_and_a_rule` |
| Properties card right, text aligned on the widest glyph | a row with a 3-cell glyph (difficulty bars) among 1-cell glyphs: all text starts at one column | `ticket_draw_tests::the_properties_text_column_is_aligned_on_the_widest_glyph` |
| Esc closes it; stacked tickets, Esc closes the top one | one ticket; two stacked (milestone 2 opens the stack) | `ticket_tests::esc_closes_the_ticket` and in milestone 2 |
| 80x24 and 170x40 | both | draw tests above |

## Milestone 2: mission, session, initiative

| Requirement | Variants | Test |
| --- | --- | --- |
| Tab goes Overview, Activity, Sessions, Live, Drive, Overview; Shift-Tab the other way | forward x6, backward x6 | `ticket_tests::tab_and_shift_tab_wrap_on_a_mission_ticket` |
| Overview: body, milestones under "Done when" with boxes, fix items under the round's name | done and not done; fix round and merge round | `ticket_draw_tests::the_overview_*` |
| Activity: the events of `minifactory log MIS-ID`, newest first | same events as `log`; mission with a fix round | `ticket_tests::the_activity_tab_lists_the_events_of_log_newest_first` |
| Sessions: small board of four columns, Enter opens a session ticket | sessions in 4 columns; Esc to the mission, Esc to the page | `ticket_tests::enter_on_a_session_opens_its_ticket_and_esc_goes_back` |
| Live: the live session's log followed | a line appended between two refreshes; no live session says so | `ticket_tests::the_live_tab_follows_the_log_of_a_running_session` |
| Properties: state, lane, difficulty, model, round, initiative, branch, drive | all eight rows; none where absent | `ticket_draw_tests::a_mission_ticket_has_its_eight_properties` |
| Session ticket: log as `logs` shows, role host start duration end in properties | log from the file; from the store (file absent); running and ended | `ticket_tests::a_session_ticket_shows_its_log*`, `ticket_draw_tests::*` |
| Initiative: Overview (body, progress in properties); Missions tab with rows, Enter opens their ticket | 2 of 4 done | `ticket_tests::an_initiative_ticket_*` |
| Acts on the ticket's record; `a` on a mission ticket answers the oldest open question | two open questions; none open (nothing); read-only | `ticket_tests::a_on_a_mission_ticket_answers_its_oldest_open_question` |
| `v` on draft mission ticket and `a` on open question ticket confirm and write as from the pages | refs equal after the same act from page and ticket | `ticket_tests::acts_from_a_ticket_write_what_the_pages_write` |
| `--read-only`: `a v x u d h` write nothing from any ticket | each key on each kind of ticket | `ticket_tests::read_only_binds_no_act_key_on_any_ticket` |

## Milestone 3: drive, decision, question, note

| Requirement | Variants | Test |
| --- | --- | --- |
| Drive tree: folders first, closed; Enter opens/closes; Enter on a file shows its text, Esc returns | a/b/c.txt + d.txt; nested; Esc from file then from ticket | `ticket_tests::the_drive_tree_*` |
| Empty drive, cleaned drive | empty says so; cleaned says cleaned and History still lists its saves | `ticket_tests::a_cleaned_drive_*`, `an_empty_drive_*` |
| History: commit, role, moment, message | role present; saved before role was recorded | `ticket_tests::the_history_tab_*` |
| Decision and note tickets show their text | 4 decision states; notes: body, links, type properties, a link opens the record's ticket | `ticket_tests::*` |
| Question ticket: question, proposals, answer or answer line | open and answered | `ticket_draw_tests::*` |

## Milestone 4: guide

`docs/getting-started.md` `view` row names tickets, Tab and Shift-Tab.

## Whole mission

`log`, `logs`, `drive` print unchanged: their tests pass unmodified (read.rs, logs.rs
refactors only extract readings). fmt, clippy, tests.

## Rulings

- Ticket properties card: 38 columns when the ticket's inner width is 110 or more, else 28.
  Costs: at 80 columns long values are clipped.
- Folders of a drive tree start closed (the checklist: "`a` closed first").
- The mission Drive tab and the drive ticket share one browser.
- A drive cleaned with `drive clean` has no content ref left (DEC-0014), so its History is
  empty there; a clone that has the Cleaned event and still has the ref lists the saves.
  The History tab lists whatever `drive_history` returns, cleaned or not.
