# MIS-0187 report

## What was built

The model gains three small pure parts under `change/`. `logs` strips ANSI escape sequences, cuts a job's log into windows (from a line, or the end) of at most 500 lines, and finds the lines that failed. `runs` reads a mission's events into the runs of its change, each with what it led to: nothing yet, the review, a fix round with its items, or nothing at all when the failure came after the last round. A failure sends a run back by the `ChecksFailed` event that follows it with fix items.

The server gains `runs_flow` and three routes under `/p/<slug>`: `GET runs/<mission>/<run>/log?job=&start=&limit=` (the end of the log without `start`), `GET runs/<mission>/<run>/workflow`, and `POST rerun`. Each reads or asks the code host through three new `CodeBackend` methods (`job_log`, `workflow`, `rerun_failed`), and only for a run the mission recorded, so a job or run the mission never saw is a 404. `rerun` is refused (403) unless the token may act as the human and the actor is the human, which keeps a job's token out. The GitHub implementation lists the run's jobs to find the job id, reads the workflow path and head of the run, and reads the file at that head.

The view gains the Checks page under Build (count: runs running or failed) and a run opened over it with the tabs Graph, Logs, Sent back (only on a run that sent work back) and ci.yml. The graph is `workflow::layout` drawn as stages in columns with `needs` lines, a matrix job once per value, a skipped job greyed with its `if`, and a failed job in red with its first failing line. Logs are one frame with the jobs on the left, the job's name in the top border, its line count and state in the bottom border, failing lines in red; a running job's log is read again at each reading of the project. `r` on a failed run is the act `Rerun`; on any other run, or read-only, it only reads again. A mission ticket gets the PR and Checks tabs, and the Checks tab opens a run on Enter. A failed run that did not go back to a coder is an Inbox row, or a sentence added to the mission's row when the mission is already listed (a mission stopped in `problem` is).

## Differences from the mission text

- `rerun` is not a variant of `Command`. The client's queue resends commands after a lost connection and the cache matches on every variant; a rerun must be asked once, by a human, now. It is its own protocol type, `Rerun`, with its own route.
- The PR tab shows what the model writes for the host and what the store knows: title (from `change_text`), label, the host's number, state, and where the review stands. The host's own body, and its real label set, are not kept by the store, so they are not shown. Reading them from the host would be another server query.
- The view reads logs and the workflow file through the world of the loop (`World::fetch_run`), after each key, so the screen is drawn from data already read; the first draw of a tab says `reading the log`.
- A log is read as the host returns it (up to the 8 MB the server's request keeps) and windowed by the server, so a 50,000 line log never reaches a screen whole; the host is asked again for each window.

## Files outside the touches

Widening was authorized by Ely. `crates/minifactory-cli/src/view.rs` (the module list and the loop that carries out what a run asks), `crates/minifactory-cli/src/client/mod.rs` (three client methods) and `crates/minifactory-model/src/lib.rs` (exports). The touches now list them.

## Tests removed or changed

None removed. Changed because a page and two tabs were added: the sidebar tests (`pages_tests`, `shell_tests`, `shell_keys_tests`, which also renders at 21 rows instead of 20 since the sidebar has one more entry) and the three mission tab tests of `ticket_tests`, which now expect PR and Checks after the tabs they had.

## Checklist

- **Checks page, count, strip.** `view::checks_tests::the_page_lists_runs_newest_first_counts_the_running_and_failed_and_strips_the_jobs`.
- **Logs frame, red failing line, no raw escape.** `the_logs_frame_names_the_job_counts_its_lines_and_shows_no_raw_escape` and `a_failing_line_is_red_and_the_others_are_not`; the model's `change::logs` tests cover the escapes and the 50,000 line window.
- **Sent back only on a run that made a fix round.** `sent_back_shows_only_on_a_run_that_made_a_fix_round`.
- **`r`.** `r_reruns_a_failed_run_refreshes_a_passing_one_and_only_refreshes_when_read_only` shows the key produces the act `Rerun` (and `Reread` otherwise). That the act reaches the code host's rerun is shown on the server side, `tests/server/checks.rs`, `a_job_token_cannot_rerun_and_a_human_can`, whose fake records the run. No test runs the act through a store on the client end.
- **Inbox.** `a_run_whose_failure_found_no_round_is_in_the_inbox_and_one_sent_back_is_not`.
- **Server.** `a_log_window_and_the_workflow_are_served_from_the_recorded_run` (window, tail, workflow, 404 for an unrecorded run or job) and `a_job_token_cannot_rerun_and_a_human_can` (403 for a runner token, 204 for a human's).
- Also: the graph (`the_graph_shows_stages_...`), the workflow frame, a running job's log read again, the PR and Checks tabs.
- **Gates run here.** `cargo fmt`; `cargo test -p minifactory-model` (change tests), `-p minifactory-server` checks tests (the three warehouse tests need `duckdb` on PATH and fail here as before), `-p minifactory-cli` (695 passed, the same duckdb test failing); clippy with `-D warnings` on the four crates printed nothing.

## Not proven here

No test calls GitHub: the three new GitHub calls (jobs of a run, workflow file at the head, rerun of failed jobs) follow the documented shape and are exercised only through the fake. A manual run on a scratch repository is still to do.

## Fix round

The one-pass review asked for three changes, made: the server refuses a rerun of a run with no failed job (`only_a_failed_run_is_run_again`), the graph's coordinates use saturating arithmetic, and a tab in a log becomes spaces. A rerun's link between the view's act and the client call stays untested on the client end, as said above; jobs of a matrix that share a name read the first one's log.
