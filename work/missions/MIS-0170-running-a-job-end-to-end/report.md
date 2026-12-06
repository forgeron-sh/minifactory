# MIS-0170 report

`minifactory runner start` now runs jobs. It reads `machine.toml`, `agent.toml` and `projects.toml`, finds the clone of each project the machine serves by the address its git config records, and loops over the pools of the machine. For each pool with a free slot (`Slots` of MIS-0243) it asks the projects in the weighted order of MIS-0169 (`Rotation`), claiming with an offer that holds that one pool, so the job that comes back belongs to the pool that asked for it. Each claimed job runs in its own thread as a session.

A session makes the mission's worktree in the clone, restores the mission's drives there (a drive the role may only read is restored read-only), and launches the agent of the pool with the job's model, the job's effort and the job's token. The model is the one Settings gave the job, else the first model of the pool. The environment holds `MINIFACTORY_TOKEN` set to the job token, so the stored human token is never in reach, plus `MINIFACTORY_ROLE` and `MINIFACTORY_SESSION`. The output of the agent goes to a file that becomes the session's log. The runner renews the lease every 60 s with the minutes of the session (tokens and cost are not known to it until MIS-0242 wires the OTLP receiver), saves a drive when its folder has been still for 5 s (DEC-0020) and once more when the agent ends, then ends the job with the session's end and log in one write.

The first SIGINT or SIGTERM stops claiming and lets the sessions end on their own, each ending its job normally. The second ends every session at once, kills its whole process group, and gives the job back: the server queues it again and ends its session as interrupted. A failure before the agent is launched also gives the lease back.

`[models]` is gone from `agent.toml`: a file that holds one is refused naming `minifactory settings`, and every role is judged launchable by the view's Project page when the file reads. `{effort}` is a new placeholder of the command and the prompt.

Server side: a job token can give its lease back (`POST /jobs/{n}/return`, `Work::GiveBack`), a leased job remembers its pool (migration 0011), and `GET /machines` lists the pools runners offered with the sessions leased on each. `machine show` reads that from each project server and prints each pool's slots, busy and free, with a warning for a server it cannot reach. The Settings page of the view has a Machines block with the same pools and their busy slots.

## Decisions taken

- The pool of a job is known to the runner because each claim offers one pool only; the server stores the pool name on the lease, so busy slots are counted per pool and not only per account.
- Giving a lease back ends the session as interrupted. The model refuses `Lost` on a session that still beats, and the runner that stops did not lose its session.
- The first signal lets a session finish and the job ends `done` or `failed`, rather than putting the job back: the work is not thrown away when the human only asked the runner to stop.
- The worktree is made by `add_mission_worktree` from the branch the clone has checked out. Fetching the mission's GitHub branch first is not done; it is for the coder's push of MIS-0241.
- A machine heartbeat that re-registers the pools while every slot is busy is not sent: a claim registers the pools, and nothing in the server reads their age yet. The notes of MIS-0169 asked for it; it needs a registration call on the server that is not part of this slice.

## Review

The one-pass review asked for two fixes, made in the fix round: the agent of a pool is looked up before the claim so no lease is held for an agent that cannot launch, and no claim is made once a stop was requested mid-round. The log file of a session now has a counter in its name, since two projects can hand out the same job number. Not changed: the busy count of two machines sharing one runner token and pool name is one row, as `register_pools` already keys it.

## Checklist

- The agent receives the model and effort of its job: `runner::serve_tests::the_agent_gets_the_model_and_effort_of_its_job_and_the_job_token_not_the_human_one` (args file reads `opus high coder of MIS-0001`). A `[models]` table is refused naming `minifactory settings`: `run::tests::a_models_table_is_refused_naming_settings` and `run::tests::readiness::a_file_that_still_holds_models_refuses_every_role_naming_settings`.
- A pool of 2 slots never runs more than 2 sessions at once: `runner::serve_tests::a_pool_of_two_slots_never_runs_more_than_two_sessions_at_once`, with ten sessions started and ended, 0.4 s each, the replay of the + and - marks peaks at 2. The test serves 10 queued jobs by making 10 missions ready.
- The environment holds the job token and not the stored one: the first test above compares the recorded `MINIFACTORY_TOKEN` with the human's token and with the runner's.
- A drive file written, then 0.3 s of quiet (the test's quiet time, 5 s by default), gives a save while the agent still runs, and the job ends `done` with the session's end `Exited { code: 0 }` and its log: `runner::serve_tests::drives_are_saved_when_writing_stops_and_the_job_ends_with_its_session_and_log`. The same test reads `machines()` mid-run and finds 1 busy slot.
- SIGTERM: the runner of the tests takes the same requests a signal gives (`Stop::request`, which the signal thread of `runner start` calls). One request lets the session end and its job is `done`, no process of the agent or its child remains: `a_first_request_to_stop_lets_the_session_end_and_leaves_nothing_running`. Two requests end the session now, the job is `queued` again, nothing remains: `a_second_request_ends_the_session_now_and_gives_the_lease_back`. The signal thread itself, which turns SIGINT and SIGTERM into `Stop::request`, is not covered by a test that sends a real signal to the binary.
- `machine show` and Settings: `machine::tests::show_prints_each_pool_with_its_busy_and_free_slots_when_the_servers_were_asked`, `view::factory_tests::the_settings_page_lists_the_pools_runners_offered_with_their_busy_slots` and the server's `jobs::the_pools_a_runner_offered_are_listed_with_the_sessions_busy_in_each` and `jobs::a_job_token_gives_its_lease_back_and_the_job_waits_again_with_its_session_interrupted`.
- `cargo fmt` is clean and the tests of `minifactory-cli`, `minifactory-server` and `minifactory-protocol` pass locally with the `duckdb` binary on `PATH`, except `debrief::each_ends_with_the_debrief_in_its_five_fields`, which reads `.claude/skills` and does not depend on this change. Clippy and the whole workspace are left to the CI, by the project method.

## Changed tests

- `crates/minifactory-server/tests/server/import.rs` and `crates/minifactory-cli/tests/cli/help.rs` follow the new schema version (11) and the new `runner` command.

## Tests removed

All of them tested the `[models]` table of `agent.toml`, which this mission removes. Their cases that still mean something are in `a_models_table_is_refused_naming_settings` and `every_role_can_launch_since_the_models_come_from_the_job`.

- `a_models_entry_that_cannot_be_used_is_refused_naming_its_key`: the table is no longer parsed, so no entry can be wrong.
- `a_reviewer_by_difficulty_can_launch`: a reviewer needs no entry to launch.
- `a_steward_entry_that_is_a_table_refuses_every_role_as_run_does`: the steward entry is gone.
- `each_missing_entry_alone_stops_that_role_only`: no entry is needed for any role.
- `every_entry_makes_its_role_launchable`: replaced by the test that every role launches without an entry.
- `models_entries_as_a_string_or_a_full_table_parse`: the table is refused now.
- `with_models_each_role_can_run_and_a_missing_entry_names_what_to_add`: replaced in `view/project_tests.rs` by `each_role_can_run_with_a_readable_agent_file_and_a_models_table_refuses_them_all`.
- `without_models_only_the_coder_can_launch_and_the_others_say_what_to_add`: without a table every role launches.

## Dependencies

No package is added. `signal-hook` (its iterator), `rustix`, `getrandom` and `tempfile` were already dependencies of the crate.
