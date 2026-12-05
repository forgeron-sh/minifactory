+++
id = "DEC-0090"
title = "Everything the factory sees enters one local warehouse of raw events, through declared sources and one envelope; every view, rate and alert is a query over it, and an alert is a rule in a file"
status = "accepted"
amended_by = ["DEC-0106", "DEC-0112"]
kind = "architecture"
+++

## Context

DEC-0087 (proposed) defines the signals of Health and one record for each. It does not say where the records live, how a new source joins, or what is kept. On 2026-12-04 the human asked for one entry point for everything the factory can observe. They named the sources: the CLI, the checks, the agents' tool, git, their own messages, the agents' own reports, and later outside sources such as GitHub issues, Sentry or the logs of the product in production. They want it modular, so anyone can add a source, and they want nothing missed: collect everything by default, decide later what to do with it.

`docs/research/20-event-warehouse.md` read how this is done:

- Honeycomb, Stripe's canonical log lines and Cloudflare Workers Logs keep one wide record per unit of work. Metrics, logs, traces and alerts are then queries over that one store.
- CloudEvents 1.0 is a standard envelope for such records. Its `source` and `id` together form a key that removes duplicates.
- The OpenTelemetry Collector, Vector and Fluent Bit declare sources as named instances of adapter types in a file.
- One million events a day take about 1.6 GB as JSONL, 89 MB as Parquet, and 80 MB in DuckDB.
- DuckDB lets only one process write a database file, and SQLite one writer at a time. Several sessions and check jobs writing at once can only all append safely to files of their own. That matches DEC-0034: one append takes no lock.

## Choice

**One envelope.** Every event is one JSON object on one line, with the CloudEvents 1.0 attributes:

- `specversion`;
- `id`, a ULID;
- `source`, the producer instance, such as `minifactory://cli/<host>`, `github-actions://<repo>/<run>` or `claude-code://<session>`;
- `type`, reverse-DNS and versioned by suffix, such as `dev.minifactory.mission.phase.ended.v1`;
- `time` and `recordedtime`;
- `subject`, the entity it is about.

It has these extensions:

- `project`, `mission`, `session` and `role`;
- `actor`: `human`, `agent`, `ci` or `cli`;
- `cliversion`, `instrversion` (DEC-0011) and `model`, so every event says what produced it;
- `scrubbed`, the number of values masked at ingest.

The payload goes in `data`, raw. A heavy payload goes in a blob named by `dataref`.

The model crate defines the envelope, its validation and the registry of Minifactory's own types. Each of these types has a JSON Schema and a version suffix: a breaking change is a new type, never an edited one. Payloads from other producers stay as they came, with the producer's version.

**Declared sources.** A source is a named instance of an adapter kind, declared in `sources.toml` in the user's configuration directory (DEC-0013):

| Kind | What it reads |
| --- | --- |
| `cli` | the CLI's own events: phases, rounds, verdicts, refusals, questions, gates, interrupts |
| `checks` | check runs and their jobs, pulled from GitHub with `gh` |
| `claude-code` | the agent tool's OpenTelemetry events (each tool call with its duration, decisions, compactions, errors, tokens and cost), through a small local OTLP/HTTP receiver in the CLI |
| `git` | commits, merges, reverts |
| `transcript` | the human's messages to agents, from local transcripts |
| `report` | the agents' own friction reports (DEC-0091) |
| `github-issues`, `sentry`, `http-logs` | outside sources, added when needed |

Every adapter does the same four steps: parse, scrub, wrap in the envelope, append. Adding a source adds an adapter and a line in the file, and touches nothing else. An adapter is tested by replaying a recorded input file and comparing what it writes.

**Collect everything; mask secrets at the door.**

- Nothing is filtered at ingest except secrets. The scrubber masks:
  - keys that look like credentials;
  - values matching gitleaks' rules (MIT);
  - any value of the current environment longer than 8 characters.
- An identifier that must stay joinable is replaced by an HMAC, not dropped.
- Retention has two tiers:
  - *content* (message text, tool output, transcript excerpts, blobs) is kept 90 days by default;
  - the envelope and every number and category are kept for the life of the project.

  Past the content horizon, compaction rewrites a day without its content and stamps a new `recordedtime`.

**Storage.**

- Writing: append-only JSONL, one file per writer per UTC day, under `events/raw/day=<date>/` in the user's data directory. No lock and no server.
- Reading: DuckDB over the files.
- Compaction: each night, a closed day becomes one zstd Parquet file once its row count is checked.
- Any cache can be rebuilt from the raw files. A change to the scrubber or to a schema can rebuild the whole warehouse.

**Local, not in the store.**

- The warehouse stays on the machine that saw the events, outside the git refs of DEC-0006. Raw telemetry would bloat every clone and publish every secret the scrubber missed.
- What must be shared is shared through records that already exist: missions, reviews, tickets, session logs (DEC-0039).
- The check runs reach each machine's warehouse by being pulled, not pushed.
- Sharing daily aggregates between machines is left to a later decision.

**Everything else is a query.**

- Health, Cost, Production, the clusters and the inspection (DEC-0091) read views: SQL files kept with the instructions set.
- `minifactory events query <view | sql>` answers humans and agents alike.
- A derived record cites the event ids it came from. Nothing derived is ingested a second time.

**Alerts are rules in files.** A rule in `rules/alerts/*.toml` has:

- a `name` and a `query`, returning a value per group;
- a `threshold`, a `window` and a minimum hold (`for`);
- `keep_firing_for` and `min_count`, so no rate is judged under N events;
- a `severity`: `inbox`, which reaches the human now, or `inspection`, which waits for the next one;
- an `annotation` that says what to read.

Rates use two windows, a long one to be sure and a short one to reset fast. Alerts go on symptoms the human feels:

- a mission blocked past N hours;
- check failures per day;
- fix rounds per mission;
- cost per mission past its budget;
- check time doubled.

Causes go to views and to the inspection. A fired or resolved alert is itself an event.

## Consequences

- DEC-0087's record becomes this envelope; its `name`, `value`, `source` and `reason` live in `type`, `data`, `source` and `data.reason`. DEC-0087's retention of transcripts (90 days) is this decision's content tier.
- DEC-0050's declared rules gain a sibling: alert rules read events, where DEC-0050's rules read tickets.
- One mission builds the envelope in the model crate. One builds the write path, the scrubber and `events query` with DuckDB, after checking what a bundled `duckdb` build costs; shelling out to the `duckdb` binary is the fallback. One mission per source after that, starting with `cli`, `checks` and `claude-code`.
- The warehouse grows by a few megabytes a day for one human. Compaction keeps a year under a few hundred megabytes.
- A second machine has its own warehouse, and the inspection sees only the machine it runs on until aggregates are shared.
