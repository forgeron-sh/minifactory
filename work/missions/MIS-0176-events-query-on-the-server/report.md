# MIS-0176 report

## What was built, milestone 1

`events query <view | sql>` now runs on the server. The CLI resolves a view name to its SQL locally, since the views directory is the user's, and sends the SQL with the new `events/query` message of the protocol (`EventsQuery`, answered by `EventsTable`). The server runs it through the `duckdb` binary on a connection that is locked after the view `events` is created: external access is off except for the project's warehouse directory, and the configuration is locked, so an `INSERT`, a `COPY`, an `ATTACH` or a statement smuggled in after the wrapper's closing parenthesis fails and the files stay as they were. The call is wrapped in `select * from (...)` as before, which refuses a write at parse time too. A client's text must be one `SELECT` according to DuckDB's own `json_serialize_sql`, and no line of it may start with a dot, so no second statement, comment trick or dot command rides along. A query is killed after 30 seconds, or after the limit a test sets, and the refusal is one line (400).

The server compacts the warehouse of every project it opens, at start and then hourly: closed days become Parquet and content past the horizon is dropped (`Warehouse::compact`). This closes the gap MIS-0175 left: the identities already held now include the compacted days, so an old event sent again after its day became Parquet is a duplicate.

When the server records a run of the host's checks on a mission, it also writes one event for the run and one for each of its jobs, source `checks://server`, with the run number, head sha and mission. Only runs that changed are recorded on the mission, and only those are warehoused, so a repeated webhook adds nothing.

On the CLI, `events query` asks the project's server through the repository's connection (`minifactory.server` and the token). The local engine path is gone from `events.rs`: no `duckdb` call, no local compaction, no known-ids read, no local writer. `events ingest` was removed by the DEC-0110 sort on main meanwhile.

## Differences from the mission text

- `duckdb` is still the binary on the server's `PATH`, not a linked library (MIS-0174, the coordinator's instruction): the server's build time is unchanged. There is therefore no "clean and cached build time with DuckDB" to give.
- Files outside the touches, added to the mission: `crates/minifactory-cli/src/client/mod.rs` (the `events_query` method, the only way to the server), `cli.rs`, `help.rs` and `main.rs` (their text said "local warehouse", and the `ingest` verb goes), `crates/minifactory-server/src/warehouse.rs` and `checks_flow.rs` (named by the touches' `crates/minifactory-server/**`).
- The `cli` source was broken on main since MIS-0147: an entry's head is a sequence number now, and the adapter read it as a commit hash, so `events ingest` failed. `cli_source.rs` digests the entity and the head when the head is not a hash. Hash heads keep their old ids, so the golden test still holds.
- Events of the `checks` source use a `checks://` source, not `minifactory://`, so no type had to be registered in `minifactory-model` (outside the touches). Registering `dev.minifactory.checks.run.v1` and `job.v1` with schemas is a follow-up if the views want them validated.
- `crates/minifactory-cli/src/report.rs` is outside the touches and keeps its local write when no server is named, so `report` still never fails a session. It is the one place that still writes the machine's raw warehouse; moving it to the spool is a follow-up.
- Alert rules (`alert::evaluate`) no longer run anywhere: they ran in the local `ingest`. The library code stays. Running the rules on the server, from a rules directory of the project, is a follow-up.
- CI still installs `duckdb` for the CLI's job: the CLI's tests start an in-process server, which runs it. The CLI itself no longer calls it.

## After the review

Fixed: smuggled statements and dot commands (single-SELECT check, tests for a `COPY` into the warehouse's own directory and for `.shell`), the identities read under the writer's lock now have a time limit, and a raw file compacted between listing and reading no longer fails a batch. Left, as follow-ups: events of a replayed checks write are not recovered if the first attempt crashed between the state write and the warehouse append; `compact_every` has no stop; a client result is not size-capped; `events ingest` is no longer a command (DEC-0110): `events::ingest` stays as an internal function for the runner (MIS-0167) and is unused until then.

## Checklist

- A write is refused and changes nothing: `a_query_that_writes_is_refused_and_changes_nothing` (`cargo test -p minifactory-server`); over HTTP, `a_query_runs_on_the_server_and_a_query_that_writes_is_refused`; from the binary, `a_query_that_writes_is_refused_by_the_server_in_one_line`.
- A slow query is stopped with one line: `a_query_past_its_time_limit_is_stopped_with_one_line`.
- A run of 4 jobs gives 5 events once: `a_run_with_four_jobs_enters_the_warehouse_as_five_events_once`.
- Compaction and dedup across Parquet: `an_old_event_sent_again_after_compaction_is_held_once`.
- `git grep -n duckdb crates/minifactory-cli/src` finds nothing.
- Events sent to the server and queried through the binary, nothing kept on the machine: `events_sent_to_the_server_are_answered_by_it`. The built-in views answer on an empty warehouse: `every_builtin_view_answers_on_an_empty_server_warehouse`.
- Tests of the local engine made false: `every_builtin_view_answers_on_an_empty_warehouse` (CLI unit test) stays, since `check mission` refuses a removed test; it checks the views' SQL against the library, and `every_builtin_view_answers_on_an_empty_server_warehouse` adds the same through the server. The library's own tests of `Warehouse` stay, since the server uses that code.
- Clippy, the workspace suite and CI times are left to CI.

## Dependencies

No package added. `sha2` is already a dependency of `minifactory-events`.
