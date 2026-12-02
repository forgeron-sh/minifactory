# MIS-0102 notes

## Milestone 1
status: code committed
tests commit: c6784f9   code commit: see git log
counts: 7 new tests, 7 pass; 555 unit tests of the binary pass
ruling: the old detail screen is removed (`App.detail`, `Detail`, `commands`, `outside`, `draw_detail`, `split_log`); `model::detail` stays as the text of a record with no ticket of its own (a milestone, a fix item)
ruling: properties card is 38 wide from 110 inner columns, else 28; why: at 80x24 the strip of five tabs needs the full width, so the card starts under it
ruling: the page behind is repainted in colour 239 for every cell outside the card; without colour, DIM
ruling: tests of the detail that cannot keep their text assertion (type changed): `the_screen_opens_and_refreshes_a_detail_from_its_own_repository` (ticket id, plus a milestone ticket's `Body::Text` against `show`), `enter_opens_the_detail_inside_the_frame...` (the question's id and title on the card, the page's frame and mark behind it), `a_detail_opened_in_a_project...` (crumb of the ticket; the body assertion returns in milestone 2), `ledger_draw_tests::enter_opens_the_detail_of_the_selected_row...` (the id on the ticket's screen)
next: milestone 2 tests

## Milestone 2
status: tests committed
surprise: tab_and_shift_tab_wrap_on_a_mission_ticket, the_current_tab_is_the_one_highlighted, a_mission_ticket_has_its_eight_properties_*, acts_from_a_ticket_write_what_the_pages_write pass before the milestone's code: the frame (milestone 1) already carries the tabs, the properties and the acts of the record; they guard that behaviour
surprise: the result line of an act carries the clock to the second; the test leaves the time out
next: milestone 2 code
counts: 15 new tests, 15 pass; the other four-eleven split is in the commit message of the tests
ruling: Activity shows the mission's own events as `log MIS-ID` prints them (name, actor, time, head), without the findings lines of a verdict; why: the mission asks for the events
ruling: a scroll bound is kept by the drawing (`Ticket.reach`, a Cell): only the drawing knows the room; keys pressed before any drawing scroll nowhere
ruling: `a` on a mission ticket answers its oldest open question by (asked_at, identifier) whether it blocks or not; why: DEC-0060 says "the mission's oldest open question"
ruling: Live follows the mission's latest live session (running or stale), as `logs MIS-ID` resolves it, reading the end of its log at each reading (500 lines kept)
next: milestone 3 tests

## Milestone 3
status: code committed
tests commit: 386c8ef   code commit: see git log
surprise: a drive cleaned with `drive clean` has its content ref deleted (DEC-0014), so `drive_history` gives no save for it; the checklist line "its History still lists its saves" holds only for a clone that fetched the Cleaned event and has not synced yet. The store's `append` refuses `Cleaned`, so that state is written with git in the test (as the store's own tests do)
ruling: History lists whatever `drive_history` returns, cleaned or not; a cleaned drive with no save left says "No save is kept"; why: reading is all the view may do, and the saves are what the store has
surprise: the_ticket_of_a_drive_reads_its_last_save_and_writes_nothing_nor_restores_it passes before the code (nothing reads yet): it guards the stop condition (no write, no restore)
next: milestone 3 code
counts: 13 new tests in the tests commit, plus 3 after the code (the checklist's drive with a/b/c.txt and d.txt, the 80x24 draw of each kind, a mission with sessions, a fix round and an open question), all pass
ruling: a note's links are listed in its body, the ones that open a ticket selectable with Up and Down and opened with Enter; a link to a drive opens the drive's ticket, a code link is text
ruling: the file of a drive tree is shown with line numbers, scrolled with Up and Down; Tab leaves it
ruling: the answer line of a question ticket is the line of the ticket (`Answer QST-0001...   (a)`), and shows what is typed while `a` is open on it, besides the status line that carries the confirmation
next: milestone 4, then the final checks and the report
