# MIS-0185 report

The Tickets page and the page of each ticket type are built, with their boards, their views and the acts `v`, `l` and `x`. The mission has one milestone and one commit.

## What was built

Tickets (key `4`) is a board of six columns, Triage, Backlog, Shaping, Planned, In progress and Done, or a list with `t`. A ticket that is `won't do` is off the board, so a view that keeps one shows as a list, as Missions does for an abandoned mission (DEC-0081). Under Tickets the pages Bugs, Incidents, Risks, Debt, Tasks and Requests show only while Tickets or one of them is open (DEC-0076). Questions stays a slot with no page: MIS-0132 and MIS-0193 build it. Each page has its own selection, and one layout is shared and kept in `view.toml` under `[layout] tickets`.

The views are those of DEC-0084. Tickets has Open, Triage, Backlog, Active, Bugs, Requests and Closed, and filters on type, state and priority. A type page has Open and Closed and filters on state. The data lives in `view/tickets.rs`, the drawing in `view/tickets_draw.rs`, and the tickets reach the snapshot through `Ledger.tickets`.

The Inbox already listed the tickets in triage through `status`, after the questions, so it needed no change; a test now pins it.

The acts are a new `Record::Ticket` in the act table: `v` accepts a ticket in triage, `l` writes a mission that closes a backlog ticket, and `x` sets `won't do` on a ticket in triage or in the backlog, after asking a reason on the input line. `v` and `x` run `ticket accept` and `ticket wontdo` through new `ticket::accept_in` and `ticket::wontdo_in`, which take the store as the other `_in` functions do. The model only allows `won't do` from triage and backlog, so DEC-0082's "any open" is bound to those two states.

## Choices to know

- `l` cannot ask for a plan file, so `mission::new_closing_in` writes the draft from the ticket itself: its title and body, one milestone `Resolve <ticket>`, difficulty medium, model `sonnet`, and `closes` set. The human edits or validates it with `v` on the mission. `mission new` and this function share `write_plan`, so the checks are the same.
- The checklist says the Bugs page lists `DEF` and `ALR` only when opened from the Bugs view. I read it so: the Bugs view of Tickets keeps defects and alerts, and the Bugs page keeps defects only, since Incidents is its own page.
- Tickets, `won't do` and the other states appear in views under the field `state`, with the words of the model (`in_progress`, `wont_do`).

## Touches widened

Ely authorized widening the touches (message of 2026-12-05 21:43 UTC). Beyond `view/**`, this mission changed `crates/minifactory-cli/src/view.rs` (the module list), `src/mission.rs` (`new_closing_in` and `write_plan`) and `src/ticket.rs` (`accept_in`, `wontdo_in`). The mission's `touches` now lists them.

## Checklist, proof by line

- Tickets page columns, seven views, Bugs page and type pages shown only while open: `tickets_tests::the_board_has_the_six_columns_of_dec_0081_and_won_t_do_is_off_it`, `tickets_has_the_seven_views_of_dec_0084_and_a_type_page_has_two`, `the_bugs_view_keeps_defects_and_alerts_and_the_bugs_page_only_defects`, `type_pages_show_under_tickets_only_while_tickets_or_one_of_them_is_open` and the draw test `key_4_draws_the_board_with_its_columns_and_its_tickets`.
- `l` on a backlog ticket and `v` on a triage ticket: `l_on_a_backlog_ticket_writes_a_draft_mission_that_closes_it`, `v_on_a_triage_ticket_accepts_it`, `v_does_nothing_on_a_backlog_ticket`, `x_asks_a_reason_and_sets_wont_do`, `the_act_table_binds_v_on_triage_l_on_backlog_and_x_on_both`. The Inbox row: `a_triage_ticket_is_a_row_of_the_inbox`.
- Checks and code rules: `cargo fmt` and the tests of `minifactory-cli` ran here; clippy, deny and the product and architecture checks are left to the CI.

## Tests changed and removed

Changed because Tickets is now a built page with key `4`, a sidebar row and seven view pages: `pages_tests`, `shell_keys_tests`, `shell_tests`, `views_tests`, `preferences_tests` (the `tickets` layout line). `checks_tests` compared byte columns of a row that now has a different sidebar glyph, so it counts characters.

Tests removed: none.

`events::tests::every_builtin_view_answers_on_an_empty_warehouse` fails here only because the `duckdb` binary is not installed in this environment; it does not touch this change.

## After this mission

The note family still holds only `TRP`, `QST`, `RES` and `WAT` in the model's plan; this slice does not change the model. Follow-ups not cut: a Question page (MIS-0132, MIS-0193), and the GitHub issue shown on a ticket's card.

## Fix outside the touches

`main` did not compile the tests of `minifactory-model`: `change/runs.rs` built `MissionEvent::ChecksPassed` without the `route` field that another merged mission added. The CI of this PR failed on it, as the CI of `main` did before. One line, `route: None`, in a test, so the PR can go green. Two merged missions had also each added the same three methods to a test backend in `minifactory-server/tests/server/ticket_follow.rs`, so the duplicates are removed there too.
