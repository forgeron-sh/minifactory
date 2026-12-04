# Contract, MIS-0120

One row per checklist line. Test names are in `live.rs` (`history_tests`), `view/ticket_tests.rs`, `view/pages_tests.rs`, `view/shell_tests.rs`.

| Line | Variants | Tests |
| --- | --- | --- |
| `live::phases`, six cases | none, exited 0, interrupted, stale, running, merged | `phases_of_no_session_is_empty`, `phases_gives_a_session_exited_0_as_done_and_one_interrupted_as_stopped`, `phases_gives_a_stale_session_as_lost_and_never_as_running`, `phases_ends_with_each_running_session_in_identifier_order`, `phases_of_a_merged_mission_ends_with_the_merge_after_the_past_phases` |
| `run`'s screen unchanged | existing `live.rs` tests and `tests/cli/run_screen.rs` | unmodified, in the full run |
| Tabs for each of the eight states, first tab | `MissionState::ALL`; MIS-0002, MIS-0001, MIS-0007 | `the_tabs_of_a_mission_ticket_put_phases_first_while_running_or_in_review_and_last_otherwise`, `a_ticket_opens_on_its_first_tab_phases_for_a_mission_in_review_overview_for_the_others` |
| Rows of MIS-0002 equal `live::render` | five rows, order, text | `the_phase_rows_of_a_mission_in_review_are_the_lines_run_draws_for_the_same_sessions` |
| Running, merged, held, draft | `●` with `running` and the last 3 log lines; `✓ merge` and no `○`; held with a past phase and no `○`; `No phase yet.` | `a_running_mission_shows_its_running_phase_with_the_last_lines_of_its_log`, `a_merged_done_mission_ends_with_its_merge_and_shows_nothing_to_come`, `a_held_mission_shows_its_past_phases_and_no_phase_to_come`, `a_draft_with_no_session_has_no_phase_yet` |
| State change review to done keeps Live | tab name and index | `when_the_state_of_the_mission_changes_the_ticket_stays_on_the_tab_of_the_same_name` |
| Live after the session ends, then a new session | exited 0, lost, no log, several ended | `live_keeps_the_log_of_the_session_that_ended_until_another_session_starts`, `live_of_a_lost_session_says_ended_and_lost`, `live_of_an_ended_session_with_no_log_says_so_under_its_header`, `live_shows_the_newest_ended_session_when_the_mission_has_several` |
| Preserved: running session log, no session | MIS-0001 running; MIS-0004 and MIS-0005 | `the_live_tab_follows_the_log_of_a_running_session`, `the_live_tab_says_so_when_no_session_runs` (on `seeded()`, see ruling) |
| Corner `<role> <span>` | MIS-0001, MIS-0002, merge head, queue, nothing | `a_card_with_a_live_session_has_its_phase_and_its_span_in_the_corner` |
| `merge round 1` on foot and row | board and list; none without | `a_mission_with_a_merge_round_says_so_on_its_card_foot_and_as_a_pill_on_its_row`, `a_card_carries_the_merge_rounds_of_its_mission_and_none_without`, `a_mission_with_no_merge_round_shows_no_merge_round_on_board_or_list` |
| Corner whole at 120 and 140 | unchanged test | `every_mission_card_shows_its_corner_fact_whole_at_120_and_140_columns` |

Rulings are in `notes.md`.
