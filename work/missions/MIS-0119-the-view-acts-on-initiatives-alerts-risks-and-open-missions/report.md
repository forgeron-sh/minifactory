# MIS-0119 report

The view now binds the acts of DEC-0098's Acts table. `v` activates a draft initiative, acknowledges a raised alert and accepts an open risk. `d` finishes an active initiative. `x` abandons a draft or active initiative, closes an acknowledged alert, and abandons a draft, ready, running, review or held mission that no live session works on. `h` holds a ready, running or review mission, and a done one whose merge is still to do. The act and its result go through the result panel of MIS-0118. Nothing outside `touches` changed.

## What changed
- `view/act.rs`: seven `Act` variants, with their command lines. `Act::run` calls the new `_in` functions.
- `initiative.rs`, `note.rs`, `mission.rs`: `activate_in`, `done_in`, `abandon_in`, `accept_in`, `acknowledge_in`, `close_in`, `abandon_in`. Each command and its `_in` share one body (the gate, the checks and the output are the command's; the command adds the unsent line, `Act::run` adds it for the view). The order of the command's own steps is kept: gate, identifier, store.
- `view/app.rs`: six new kinds, `Underway` among them. A mission's kind comes from its state in every place (Inbox, Home, Missions, ticket). A new `App::bound` removes `x` from a draft, held or underway mission with a `Running` session at the snapshot's read time, and `keys`, `begin` and `d_acts` all use it.

## Rulings
- As the mission says: `x` is bound on an acknowledged alert only. A mission's `x` follows `mission::live_session` (Running), not `snapshot.running`.
- Initiatives and notes take their kind from the ledger of the snapshot; only an alert (raised, acknowledged) and a risk (open) have keys.
- Milestone 3 needed no code of its own: the loop already carried an act and showed the panel, so the milestone 3 tests pass on the milestone 2 code. They fail on the milestone 2 tests commit's `app.rs`; see `notes/checks.md`.

## Existing tests changed (expectation of keys only)
`act_tests.rs` (`bound`, the raised alert and the draft initiative tests), `shell_tests.rs` (the draft initiative row), `ticket_tests.rs` (control column of the read-only test), as the mission lists. One more, not listed: `ledger_draw_tests::an_act_key_binds_only_the_record_it_names_on_each_ledger_page` (outside the mission's touches list, which does not name `ledger_draw_tests.rs`): the first row of Notes is the acknowledged ALR-0003, which `x` now closes, so that file's test tries `x` apart and asserts its confirmation. Reviewer: judge this edit.

## Checklist, with evidence (all in `view/act_tests.rs` unless said)
- Mission keys in each state from every place, live and stale session: `a_missions_keys_follow_its_state_and_its_live_session_wherever_it_is_picked`, `x_abandons_a_stale_mission_session_and_is_not_bound_under_a_live_one`, `a_done_mission_whose_merge_is_to_do_is_held_and_not_abandoned`.
- Initiative keys on the four initiatives: `an_initiatives_keys_follow_its_status_wherever_it_is_picked`.
- Note keys (alerts, risks, the other four types, `x` on a raised alert): `a_notes_keys_follow_its_type_and_status_wherever_it_is_picked`.
- Confirmation row and cancel: `each_new_act_asks_first_and_any_key_but_y_cancels_it`.
- `y` carries each act, whole panel, `drive` line, `unsent origin` and `next minifactory sync` with an authority: `y_carries_each_new_act_out_and_the_panel_holds_every_line_of_its_output` (with and without an authority).
- Record moved before `y` (nine cases: initiative activated, finished, abandoned; alert acknowledged, closed; risk accepted; mission abandoned; a live session started; INI-0002 `d` with missions under way): `a_record_that_moved_before_y_shows_the_commands_own_error_and_nothing_more_is_written`. It checks the panel is the command's one-line error and the refs are as the other command left them. It does not check the screen's row for the record changed: the loop's reread is the existing one, proved for a question by `an_act_on_an_item_that_moved_shows_the_commands_error_then_the_new_state`.
- Five agent roles, new acts and `h` on a running mission: `an_agent_role_is_refused_by_every_gate_with_its_message` (extended, Steward added); the command level: `each_new_act_is_refused_for_the_five_agent_roles_and_writes_nothing`.
- `h` holds ready, running and review with the state it came from: `h_holds_a_ready_a_running_and_a_review_mission_with_the_state_it_came_from`; no key on draft, held, problem, merged done, abandoned: the mission table test.
- Initiatives `d`: `on_initiatives_d_finishes_an_active_initiative_and_deletes_a_view_on_any_other_row`.
- Read-only and selector projects: `read_only_and_a_project_opened_from_the_selector_bind_none_of_the_new_keys`, and the existing ticket and four-page read-only tests.
- Existing behaviour unchanged: the existing DEC-0028 tests pass; `tests/cli` initiatives, notes and abandon pass unchanged.
- fmt, clippy, workspace tests: `notes/checks.md`. One failure under load in an unrelated harness test, which passes alone.

## Blocked
Nothing. A line of the mission that looks mistaken: milestone 3 asks each test to fail before the code, which holds against the milestone 2 tests commit and not against the commit just before the code (it is not separate code).
