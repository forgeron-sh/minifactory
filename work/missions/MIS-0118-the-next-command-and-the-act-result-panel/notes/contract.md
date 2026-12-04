# MIS-0118 contract

One row per checklist line; each names its test (file `crates/minifactory-cli/src/view/`).

| Requirement | Variants | Test | Guards a fix |
|---|---|---|---|
| View next command equals `status` next line, nine records | draft, problem, held (recorded next), proposed decision, draft initiative, blocking and non-blocking question, raised alert, orphan | `next_tests::the_views_next_command_of_each_record_is_the_next_line_of_status` | yes |
| None for the eight outside | ready, running non-orphan, done, accepted decision, active initiative, answered question, acknowledged alert, session, unknown id | `next_tests::a_record_outside_the_next_set_has_no_next_command` | preserved (passes on the empty stub) |
| One source for the orphan command | grep | `git grep` in the report; `tests/cli/status.rs` unchanged | no |
| Inbox row second line, moves by record | nine kinds | `next_tests::each_inbox_row_has_its_next_command_on_the_line_under_its_title`, `the_inbox_still_moves_one_record_at_a_time_with_two_lines_a_row` (preserved) | yes |
| Selected card or row | board, list, Decisions, Questions, Initiatives, Notes; ready mission and accepted decision none | `the_selected_card_of_the_board_...`, `the_selected_row_of_each_list_...` | yes |
| Ticket `next` property whole at 28 columns | draft, problem, held, orphan, proposed, question, initiative, alert; ready mission and session none | `the_ticket_of_each_record_in_the_next_set_...`, `a_ticket_of_a_ready_mission_and_of_a_session_...` (preserved) | yes |
| Key line | selected, Home, ticket vs other selection, read-only, none outside the set, whole at 200 and left off at 100 | `the_key_line_*`, `read_only_still_shows_...`, `a_long_command_is_whole_...` | yes |
| Panel with the four lines, without authority two, error one line, gone at next key | accept with and without authority; agent refused; next key | `act_tests::accepting_*`, `a_refused_act_...`, `the_next_key_removes_the_panel_...`, `a_line_wider_than_the_panel_...` | yes |
| `Act::run` ends with unsent lines, seven acts | answer, ready, accept, reject, release, resolve, hold; with and without authority | `act_tests::each_act_ends_with_the_unsent_line_...` | yes |
| Preserved behaviour | keys, `App::keys()`, confirmation line, one-line messages | existing view tests; `git diff --stat` | no |
| fmt, clippy, tests | | `notes/checks.md` | no |

Rulings
- The key line's `next` is a hint pair (`next`, command) placed after the act keys, so `put_hints` already leaves it out whole when it does not fit and keeps the way-out hint; screen keys after it give way by the same rule.
- The panel is drawn inside the ticket's card, above its key line, when a ticket is open; over the content otherwise.
- On a list row the selected row's command replaces the pills and is cut with `…` where the title must keep 20 columns (accepted risk).
