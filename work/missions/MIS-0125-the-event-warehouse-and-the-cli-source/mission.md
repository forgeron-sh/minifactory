+++
id = "MIS-0125"
title = "Events: the CloudEvents envelope, an append-only local warehouse with a scrubber, `minifactory events query`, and the `cli` source"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0090", "DEC-0087", "DEC-0013", "DEC-0034", "DEC-0003"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0090-one-local-warehouse-of-raw-events-fed-by-declared-sources.md",
  "work/decisions/DEC-0087-telemetry-exact-counts-first-classified-signals-second.md",
  "docs/research/20-event-warehouse.md",
  "crates/minifactory-store/src/log.rs",
  "crates/minifactory-store/src/config.rs",
]
touches = [
  "crates/minifactory-model/src/event.rs",
  "crates/minifactory-model/src/event/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/schemas/**",
  "crates/minifactory-events/**",
  "crates/minifactory-cli/src/events.rs",
  "crates/minifactory-cli/src/events/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/Cargo.toml",
  "crates/minifactory-cli/tests/**/events*.rs",
  "Cargo.toml",
  "Cargo.lock",
  "deny.toml",
]
drives = []
+++

## Objective

The factory records phases, rounds and verdicts in the store's log (DEC-0003) and nothing else, and nothing can be queried across missions. After this mission every event has one envelope (CloudEvents 1.0 with the extensions of DEC-0090), defined and validated in `minifactory-model` with a registry of Minifactory's own types, each with a JSON Schema and a version suffix. A new crate, `minifactory-events`, appends events as JSONL, one file per writer per UTC day under the user's data directory, with no lock; masks secrets at the door; compacts a closed day into zstd Parquet; and answers SQL through DuckDB. Sources are declared in `sources.toml` in the user's configuration directory, and the first adapter, `cli`, turns the store's log into events. `minifactory events query <view | sql>` answers humans and agents, and `minifactory events ingest` runs the declared sources. Alert rules (`rules/alerts/*.toml`) are parsed and evaluated, and a fired or resolved alert is itself an event.

## Scope

**Out of scope.**
- The `checks` source: MIS-0130. The `claude-code`, `transcript` and `git` sources: MIS-0135. The `report` source: MIS-0143.
- The views Health, Cost and Production read: MIS-0139. This mission ships the views it tests with, and the directory they live in.
- Sharing aggregates between machines (DEC-0090 leaves it to a later decision).

**Accepted risks.**
- The scrubber misses secrets its rules do not match. Bounded by the warehouse staying local and outside the store (DEC-0090); a change to the scrubber can rebuild the warehouse from raw files.

**Review focus.**
- Two writers appending the same day at once: milestone 2.
- A value of the current environment longer than 8 characters reaching a file: milestone 2.
- The same `source` and `id` ingested twice counted twice: milestone 3.
- Compaction of a day whose row count does not match: milestone 4.

## Milestones

Each milestone is a commit, tests first.

1. **DuckDB, measured first.** Build the bundled `duckdb` crate in this workspace, measure the clean and the cached build time and the binary size, and write the figures in the report. If the cached build adds more than 60 s in CI or the licence check fails, use the `duckdb` binary through a process instead, and say so. Then the envelope in the model: types, validation, the registry and its schemas, no I/O.
2. **The write path and the scrubber.** One writer per process per day file, append only; the scrubber masks credential-looking keys, values matching gitleaks' rules (MIT) and environment values longer than 8 characters, replaces joinable identifiers by an HMAC, and counts what it masked in `scrubbed`.
3. **Sources and the `cli` adapter.** `sources.toml`, the adapter trait with its four steps (parse, scrub, wrap, append), deduplication on `source` and `id`, and the `cli` adapter over the store's log, tested by replaying a recorded log.
4. **Query, compaction, retention, alerts.** `events query` over views (SQL files kept with the instructions set) or raw SQL; nightly compaction of closed days to Parquet once the row count matches; the content tier dropped past 90 days with a new `recordedtime`; alert rules with two windows, `for`, `keep_firing_for`, `min_count` and a severity.

## Checklist

- [ ] An event missing `id`, `source`, `type` or `time`, or with a `type` absent from the registry and a Minifactory `source`, is refused by validation with the attribute named, shown by model tests.
- [ ] Every registered type has a JSON Schema file and a `.vN` suffix, shown by a test that walks the registry.
- [ ] Two processes appending 1,000 events each to the same day lose none and corrupt no line, shown by a test that counts and parses every line.
- [ ] An event whose payload holds `AWS_SECRET_ACCESS_KEY=...`, a GitHub token, or the value of an environment variable of 9 characters set by the test is written with those values masked and `scrubbed` counting them, shown by tests.
- [ ] Ingesting the same recorded store log twice adds its events once, shown by a test.
- [ ] `minifactory events query "select count(*) from events"` and a named view both answer on a fixture warehouse, shown by CLI tests; an unknown view name fails with the name and the views directory.
- [ ] A closed day becomes one Parquet file that DuckDB reads with the same row count, and a day whose count differs stays as JSONL with the mismatch logged, shown by tests.
- [ ] Past the content horizon, a compacted day keeps every envelope attribute, number and category and drops `data` text fields marked content, shown by a test.
- [ ] An alert rule fires after `for` and not before, does not fire under `min_count`, resolves after `keep_firing_for`, and each transition is an event, shown by tests with a fixed clock.
- [ ] The repository checks pass, `cargo deny` accepts the new dependencies, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output, and gives the DuckDB build measures.

## Notes for the coder

- Author's choice: a new crate rather than the store, because the warehouse is neither the model (no I/O) nor the git refs (DEC-0090: local, not in the store). The CLI depends on it; the model does not.
- ULID, zstd, Parquet and a gitleaks rule set are new dependencies: give each its reason in the report. No GPL, AGPL or LGPL.
- The user's data and configuration directories follow DEC-0013's existing helper in `minifactory-store/src/config.rs`; exists, reuse.
- Tests never touch the real data directory: every path comes from a parameter the test sets.
