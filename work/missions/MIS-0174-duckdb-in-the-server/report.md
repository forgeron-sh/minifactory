# MIS-0174 report

## What was built

Each project of `minifactory-server` has a warehouse under `<project>/warehouse/`, created by `Project::create` and opened by `Project::open` (so a project made before this change gets one on its next start). The server is its only writer: one `minifactory-events` `Writer` behind a lock, apart from the state's writer so telemetry never delays a mission's write. `Warehouse::append` validates and appends an event to the raw tier, `Warehouse::query` runs SQL against the `events` view, which already keeps one row per `(source, id)`, so a resent event is one event.

## A departure from the mission, and why

The mission and DEC-0106 ask for the `duckdb` crate, with a prebuilt `libduckdb` if the clean build passes 10 minutes. The crate was built first: a clean build of the server's tests took 16 min 2 s on 4 cores, and every slice's CI would pay it. The coordinator chose DEC-0106's last fallback instead, the `duckdb` binary on `PATH`, as `minifactory-events` runs it since MIS-0125. So the server links no DuckDB library, adds no dependency beyond `minifactory-events`, and `Cargo.lock` gains no package. CI installs the binary for the server's tests too. The `warehouse.duckdb` file of the mission is not written: the binary reads the raw files into an in-memory database on each call, and DEC-0106 says the database can always be rebuilt from the raw tier.

## Checklist

- Build time: the bundled build above (16 min 2 s clean, local) is the figure that decided the change; with the binary the server's build is unchanged.
- The CLI does not link DuckDB: it never did, and it still depends on none (`cargo tree` lists no `duckdb` crate anywhere in the workspace).
- Local gates: `cargo fmt` and `cargo test -p minifactory-server` (52 passed, with the binary 2.0.1 from the PyPI wheel). Clippy and the workspace tests are left to CI.

## Tests

- `warehouse::a_project_is_created_with_its_raw_tier`
- `warehouse::an_event_sent_twice_is_held_once`
- `warehouse::the_events_are_still_there_after_a_restart`
- `warehouse::a_project_made_before_the_warehouse_gets_one_when_opened`

No test of the local engine is made false: the client side engine stays until MIS-0176.
