# MIS-0212 report

## What was done

Milestone 1 adds nine SQL views for Production under `crates/minifactory-events/views/`, exposed as `minifactory_events::views::PRODUCTION` (name and SQL pairs, the shape `query::view_sql` takes as its built-in list). Each is one `SELECT` over the view `events`, so `events query <name>` and the server's read-only query accept it as it is.

- `production_line`: per station (queue, coding, checks, review, human), the missions, the median minutes, the first-try yield, what met it (holds, checks failed, sent back, contradictions) and the bottleneck (the longest median).
- `production_summary`: missions merged and started in 30 days, and the first pass yield.
- `production_output`, `production_lead_time`: merges a week and median hours from validation to merge, over 12 weeks, with the average of the last 4 weeks.
- `production_activity`: sessions a day over 12 weeks with the step 0 to 4 of the grid.
- `production_stoppages`, `production_answers`: what stopped a mission over 30 days with the hours lost, and who answered the questions.
- `production_time`, `production_missions`: the Gantt of shares by phase and each mission's minutes by phase.

A mission's phases are read from its events in order: each event opens a phase until the next one. A hold is a stoppage, not time at a station, and the wait for the host's merge is no station.

## Choices

- Views read `now()` and UTC days, so a view answers for the moment it runs. The tests build their fixture relative to the current day at noon UTC.
- A station's first try is read from the mission's events: queue and coding are right when no hold met them, checks when the first checks outcome is `checks_passed`, review when the first verdict is `valid`, and the human gate when no contradiction or conflict followed its request. A retry that passed counts against its station.
- Mission events are read from `data.event` and `data.record.event.<variant>`, the shape the `cli` source writes; question events from the `question.recorded` type.

## Checklist

- Fixture of 10 missions with known phases, medians, yields, bottleneck and first pass yield equal to the hand-computed values: `cargo test -p minifactory-events --test production_views`, tests `the_line_has_the_medians_yields_and_bottleneck_worked_out_by_hand`, `the_first_pass_yield_is_the_missions_merged_with_every_step_right_the_first_time`, `the_time_by_phase_is_a_share_of_the_minutes_of_the_line`. The hand computation is the table at the top of the test file.
- A step that failed once then passed counts against its station's first-try yield: `a_step_that_failed_once_then_passed_counts_against_the_first_try` (checks 0.8, review 0.9).
- Repository checks: `cargo fmt` and `cargo test -p minifactory-events` pass (9 new tests, all green); `cargo clippy -p minifactory-events --all-targets -- -D warnings` is clean. The rest is left to CI.

## Tests removed

None.

## Not done, for the next slices

The pages (MIS-0214), the cost and review views (MIS-0213), and the wiring of these names into the CLI's built-in views. The cost of stoppages and the check runs' own events (`checks://server`) are not read: the line's checks station comes from the mission's `checks_*` events.

## Known limits

- A hold met after a mission's first request for checks counts against no station's first try, and an open stoppage (no resume event yet) counts its hours up to now.
- The shared prefix of the views is repeated in each file because a view must be one `SELECT`; the tests run every view, so a copy that drifted would show in them.
- The mission's status was set to `ready` at the coordinator's request, as the thread's instructions asked.
