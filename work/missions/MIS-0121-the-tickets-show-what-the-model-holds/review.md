# Review, MIS-0121

Reviewed head: 6568bb0 (branch mis-0121, base f9adbe3).
Verdict: **valid**.
Blocking findings: none.
Chores: none.

## Checks (DEC-0093)

Case applied: the head differs from the recorded commit f506262 only by `report.md` and `notes/checks.md` (`git diff f506262 HEAD --stat`: 2 files), the record is complete, so the full suite was not rerun.

- `cargo fmt --all --check`: exit 0.
- `cargo clippy -p minifactory-cli --all-targets -- -D warnings`: exit 0.
- `cargo test -p minifactory-cli --bin minifactory view::ticket -- --test-threads=2`: 77 passed, 0 failed (42.9 s for the whole filter).
- `view::ticket_facts_tests`: 23 passed (13.3 s for all, no test near 10 s); `time::` 2 passed; `every_kind_of_ticket_draws_its_title_and_its_tabs_at_80_by_24` passed.

Tests before code: each milestone has a tests commit (fa796d6, 7a3ae02, 4554b90, 3013483) before its code commit (6383ec9, b6d8daa, 710ff8c, f506262). Every touched file is in `touches`. No dependency added. Edits to existing tests are the ones the mission's "Tests this mission makes false" lists, and none weakens an assertion.

## Checklist

| Line | Covering test |
| --- | --- |
| Touches and Decided cards, `none` | `a_mission_ticket_lists_its_touches_and_its_decided_decisions_in_two_cards`, `a_mission_with_no_touches_and_no_decision_says_none_in_each_card`, the `none` count 7 in `a_mission_ticket_has_its_eight_properties_...` |
| `held:` row, none on running | `a_held_mission_shows_why_after_its_state_and_a_running_one_shows_no_hold` |
| Problem: verdict row, Blocking | `a_mission_in_problem_shows_its_last_verdict_and_its_findings_first_in_the_overview`, `one_finding_is_said_in_the_singular_and_none_says_the_last_verdict_kept_none` |
| Activity in sentences | `the_activity_of_a_mission_is_in_sentences_newest_first_with_the_time_and_the_commit` (orders by row and checks `sentence  time  commit7`, no `review_requested`) |
| 14 sentences, fix-round rule | `the_sentence_of_each_event_of_a_mission_log_is_the_one_of_the_table` |
| `readable` | `time::tests::readable_dates_drop_the_seconds` |
| Session rows and order | `a_session_ticket_shows_its_facts_in_order_with_readable_dates`, `an_ended_session_...`, `a_resume_of_an_agent_session_no_session_has_names_the_agent_id`, `a_session_without_round_agent_resume_drive_or_question_shows_none_of_those_rows` |
| Log and Drive tabs | `a_session_ticket_has_a_log_tab_and_a_drive_tab` |
| Enter, Esc, steward | `enter_on_the_log_of_a_session_opens_its_mission_and_esc_goes_back`, `the_steward_session_is_bound_to_the_project` |
| Gathers | `an_initiative_has_its_overview_gathers_and_missions_in_that_order`, `gathers_lists_each_linked_record_and_enter_opens_it_but_not_one_the_ledger_lacks`, `an_initiative_that_gathers_nothing_says_so` |
| Question rule and Links | `a_question_written_by_a_rule_shows_the_rule_and_its_links_and_enter_opens_one`, `a_question_with_no_rule_and_no_link_shows_neither_and_a_still_answers` |
| Note Links unchanged | `a_link_of_a_note_opens_the_ticket_of_the_record_it_names`, unchanged, passes (within the 77) |
| Drive bound to, caps, no lifetime | `a_drive_says_what_it_is_bound_to_by_its_scope_and_never_its_lifetime`, `a_drive_shows_its_caps_as_drive_caps_words_them` |
| 80 by 24 | `every_kind_of_ticket_draws_its_title_and_its_tabs_at_80_by_24`, passes |
| fmt, clippy, full test, report | `notes/checks.md` (full run at f506262, 0 failures) and the lines above; `report.md` maps each line |

## The coder's two calls

1. `wraps` flag on `Prop`: accepted. The new rows (`held: <reason>`, verdict, agent, resumed) are longer than the 28 to 29 text columns of the card. The mission accepts clipping of the agent id and says nothing for the others; wrapping loses no text, applies only to those rows, leaves every other row clipped, and sits in `touches`. It costs a line or two of height in the narrow card, which the mission's accepted risk on clipping at 80 by 24 already covers. Not a finding.
2. `ticket_draw.rs` beyond the named functions: accepted. `draw_props` returning its height is needed to stack the cards under it, `link_lines` is the extraction the mission asks for (one wording for note and question), `draw_card`, `mission_cards`, `bound_to`, `draw_gathers` are new functions for the new content. Same file, inside `touches`, and the mission's rule on hunks is advice for avoiding rebase conflicts, not a rule of `CLAUDE.md`. Expect conflicts with MIS-0119 in `draw_props` and `keys_of_ticket`, as the report says.

## What I tried to break

- Review focus 1 (verdict with fix items and findings): `sentence` tests fix items first, then findings, then neither; fix-round sentence wins. Holds.
- Focus 2 (steward): mission row reads `project`, `picks` is empty for a session with no mission, key line shows no `⏎`. Holds by test.
- Focus 3 (gathered link the ledger lacks, code link): `opens: None` is filtered out of the selection; tests cover both. Holds.
- Focus 4 (mission-scope drive no mission owns, caps absent): `bound to no mission` tested; `caps()` is used, so a name-derived cap shows. Holds.
- Focus 5 (tab lists): the old tests were changed as the mission lists, and `picks` for `Session` is limited to the `Log` tab, so Enter on the Drive tab does not open the mission and `is_log` no longer matches the Drive tab. Holds.
- Reading only: `wrap` cuts an overlong word, so the 36-character agent id wraps and is not lost.

## Notes

- The mission expects `acting()`'s MIS-0007 to show finding titles under `Blocking`, but its last verdict has no findings (the helper keeps findings only on round verdicts). The coder tests that case as `kept no findings` and builds a second mission with findings. The checklist line holds through that fixture. A note, since the mission text was wrong about its fixture.
- `bound to no initiative` and `bound to no session` are untestable through a store (the store refuses such drives); the match is exhaustive. A note.
- Process: no `minifactory view` or long process was started by me.

## Notebook candidates

None worth a note beyond those above, and the two the coder lists (steward ticket title ending in `of `; `Drive.lifetime` still stored and printed by the CLI).

## Notebook upkeep

No open note on the files this mission touched was provided.
