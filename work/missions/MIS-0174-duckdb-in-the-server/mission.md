+++
id = "MIS-0174"
title = "Warehouse: DuckDB linked into the server, one warehouse per project, build time measured"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0106", "DEC-0090", "DEC-0104", "DEC-0105", "DEC-0109"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0106-the-event-warehouse-of-a-project-lives-on-its-server.md",
  "work/decisions/DEC-0090-one-local-warehouse-of-raw-events-fed-by-declared-sources.md",
  "crates/minifactory-events/src/lib.rs",
  "crates/minifactory-events/src/engine.rs",
  "crates/minifactory-events/src/write.rs",
  "work/missions/MIS-0146-the-project-server/report.md",
  "crates/minifactory-server/src/project.rs",
]
touches = [
  "crates/minifactory-events/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "Cargo.toml",
  "Cargo.lock",
  "deny.toml",
  ".github/workflows/ci.yml",
]
drives = []
+++

## Objective

This mission delivers DuckDB in the server. It is one slice of the feature below, first written as one mission, MIS-0154, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0146 merged first.

The feature as a whole, of which this slice does only its own milestones:

> Today each machine keeps its own warehouse (MIS-0125): JSONL files per writer and day, read by the `duckdb` binary on `PATH`. After this mission the warehouse lives in the project's directory on the server (DEC-0106), with the server as its only writer, in DuckDB linked into `minifactory-server`. The CLI scrubs and wraps each event as today, writes it to a local spool, and sends the spool in batches with the protocol's `events` message; the server deduplicates on `source` and `id` and acknowledges, and the spool file is deleted. `minifactory events query` sends the query to the server, which runs it read-only. The check runs the server records by webhook (MIS-0127) enter the warehouse as events of the `checks` source. The client-side call to the `duckdb` binary goes (DEC-0109: there is no project without a server).

## Scope

**Out of scope.**
- The `events` message, the spool and its sender: MIS-0175.
- Queries on the server, the `checks` events and the removal of the client-side engine: MIS-0176.
- New sources beyond those MIS-0125 built, except `checks` (milestone 3).
- The views and alerts of later missions: they read the same SQL, now on the server.

**Accepted risks.**
- Offline, queries on a server project fail with one line; events wait in the spool.
- Raw telemetry, scrubbed, is held by the server's operator (DEC-0106).

**Review focus.**
- The CLI's build gaining DuckDB: milestone 1.

## Milestones

1. **DuckDB in the server, tests first.** `minifactory-server` links DuckDB through the `duckdb` crate behind a cargo feature it enables by default; the CLI does not depend on it. Measure the clean and cached build in CI; if the clean build of the server passes 10 minutes on the CI machine, link a prebuilt `libduckdb` of a pinned version instead, and say which in the report. The project's directory gains `warehouse/` with the raw tier and `warehouse.duckdb`.

## Checklist

- [ ] `cargo tree -p minifactory-cli` lists no `duckdb` or `libduckdb-sys`, shown in the report.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output, and gives CI's clean and cached build times of `minifactory-server` with DuckDB.

## Notes for the coder

- This slice comes from MIS-0154; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the reports of MIS-0125, MIS-0146, MIS-0147, MIS-0149 and MIS-0127 first.
- Why `engine.rs`: it is how the warehouse runs DuckDB today, as a binary; the server replaces it.
- Author's choices: the scrubber stays on the client (DEC-0106), so the server never receives a secret it would have to forget. A separate writer per project for the warehouse, not the state's writer, so telemetry never delays a mission's write.
- Tests made false: the tests of the local engine; list each in the report with the server test that replaces it.
- Stop condition: if neither the bundled nor a prebuilt DuckDB builds on the CI machine within DEC-0099's job, stop and give the measures.
