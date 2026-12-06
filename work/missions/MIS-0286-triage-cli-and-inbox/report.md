# MIS-0286 report

Complete: 6 of 6 checklist lines covered. `cargo fmt` is clean. Clippy and the full suite are left to the CI. The tests of `minifactory-cli` pass except `events::tests::every_builtin_view_answers_on_an_empty_warehouse`, which needs the `duckdb` binary and fails the same on `origin/main`.

## What was built

**Milestone 1.** `minifactory ticket recommend <ID> accept --priority P | wontdo --reason R | duplicate <ID>` writes `TicketEvent::Recommended` as the acting role; the model refuses any role but the triage agent, and a ticket outside triage. The triage agent may run it (`cli.rs`). `triage.md` now names the command in step 4 and no longer asks a question that begins "Recommend"; the instructions version is 4.7.0 with its changelog entry.

**Milestone 2.**
- `ticket refuse <ID>` (human only) and `ticket duplicate <ID> <OTHER>` (the human's gate, passed by the triage agent where the policy lets it): the two commands the Inbox keys call.
- The Inbox row of a ticket in triage with a recommendation is still one row. Its short fact reads `recommended <advice> by <role>` and it waits for `confirm or refuse` (`status` says the same).
- Act table: `recommended` is a state of the table for a ticket in triage with advice. There `v` and `x` stay the human's own choice, `y` confirms and `n` refuses. Like every act they open the confirmation line, so `y` then `y` carries it out.
- `Act::ConfirmRecommendation` carries the advice the row showed. `ticket::confirm_in` re-reads the ticket and refuses when the advice is no longer that one, then runs the human's own `accept`, `wontdo` or `duplicate`.
- The ticket page (the detail of `show`) adds a line `recommended <advice> by <role>, <passage>`: waits for you, passes at once, or passes at the deadline of a `veto` unless the human refuses.

## Checklist, line by line

| Line | Proof |
| --- | --- |
| `ticket recommend` by triage writes, by a coder is refused | `tests/cli/tickets.rs`: `recommend_is_the_triage_agents_alone_and_writes_the_advice_on_the_ticket`, `recommend_duplicate_names_another_ticket_and_refuses_the_ticket_itself` |
| `triage.md` names the command, no "Recommend" question | `tests/cli/instructions.rs`: `the_triage_recommends_with_a_command_and_asks_no_question_for_it`; `instructions_version` |
| Inbox row names action and author, `y` accepts, `n` clears and records the refusal | `view::recommend_tests`: `the_row_of_a_recommended_ticket_says_what_is_recommended_and_by_whom`, `y_confirms_an_accept_through_the_humans_gate`, `y_confirms_a_wont_do_and_a_duplicate_as_the_advice_says`, `n_refuses_the_recommendation_and_the_ticket_stays_in_triage`, `y_and_n_do_nothing_on_a_ticket_with_no_recommendation`, `y_confirms_only_the_recommendation_that_was_shown`; CLI `refuse_is_the_humans_and_clears_the_recommendation_for_good`, `duplicate_is_the_humans_gate_and_links_the_other_ticket` |
| Ticket page shows the recommendation and the time it passes under `veto` | `the_page_of_the_ticket_shows_the_advice_and_the_time_a_veto_passes_it`, `the_ticket_page_shows_the_recommendation_and_its_policy` |
| fmt and the tests of the touched crate | see the opening paragraph |
| This report | this table |

## Touches widened

Under Ely's standing authorization, `crates/minifactory-cli/src/main.rs` (dispatch of the new commands) and `crates/minifactory-cli/src/view.rs` (the new test module) were added to the touches.

## Decisions where the mission left room

- `y` and `n` open the usual confirmation instead of carrying out at once, so they match every other act. If wrong: carry the act straight from `begin`.
- A confirmed accept uses the human's `accept`, which keeps the ticket's own priority; the recommended priority is not applied by the human's path (MIS-0284 already noted this).
- `ticket duplicate` and `ticket refuse` are new commands, needed so each key has a command equal to it (DEC-0028).

## Tests changed or removed

`instructions_version.rs` now asserts 4.7.0. No assertion was weakened.

## Tests removed

- `the_version_is_4_6_0_and_its_changelog_entry_stands_above_4_5_0` in `crates/minifactory-cli/tests/instructions_version.rs`: renamed to `the_version_is_4_7_0_and_its_changelog_entry_stands_above_4_6_0`, because the instructions moved to 4.7.0. The same three assertions hold for the new version.

## Dependencies

None.
