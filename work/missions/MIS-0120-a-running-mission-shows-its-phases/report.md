# Report, MIS-0120

## Summary

A running mission now shows its phases. `live::phases` builds one phase list from a mission's sessions. The mission ticket has a Phases tab drawn from `live::render`. Live keeps the last ended log. Mission cards name the phase and the merge round. All four milestones are done, with the tests committed before the code for each. The full workspace run passes on the last code commit (`notes/checks.md`).

## What was built

1. `live.rs`: `phases(sessions, merged, now)` is `history` (unchanged), then one `Running` phase per live session in identifier order, then `merge` when merged. `history`, `with_pending`, `render` and `elapsed` are untouched.
2. `view/ticket.rs`: `Kind::tabs(state)` puts Phases first for `running` and `review` and last for the other six states. `Ticket` keeps its tab list in a private field set at open and at each `reread`, and the ticket stays on the tab of the same name when the list changes. `MissionBody.merged` reads `branch_merged` for a `done` mission. `view/ticket_draw.rs`: `draw_phases` draws the lines of `live::render` after its two header lines. Glyphs are green, yellow, red or dim, the tail is dim, `with_pending` is applied for running, review and done, and an empty list says `No phase yet.`
3. `view/ticket.rs`, `ticket_draw.rs`: `Live` has `lines: Option<Vec<String>>` and `ended: Option<String>`. With no live session, `live_of` takes the newest session of `Snapshot::sessions`. The header is `<session> · <role> · ended · <how>`, dim, no spinner. An ended session with no log says so.
4. `view/pages.rs`, `view/draw.rs`: the corner of a card with a live session is `<role> <span>`. `MissionCard.merge_rounds` feeds `merge round M` at the end of the card foot and a pill after `round N` on the list row.

## Checklist

| Line | Test | Evidence |
| --- | --- | --- |
| `live::phases`, six cases | the five `phases_*` tests in `live.rs` `history_tests` | tests commit bb91388 failed 4 of 5 against the stub (the empty case passes by design); all pass after |
| `run`'s screen unchanged | existing `live.rs` tests and `tests/cli/run_screen.rs`, unmodified | cli 1050 passed |
| Tabs for the eight states, opening tab | `the_tabs_of_a_mission_ticket_put_phases_first_...`, `a_ticket_opens_on_its_first_tab_...` | pass |
| MIS-0002 rows equal `live::render` | `the_phase_rows_of_a_mission_in_review_are_the_lines_run_draws_for_the_same_sessions` | pass |
| Running, merged, held, draft | `a_running_mission_shows_its_running_phase_...`, `a_merged_done_mission_ends_with_its_merge_...`, `a_held_mission_shows_its_past_phases_...`, `a_draft_with_no_session_has_no_phase_yet` | pass |
| Review to done keeps Live | `when_the_state_of_the_mission_changes_the_ticket_stays_on_the_tab_of_the_same_name` | pass |
| Live after end, then new session | the four `live_*` tests | failed before the code (commit message of milestone 3), pass after |
| Preserved Live | `the_live_tab_follows_the_log_of_a_running_session`, `the_live_tab_says_so_when_no_session_runs` | pass (see ruling 1) |
| Corner `<role> <span>` | `a_card_with_a_live_session_has_its_phase_and_its_span_in_the_corner` | `coder 2m00s`, `reviewer 2h00m` |
| `merge round 1` on foot and row | `a_mission_with_a_merge_round_says_so_...`, `a_card_carries_the_merge_rounds_...`, `a_mission_with_no_merge_round_shows_no_merge_round_...` | the first two failed before the code; the third passes before on purpose (guards absence) |
| Corner whole at 120 and 140 | `every_mission_card_shows_its_corner_fact_whole_at_120_and_140_columns`, unmodified | passes after ruling 2 |
| fmt, clippy, tests | `notes/checks.md` | fmt clean, clippy clean, all tests pass |

## Rulings and things the reviewer must know

1. `ledger()` gives MIS-0004 an ended session (the session drive of ledger_tests.rs `drive`), so MIS-0004 there no longer says `No session is running`. `the_live_tab_says_so_when_no_session_runs` now uses `seeded()`, where MIS-0004 and MIS-0005 have no session. Same assertions, different fixture.
2. The mission's own note said the corner fits at 120 columns. It does not: `reviewer 2h00m` is 14 columns and a 17-column card gave 13. This is the second stop condition, but a drawing change fixed it without touching the test. In `draw_card` the corner may now start one column further left (`inner = width - 3`). The identifier gives way as before. The cost is that a full-width corner sits against the left border cell of the card by one column.
3. Existing tests changed for the tab order, as the mission listed, plus one it did not list: `the_mission_drive_tab_says_so_without_a_drive_and_with_an_empty_one` presses one more Tab for MIS-0002 (the second half, a draft, is unchanged). Only tab counts and expected tab lists changed.
4. A live stale session still counts as live on Live (`MIS-0002`), and its corner reads `reviewer 2h00m`, as the mission says.
5. With two live sessions the tail is drawn under each running phase, as `render` does.
6. `Live.lines` is now an `Option` so that no log anywhere is not an empty log.
7. `pages_tests::every_state` became `pub(super)` to be reused.

## Not done

Nothing from the mission.

## Notebook candidates

None.
