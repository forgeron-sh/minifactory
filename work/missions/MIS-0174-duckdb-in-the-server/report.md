# MIS-0174 report

## What was built

`minifactory-server` links DuckDB through the `duckdb` crate (1.20001.0, `bundled`, MIT) behind a cargo feature `warehouse`, on by default. The CLI does not depend on it. The new `warehouse` module opens `<project>/warehouse/raw/` and `<project>/warehouse/warehouse.duckdb` with one `events` table keyed on `(source, id)`; `Warehouse::insert` skips events already held and returns how many were new, `count` reads the total. `Project::create` makes both, and `Project::open` opens them, so a project made before this change gets its warehouse on its next start. One connection behind a lock is the project's only warehouse writer, apart from the state's writer, so telemetry never delays a mission's write. The thread-per-project job queue of the state writer is left to MIS-0175, which is the first slice that writes in volume.

The column holding the event time is `happened_at`: `at` is a reserved word in DuckDB.

## Build time

Clean build of `minifactory-server` tests with DuckDB bundled, on a 4 core cloud session: 16 min 2 s (`cargo test -p minifactory-server`, includes every other dependency). That is over the 10 minute line of the mission, but the mission's rule is about the CI machine. CI gets a step, "Build the server with DuckDB, timed", that prints the server's build time and fails if `cargo tree -p minifactory-cli` lists DuckDB. The numbers of CI's clean and cached runs are in the pull request's checks, and the decision to keep bundled or to link a prebuilt `libduckdb` follows them: this report does not make it. A prebuilt library could not be tried here because GitHub release downloads are blocked in sessions.

## Checklist

- `cargo tree -p minifactory-cli | grep -ci duckdb` prints `0`; CI repeats it and fails otherwise.
- Local gates, as the project asks: `cargo fmt` and `cargo test -p minifactory-server` (38 passed, including the four in `tests/server/warehouse.rs`). Clippy and the workspace tests are left to CI.
- The mission lists no test of the local engine that this slice makes false: the client side engine stays until MIS-0176.

## Tests

- `warehouse::a_project_is_created_with_its_raw_tier_and_its_database`
- `warehouse::an_event_sent_twice_is_held_once`
- `warehouse::the_events_are_still_there_after_a_restart`
- `warehouse::a_project_made_before_the_warehouse_gets_one_when_opened`

## Dependencies

`duckdb` (MIT), with `libduckdb-sys` and its Arrow stack under it; all permissive, no change to `deny.toml` was needed as far as the licences in `Cargo.lock` go, but `cargo deny` is not run here or in CI.
