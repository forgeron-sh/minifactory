+++
id = "MIS-0154"
title = "Warehouse: one DuckDB warehouse per project on the server, events sent through the protocol from a local spool, events query answered by the server"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0106", "DEC-0090", "DEC-0104", "DEC-0105"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0106-the-event-warehouse-of-a-project-lives-on-its-server.md",
  "work/decisions/DEC-0090-one-local-warehouse-of-raw-events-fed-by-declared-sources.md",
  "crates/minifactory-events/src/lib.rs",
  "crates/minifactory-events/src/engine.rs",
  "crates/minifactory-events/src/write.rs",
]
touches = [
  "crates/minifactory-events/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/events.rs",
  "crates/minifactory-cli/src/events/**",
  "crates/minifactory-cli/tests/**",
  "Cargo.toml",
  "Cargo.lock",
  "deny.toml",
  ".github/workflows/ci.yml",
]
drives = []
+++

## Objective

Today each machine keeps its own warehouse (MIS-0125): JSONL files per writer and day, read by the `duckdb` binary on `PATH`. After this mission, for a server project, the warehouse lives in the project's directory on the server (DEC-0106), with the server as its only writer, in DuckDB linked into `minifactory-server`. The CLI scrubs and wraps each event as today, writes it to a local spool, and sends the spool in batches with the protocol's `events` message; the server deduplicates on `source` and `id` and acknowledges, and the spool file is deleted. `minifactory events query` sends the query to the server, which runs it read-only. Git-refs projects keep the local warehouse unchanged.

## Scope

**Out of scope.**
- New sources beyond those MIS-0125 built.
- Check runs by webhook into the warehouse: they arrive with MIS-0151's webhooks; this mission records them as events if MIS-0151 is merged, and leaves a note if not.
- The views and alerts of later missions: they read the same SQL, now on the server.

**Accepted risks.**
- Offline, queries on a server project fail with one line; events wait in the spool.
- Raw telemetry, scrubbed, is held by the server's operator (DEC-0106).

**Review focus.**
- An event sent twice after a cut connection counted twice: milestone 2.
- A secret leaving the machine because scrubbing moved to the server: milestone 2.
- A query that writes: milestone 3.
- The CLI's build gaining DuckDB: milestone 1.

## Milestones

1. **DuckDB in the server, tests first.** `minifactory-server` links DuckDB through the `duckdb` crate behind a cargo feature it enables by default; the CLI does not depend on it. Measure the clean and cached build in CI; if the clean build of the server passes 10 minutes on the CI machine, link a prebuilt `libduckdb` of a pinned version instead, and say which in the report. The project's directory gains `warehouse/` with the raw tier and `warehouse.duckdb`.
2. **Sending events, tests first.** The protocol gains `events` (a batch of envelopes) and its acknowledgement. The server's writer for the warehouse, one per project, deduplicates on `source` and `id` and appends. The CLI's write path for a server project writes to a spool under the user's data directory, after scrubbing, and a sender thread ships closed spool files and deletes them once acknowledged.
3. **Queries on the server, end to end.** `events query <view | sql>` on a server project sends the query; the server runs it on a read-only connection with a time limit and returns rows. Nightly compaction of DEC-0090 runs in the server. Every existing test of `minifactory-events` passes on git-refs projects.

## Checklist

- [ ] `cargo tree -p minifactory-cli` lists no `duckdb` or `libduckdb-sys`, shown in the report.
- [ ] A batch sent twice after a cut acknowledgement is stored once, shown by a server test.
- [ ] An event carrying a value that matches a scrubber rule leaves the machine masked, shown by a CLI test that inspects the bytes the server received.
- [ ] Events written while the server is unreachable stay in the spool and arrive in order when it returns; the spool is empty afterwards, shown by a CLI test.
- [ ] `events query` with an `INSERT`, `COPY` or `ATTACH` is refused by the server and changes nothing, shown by a server test.
- [ ] A query running past its time limit is stopped with one line, shown by a server test.
- [ ] Events from two clients of the same project are answered by one query, shown by a CLI test with two data directories.
- [ ] On git-refs projects, every existing test of `minifactory-events` and of `events` in the CLI passes unchanged, shown by `cargo test`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output, and gives CI's clean and cached build times of `minifactory-server` with DuckDB.

## Notes for the coder

- Read the reports of MIS-0125, MIS-0146 and MIS-0149 first, once merged.
- Why `engine.rs`: it is how the warehouse runs DuckDB today, as a binary; the server replaces it for server projects only.
- Author's choices: the scrubber stays on the client (DEC-0106), so the server never receives a secret it would have to forget. A separate writer per project for the warehouse, not the state's writer, so telemetry never delays a mission's write.
- Tests made false: none expected on git-refs projects.
- Stop condition: if neither the bundled nor a prebuilt DuckDB builds on the CI machine within DEC-0099's job, stop and give the measures.
