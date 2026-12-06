# Report MIS-0287

The five traps the first run of the guide found (MIS-0283) are lifted, in three milestones, each with its tests first.

## What changed

Failing jobs (milestone 1). When a job fails, the server counts the failed jobs of that mission and role since the last one that was done. On the third, and on every multiple of three, it writes a `Held` event on the mission as the policy, in the transaction of the job's end, with the reason `the coder job failed 3 times in a row` and the next command. The stored rules let the policy hold a mission, which only the human could before; nothing a client holds can write as the policy. A released mission therefore gets three more tries. On the runner side, `runner/pause.rs` makes a pool wait after a failed session, 5 seconds doubling up to 5 minutes, and forget it after a good session; `session::run` now returns the job's outcome so that `serve` can tell.

Cost after the end (milestone 2). `Session::apply` accepts `Costed` on an ended session and leaves the last heartbeat where the end put it; every other event is still refused. The runner writes the cost with its own token when the agent ended the session itself, since the job's token is spent then.

Say why, and the quiet warnings (milestone 3). `doctor` has an `agent` line that fails when no pool runs the agent `claude`, and `runner start` says the same at once. The runner also reads the project's inbox when it claims nothing (once a minute) and repeats each `unmeetable` entry once, which covers a mission whose model no pool lists. The server accepts, from a job token, a drive batch that changes nothing (a pull) for any drive, and still refuses one that changes a file outside the job's mission, so the project drive no longer warns. A first try filtered the drives in the watcher; it broke `finish` tests that use a project-scoped drive and was dropped. `doctor` checks `origin` with `git ls-remote origin`, which a bare repository without `HEAD` passes. The guide (6.3, 6.4, 6.7, gaps) says what is now true.

## Checklist

- Three failed jobs hold the mission, a done job resets the count: `failures::the_third_failed_job_in_a_row_holds_the_mission_with_the_reason`, `failures::a_job_that_succeeds_between_failures_starts_the_count_again`.
- A pool waits longer after each failure and starts again after a good session: `runner::pause_tests` (5 tests).
- `doctor` and `runner start` name the missing agent: `doctor::tests::no_pool_running_the_agent_the_jobs_ask_for_fails_naming_it`, `runner::tests::a_machine_with_no_pool_of_the_agent_the_jobs_ask_for_is_told_so`; the inbox echo: `runner::tests::an_unmeetable_job_is_told_once_and_other_entries_never`.
- A pull of a drive outside the mission is accepted and a push refused: `failures::a_job_token_pulls_a_drive_outside_its_mission_but_writes_only_its_own`.
- `doctor` on a bare origin: `doctor::tests::a_bare_origin_with_no_head_is_reachable` with a real bare repository.
- `Costed` after the end: `session::tests::a_cost_is_recorded_while_the_session_runs_and_still_after_it_ended` and `failures::the_runner_records_the_cost_of_a_session_the_agent_ended_itself`.
- Tests of the touched crates (model, server `jobs` and `failures`, cli bins) pass except two that depend on the machine: `events::tests::every_builtin_view_answers_on_an_empty_warehouse` and `checks::a_run_with_four_jobs_enters_the_warehouse_as_five_events_once` need the `duckdb` binary, absent here. `runner::serve_tests::a_session_the_agent_ended_itself_is_not_ended_twice_and_still_gets_the_runners_log` failed once under the load of the full run and passed three times alone.

## Tests removed

Renamed, not lost: its last assertion, that a cost after the end is refused, is the behaviour this mission changes (trap 5). `a_cost_is_recorded_while_the_session_runs_and_still_after_it_ended` asserts the cost is kept after the end, the end and last heartbeat do not move, and a heartbeat after the end is still refused.

- `a_cost_is_recorded_while_the_session_runs_and_once_it_ends_no_more`: renamed to say what it now shows, since a cost is accepted after the end.

## Notes

The mission says the late cost comes from the session's own job token; it comes from the runner's own token, since the job's token is spent once the job is closed.

The runner's inbox read has no test against a real server, only the filter is tested. Not run end to end: a runner that hits the hold on a real agent. The touches were widened by me in `mission.md` before the work (the stored rules of the model were not listed: `crates/minifactory-model/src/stored.rs` and `crates/minifactory-cli/src/client/mod.rs`, added below).
