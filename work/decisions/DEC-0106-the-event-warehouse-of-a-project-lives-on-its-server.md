+++
id = "DEC-0106"
title = "The event warehouse of a project lives on its server, in DuckDB, with the server as its only writer; clients and runners send their events through the protocol, keep them in a local spool while offline, and `events query` runs on the server"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0090 sends everything the factory sees into one warehouse of raw events, read with DuckDB. It keeps that warehouse on each machine:

- DuckDB lets only one process write a database file. Several sessions writing at once can only append to files of their own, so the warehouse is append-only JSONL files that DuckDB reads.
- Raw telemetry in git refs would bloat every clone.
- A second machine therefore has its own warehouse, and the inspection (DEC-0091) sees only the machine it runs on. Sharing was left to a later decision.

MIS-0125 built it in `minifactory-events`, calling the `duckdb` binary, because the bundled crate costs about 16 minutes of clean build in CI.

DEC-0104 puts each project on a long-running server. On 2026-12-05 the human noted that DuckDB is simpler there. It is: one server process is exactly the single writer DuckDB wants, and every machine of a project already talks to it.

## Choice

**One warehouse per project, on the server.**

- The warehouse of a project is a DuckDB database in the project's directory (DEC-0104), written only by the server.
- The server keeps DEC-0090's raw tier as files beside it: JSONL per day, compacted each night into zstd Parquet once its row count is checked. The DuckDB database can always be rebuilt from them.
- The envelope, the registry of types, the scrubber, retention, views and alert rules of DEC-0090 are unchanged, and stay in `minifactory-events` and the model.

**Events travel through the protocol.**

- The CLI, the runners and the sessions they launch send their events to the server in batches, with the protocol's `events` message (DEC-0105). The server deduplicates them on CloudEvents' `source` and `id`.
- Scrubbing happens on the machine that saw the event, before it leaves, as DEC-0090 says: a secret never crosses the network.
- While the server cannot be reached, events go to a local spool, the JSONL files of DEC-0090, and are sent when it returns. A spool file is deleted once the server has acknowledged it.
- Check runs reach the server by GitHub's webhooks (DEC-0102), not by each machine pulling them.

**Reading.**

- `minifactory events query <view | sql>` sends the query to the server and prints its answer. The server runs it read-only.
- Health, Cost, Production, the clusters, the alerts and the inspection read one warehouse per project, with the events of every machine.

**DuckDB in the server.** The server links DuckDB through the `duckdb` crate, and only the server: the CLI keeps no DuckDB at all once its events go to the server. If the bundled build makes CI too slow for the server crate, the server links a prebuilt `libduckdb` of a pinned version; calling the binary stays the last fallback.

**What this amends.** DEC-0090: the warehouse is per project on the server instead of per machine; the write path is the server, not one file per writer; the check runs come by webhook. Everything else of DEC-0090 stands.

## Consequences

- The question DEC-0090 left open, sharing between machines, is answered by having one warehouse.
- The inspection and the alerts see the whole project, every machine and every runner.
- `minifactory-events` loses its call to the `duckdb` binary on the client side, and the CLI no longer needs DuckDB on its PATH.
- Raw telemetry leaves the human's machine, scrubbed. The server holds it, with DEC-0090's 90-day content tier; whoever runs the server can read it.
- A project's directory grows by a few megabytes a day per active human, which DEC-0104's backups carry.
- Offline, a machine's events wait in its spool; queries need the server.
