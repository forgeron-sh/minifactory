# Report, MIS-0121

All four milestones are done on branch mis-0121, tests commit before code commit for each. The full run is in `notes/checks.md`: fmt, clippy with warnings denied, and `cargo test --workspace` all pass.

## What was built

Milestone 1, the mission ticket. Under Properties two cards, Touches and Decided, with `none` when empty and `+N more` when rows do not fit; a card with under 3 rows of room is not drawn. A held mission has `held: <reason>` after its state and the hold's `next` is still the last row (MIS-0118 holds, so the stop condition did not trigger). A mission in problem has `verdict not valid · N findings` and a first `Blocking` section in Overview. Activity prints one sentence per event from `ticket::sentence`, a pure function over `Record<Mission, MissionEvent>` and the actor, matched exhaustively; `read::events_in` and the old `EventLine` are replaced by `mission_events` and a typed `EventLine`.

Milestone 2, the session ticket. `time::readable`; the property rows in the order of the mission; tabs Log and Drive; Enter on Log opens the mission, with `⏎ mission` on the key line (none for the steward).

Milestone 3, the initiative ticket gets a Gathers tab; the question ticket gets `rule <name>` and a Links section. Both ticket kinds use `read::link_views`, extracted from `note_view`.

Milestone 4, the drive ticket shows `bound to ...` and `caps ...` and no lifetime.

## Checklist to proof

- Touches and Decided cards, none rows: `a_mission_ticket_lists_its_touches_and_its_decided_decisions_in_two_cards`, `a_mission_with_no_touches_and_no_decision_says_none_in_each_card`, and the `none` count of 7 in `a_mission_ticket_has_its_eight_properties_in_order_and_none_where_a_value_is_absent`.
- Held row and no held row on a running mission: `a_held_mission_shows_why_after_its_state_and_a_running_one_shows_no_hold`.
- Problem: verdict row and Blocking: `a_mission_in_problem_shows_its_last_verdict_and_its_findings_first_in_the_overview`, `one_finding_is_said_in_the_singular_and_none_says_the_last_verdict_kept_none`.
- Activity of MIS-0007 in sentences: `the_activity_of_a_mission_is_in_sentences_newest_first_with_the_time_and_the_commit`; clipping: `a_line_of_activity_clips_its_sentence_and_keeps_the_time_and_the_commit_from_60_columns`.
- The 14 sentences, the fix-round rule for a verdict with both lists: `the_sentence_of_each_event_of_a_mission_log_is_the_one_of_the_table` (also the conflict with no path).
- `readable`: `time::tests::readable_dates_drop_the_seconds`.
- Session rows and order, unknown resume, absent rows: `a_session_ticket_shows_its_facts_in_order_with_readable_dates`, `an_ended_session_shows_when_it_ended_after_when_it_started`, `a_resume_of_an_agent_session_no_session_has_names_the_agent_id`, `a_session_without_round_agent_resume_drive_or_question_shows_none_of_those_rows`.
- Session tabs and Drive: `a_session_ticket_has_a_log_tab_and_a_drive_tab`.
- Enter and Esc, steward: `enter_on_the_log_of_a_session_opens_its_mission_and_esc_goes_back`, `the_steward_session_is_bound_to_the_project`.
- Gathers: `an_initiative_has_its_overview_gathers_and_missions_in_that_order`, `gathers_lists_each_linked_record_and_enter_opens_it_but_not_one_the_ledger_lacks`, `an_initiative_that_gathers_nothing_says_so`; the old initiative test now takes two Tabs to Missions.
- Question rule and links: `a_question_written_by_a_rule_shows_the_rule_and_its_links_and_enter_opens_one`, `a_question_with_no_rule_and_no_link_shows_neither_and_a_still_answers`; the note test `a_link_of_a_note_opens_the_ticket_of_the_record_it_names` is unchanged and passes.
- Drive: `a_drive_says_what_it_is_bound_to_by_its_scope_and_never_its_lifetime`, `a_drive_shows_its_caps_as_drive_caps_words_them`.
- 80 by 24: `every_kind_of_ticket_draws_its_title_and_its_tabs_at_80_by_24` passes unchanged.

## Rulings and things the reviewer must know

1. `acting()`'s MIS-0007 has a last verdict with no findings (its helper hands findings only to the round verdicts, where the model drops them). Its tests therefore cover `verdict not valid · 0 findings` and `The last verdict kept no findings.`; the case with findings uses a mission built in `ticket_facts_tests.rs` (`blocked`). Review focus 1 holds: a verdict listing fixes and findings gets the fix-round sentence.
2. The two new property rows `held: ...` and `verdict not valid · N findings`, and the `agent` and `resumed from` rows, do not fit one line in the 38-column card (29 characters of text). I added a `wraps` flag on `Prop` so they continue on the next line instead of being cut; the card grows by those lines. Other rows still clip. The verdict row therefore reads `verdict not valid · 2` then `findings` on the next line; the tests accept that.
3. With the `next` command and the two cards, a card often has room for fewer rows than the mission's text suggests: the `+N more` test is at 170 by 32 and shows 5 touches and `+7 more`.
4. Drive tickets of scope initiative or session with no initiative or session are refused by the store, so `bound to no initiative` and `bound to no session` are written (exhaustive match) but cannot be tested through a store; `bound to no mission` is tested.
5. `view/ticket_draw.rs` hunks beyond the named functions: a `wraps` field on `Prop`, `draw_card`, `mission_cards`, `bound_to`, `link_lines` (extracted from `note_lines`), `draw_gathers`, and `draw_props` now returns its height. Rebase conflicts with MIS-0119 and MIS-0122 are most likely in `draw_props`, `head_of` and `keys_of_ticket`.
6. The old Activity test was changed from the event name and actor to the time and 7-character commit, as the mission says; it passes before and after.
7. The steward and no-rule question tests pass before the code (they guard behaviour kept); noted in the commit messages.
8. The session ticket title for the steward still reads `Steward of ` with no mission name: outside this mission.

## Notebook candidates

- Give the steward ticket a title that does not end in `of `.
- `Drive.lifetime` is still stored and printed by the CLI though the view no longer shows it.
