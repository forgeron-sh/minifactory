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
