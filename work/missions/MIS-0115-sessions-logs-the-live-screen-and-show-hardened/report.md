# Report MIS-0115

Complete: 12 of 12 checklist lines covered; format, lint and tests pass on 9a126f4 (record in `notes/checks.md`).

## What was built

1. `logs.rs`: `LineBuffer` and `write_pieces`; each copier writes complete lines, and the full 64 KiB pieces of a line that goes on, under the log's lock; the rest when its stream closes. `follow_from` stops on an ended, lost or stale session (state by `Session::state` at the reader's clock), warns once on a stale one, writes nothing to the store.
2. `Session::round: Option<u8>` and `with_round` (model); `Recorder::start` records the mission's round; `in_lineage` counts a fixer by it when recorded, else keeps the guess; `show` has a `round` line and field only when recorded.
3. `drive::SaveClass`, `save_class`, `save_folder_classed`; `run.rs` `SaveCause` and `SaveWarned` (one warning per drive and class, cleared by a successful save); the recorder keeps the folders it made read-only and makes them writable when the session ends.
4. `live.rs`: `Screen` does not write a frame whose rendered lines equal the last; `clip` cuts by display columns (`unicode-width` 0.2, direct dependency, already in `Cargo.lock`); `Screen::stop`. `orchestrate.rs`: `redraw` draws the running phase only once its session is recorded; `run_one` and `step_one` call `stop` on a stop.
5. `read.rs`: `mission_rows` and `mission_row_lines`; the human `show` of a mission has the four rows, plain and JSON unchanged.

## Checklist

| line | tests | evidence |
| --- | --- | --- |
| log by whole line | `logs/tests.rs`: `a_stdout_line_written_in_pieces_is_never_cut_by_stderr_lines`, `a_last_line_without_a_newline_is_in_the_log_after_the_session`, `a_line_of_200_kib_is_in_the_log_whole_and_in_order`, `what_is_ready_is_the_complete_lines_and_the_rest_waits_for_its_newline`, `a_line_over_64_kib_is_ready_in_full_pieces_and_the_rest_waits`, `a_write_is_made_in_pieces_of_at_most_64_kib` | the first, the two LineBuffer and the pieces tests failed before the code; the last-line and 200 KiB tests passed before (preserved behaviour) |
| `logs -f` stale / running | `tests/cli/logs.rs`: `follow_on_a_stale_session_prints_its_lines_warns_once_and_returns` (within 5 s, one warning, store head unchanged, no end), `follow_prints_what_a_stale_session_appended_before_it_returned`, the existing running-session test | both stale tests timed out on the old code |
| round recorded | `session/tests.rs::round::*` (3), `run/tests.rs` (3 lineage tests, including the merge round after round 3 with a fallback of round 2), `run_resume.rs::a_session_records_the_missions_round_and_show_says_so` and `a_session_recorded_without_a_round_shows_none` | the round, builder, lineage-by-round and show tests failed before |
| one warning per cause | `run/tests.rs`: `a_save_refused_again_for_the_same_kind_of_cause_warns_once`, `a_refusal_of_another_class_or_of_another_drive_warns_again`, `a_refusal_after_a_save_that_succeeded_is_new` | failed before (stub warned every time) |
| drive folders | `run_sessions.rs`: `a_coder_or_a_fixer_session_finds_the_initiatives_drive_read_only_and_saves_nothing` (read-only seen by the agent, writable after), `a_later_session_finds_the_earlier_ones_drive_read_only_unwatched_and_unchanged`, new `a_fixer_launched_after_a_reviewer_gets_the_drive_writable_and_saves_it` | the two changed tests failed before; the fixer test passed before (NB-0225's path already held; it guards it) |
| live screen unit | `live.rs`: `a_frame_drawn_again_unchanged_is_written_once`, `a_frame_that_changed_is_written_in_place_of_the_last`, `a_frame_after_the_screen_was_finished_is_written_even_when_equal`, `a_line_of_double_width_characters_takes_at_most_the_columns`, `clip_counts_a_wide_character_as_two_columns_and_never_splits_one` | the first, the width and the clip tests failed before |
| pseudo-terminal | `run_screen.rs`: `a_launch_refused_after_the_plan_never_shows_the_coder_as_running`, `a_stop_before_any_launch_draws_the_history_and_the_stop`, `a_stop_has_one_blank_line_before_its_cross_line`, `a_stop_after_a_session_has_one_blank_line_before_its_cross_line`, `a_stop_of_a_draft_draws_the_mission_and_the_stop`, `two_missions_show_each_title_line_once_in_each_frame` | all failed before except the two-mission test, which passed: NB-0221 closed `obsolete` naming it |
| human `show` | `read.rs`: `human_show_of_a_mission_aligns_its_four_fields_in_one_column`, `..._dims_the_names_and_not_the_values`, `the_plain_and_json_show_of_a_mission_keep_their_lines_and_fields` (passed before: plain and JSON unchanged), inline `a_mission_without_the_fields_shows_none_and_null`, `forms.rs::show_of_a_mission_in_the_human_form_is_the_board_then_its_fields` | the aligned and dim tests failed before |
| notes | `grep -H '^status\|^disposition'` over the eleven: fixed, except NB-0203, NB-0212, NB-0221 `obsolete`; each disposition names MIS-0115, NB-0189 and NB-0203 also DEC-0053; NB-0226 untouched | see the run in this session |
| preserved behaviour | whole workspace passes; the tests changed are those the mission lists: the two `run_sessions.rs` tests (read-only after the run became read-only seen by the agent and writable after), `forms.rs` show test and the inline `read.rs` test (the four rows), the setup of the running-follow test in `logs.rs` (session started now; assertions unchanged), and the `Session` literal of `live.rs` (`round: None`) | `git diff --stat 4bea6b4` lists only files of `touches` and this folder |
| fmt, clippy, tests | `notes/checks.md` | 706 + 1039 + 724 + 425 + 4 passed, 0 failed, 1 ignored (the existing one) |
| report | this table | |

## Rulings and doubts

- A line over 64 KiB is written in 64 KiB pieces as it grows, so the other stream can come between two of its pieces: this is the accepted risk of the mission, not a defect. A line under 64 KiB is always whole.
- `Screen::stop` and `run_one`: the queue of `orchestrate` does not call `stop`; its output is the summary lines, and the mission mentions `run`.
- The running-follow test in `logs.rs` had a 1970 start, stale by the new rule; its setup changed, no assertion.
- The first tests commit of milestone 2 had a wrong assertion about `list sessions` rows (they are JSON lines); it is corrected in the code commit of that milestone.
- `/usr/bin/time` does not exist in this sandbox; the wall time is from `date`.

## Notebook candidates

None.
