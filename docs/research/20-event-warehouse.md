# B. The event warehouse and pluggable sources

Research track for Minifactory's unified telemetry design. Date: 2026-12-04.

Source labels: **[vendor]** = the seller of the product describes its own product or method; **[standard]** = a specification or a project's own reference docs (CNCF, Google SRE workbook, SQLite, DuckDB); **[independent]** = a practitioner or third party with nothing to sell on this point; **[unverified]** = seen only in a search snippet or secondary source, not read on the primary page.

Repository context read for alignment (not research): DEC-0006, DEC-0034, DEC-0039 and DEC-0044 are `accepted` (records and session logs live in git refs under a store lock; one append takes no lock). DEC-0073 and DEC-0087 (Health, telemetry records) are `proposed`, so nothing below assumes them settled; it is written so it could serve them.

---

## 1. Wide events and "observability 2.0"

**What the movement claims.**

- Charity Majors frames "observability 1.0" as three pillars (metrics, logs, traces) in separate tools, aggregated at write time, so questions must be known in advance. "2.0" keeps wide structured events as the single source of truth and aggregates at read time; metrics, logs and traces are derived views of the same events, and SLOs are computed from the data you also query, so tools cannot disagree. Cost argument: 1.0 pays to store the same data several times; 2.0 stores once and controls cost by sampling. [vendor, Honeycomb co-founder] https://charity.wtf/2024/08/07/is-it-time-to-version-observability-signs-point-to-yes/
- Honeycomb's recipe for a wide event: when a unit of work enters a service, create a map pre-filled with what is known; add fields while the work runs; emit the whole map once when it ends or fails. One event per request per service; trace, span and parent IDs link them into a trace. A mature service carries "dozens to hundreds" of fields, about 100 typical. Metrics are rejected as the base because an aggregate answers one question and cannot be broken down later. [vendor] https://www.honeycomb.io/blog/structured-events-basis-observability
- Cardinality vocabulary: high cardinality = one field with many distinct values (user ID); high dimensionality = many fields per event. Honeycomb argues high-cardinality fields are the most useful during an incident and that metric stores price them prohibitively. [vendor] https://docs.honeycomb.io/concepts/high-cardinality/ and https://www.honeycomb.io/blog/cardinality-explained/ [unverified: read via search snippets]
- Counterpoint on cost: a Hacker News thread argues cardinality cost is the hidden reason wide events are not universal. [independent, unverified] https://news.ycombinator.com/item?id=39529775

**Stripe canonical log lines** (the same idea, older, from a user not a vendor of observability).

- One information-dense line emitted at the end of each request, beside ordinary logs: method, path, status, authenticated user and auth method, API key ID, rate-limiter outcome, total duration, database time, query count, allocations. [independent: Stripe engineering blog] https://stripe.com/blog/canonical-log-lines
- Lessons Stripe states: emit in an `ensure`-style block so the line survives failures, and make the logging code unable to fail the request; send asynchronously; stable field names matter because people build habits on them, so Stripe put the line under a protobuf schema to prevent breaking changes; the same lines go to Kafka, then S3, then Presto/Redshift for months of history, and even feed user-facing dashboards. Same URL.

**Practitioner guide (independent).**

- Jeremy Morrell lists the fields a wide event should carry: a `main=true` marker on the one span per unit of work; service name, environment, version, git hash, deploy time and age; instance and runtime; request route and params; user, org and auth; rate-limit state; counts and summed durations of database and vendor calls; timings of key segments on the main event, not only in child spans; error flag, type, message, and a stable `exception.slug` per throw site; one field per feature flag. Naming: lowercase dot namespaces (`user.id`), follow OTel semantic conventions where they fit, consistency first. Record `sample_rate` on every event. [independent] https://jeremymorrell.dev/blog/a-practitioners-guide-to-wide-events/
- Size figures from the same guide: about 1 million events per day stored as NDJSON ~1.6 GB, gzip ~102 MB, Parquet ~89 MB, DuckDB ~80 MB. [independent, author's own measurement, not reproduced here]

**Cloudflare Workers Observability** (structured logs as the event).

- Workers Logs collects invocation logs, `console.log` output, errors and uncaught exceptions; Cloudflare recommends logging objects rather than strings, because object keys become filterable fields while string concatenation only supports text search. Retention up to 7 days; 256 KB per log, larger is truncated and flagged `$cloudflare.truncated`; `head_sampling_rate` 0..1 keeps all logs of a sampled request. [vendor] https://developers.cloudflare.com/workers/observability/logs/workers-logs/
- The Query Builder (2025) has Visualizations, Invocations (logs grouped by invocation) and Events views, can derive p90 CPU and wall time from invocation logs, and saves named queries. [vendor] https://blog.cloudflare.com/introducing-workers-observability-logs-metrics-and-queries-all-in-one-place and https://developers.cloudflare.com/workers/observability/query-builder/ [partly unverified: read via search summary]
- Relevance: invocation log plus attached `console.log` objects is a canonical line per request; Minifactory's future Cloudflare source would ingest these as-is.

**ClickHouse / ClickStack and Axiom (columnar stores for raw events).**

- ClickStack bundles ClickHouse, a UI (formerly HyperDX), and a preconfigured OTel Collector with an opinionated schema; it claims to be schema agnostic and to keep request detail, custom attributes and business context together. No compression figure on the overview page. [vendor] https://clickhouse.com/docs/use-cases/observability/clickstack/overview
- ClickHouse TTL supports exactly the tiering Minifactory needs: column-level TTL (a column such as a raw body resets to default after N days while the row stays), row TTL delete, TTL with GROUP BY rollup into summary columns before deletion, and moves to colder volumes. [vendor docs] https://clickhouse.com/docs/guides/developer/ttl
- Axiom markets schema-less ingest, "no indexes", columnar object storage, 95%+ compression; its own performance docs warn that many unique fields bloat the schema and slow queries, that a field holding several types is less efficient, and that `_time` is the critical index. Lesson: schema-on-read is not free, field discipline still pays. [vendor] https://axiom.co/docs/reference/performance and https://axiom.co/ [unverified: via search summary]

**Schema-on-read vs schema-on-write, in one paragraph.** The 2.0 camp keeps events raw and decides structure at query time (Majors, Axiom); Stripe shows the opposite pressure: once people depend on field names, a declared schema is needed to stop breaking changes. Both hold: write raw, but give the envelope and the common fields a versioned schema, and let source-specific payload fields stay free. The CloudEvents `dataschema` attribute (section 2) is the standard hook for that.

---

## 2. Pluggable ingestion and the event envelope

**OpenTelemetry Collector.** [standard, CNCF]

- Receivers take data in (listen or pull); processors modify, drop or generate data in the order listed; exporters send it out (some write locally). Pipelines are declared under `service.pipelines` keyed by signal and optional name (`logs/ci`), each listing its receivers, processors, exporters. A receiver shared by pipelines is one instance fanning out; each exporter gets a copy; a processor used in two pipelines gets two independent instances. Shared synchronous calls mean one slow pipeline can stall others on the same receiver. https://opentelemetry.io/docs/collector/architecture/
- Transform processor: OTTL statements per signal with `where` conditions; functions such as `set`, `delete_key`, `replace_pattern` (mask a password in a command line), `keep_keys`; `error_mode` `ignore` (default, recommended), `silent`, `propagate`. Stable for logs, traces, metrics. https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/transformprocessor/README.md
- File exporter: newline-delimited OTLP JSON by default (readable back by the OTLP JSON file receiver), size-based rotation (100 MB default), `max_days`, `max_backups`, optional zstd, `group_by` a resource attribute into separate files. Alpha. https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/exporter/fileexporter/README.md

**Vector.** Sources, transforms and sinks form a DAG; each downstream component names its upstreams in `inputs` (wildcards allowed); a `route` transform exposes named outputs; backpressure propagates up to sources. [vendor docs, Datadog-owned open source] https://vector.dev/docs/reference/configuration/ and https://vector.dev/docs/introduction/concepts/ [unverified: concepts page returned 404 on fetch, read via search summary]

**Fluent Bit.** Input, parser, filter, buffer (memory or filesystem), router (tags and `Match` rules), output; everything is a plugin; processors attach to a single input or output and run in its thread. [standard, CNCF] https://docs.fluentbit.io/manual/concepts/data-pipeline

**Common shape across the three.** A source is a named, configured instance of a plugin type; routing is declared in config, not code; buffering sits between ingest and storage so a slow sink does not lose events. For one user on one machine, the buffer can be the append-only file itself.

**CloudEvents 1.0 envelope.** [standard, CNCF] https://github.com/cloudevents/spec/blob/main/cloudevents/spec.md

- Required: `id` (unique within the producer), `source` (URI-reference), `specversion` ("1.0"), `type` (reverse-DNS prefix recommended).
- Optional: `datacontenttype`, `dataschema` (URI of the payload schema), `subject` (what the event is about inside the source), `time` (RFC 3339).
- `source` + `id` must be unique per distinct event; consumers may treat repeats as duplicates. This gives idempotent ingest for free.
- Extension names: lowercase a-z and 0-9, start with a letter, 20 characters or fewer, never `data`.
- Documented extensions: https://github.com/cloudevents/spec/blob/main/cloudevents/extensions/README.md. Useful ones:
  - `recordedtime`: when this record was created, distinct from `time` (when it happened); gives bitemporal data and supports re-recording after a redaction or schema fix. https://github.com/cloudevents/spec/blob/main/cloudevents/extensions/recordedtime.md
  - `dataref`: claim-check pointer to a payload stored elsewhere (large or sensitive content). https://github.com/cloudevents/spec/blob/main/cloudevents/extensions/dataref.md
  - `dataclassification` (`public`, `internal`, `confidential`, `restricted`), `dataregulation`, `datacategory`; consumers that cannot honor a classification must reject the event. https://github.com/cloudevents/spec/blob/main/cloudevents/extensions/data-classification.md
  - Also distributed tracing (`traceparent`), sequence, severity, sampling rate, expiry time (names only read on the index page).

**OTel log data model.** [standard, stable] https://opentelemetry.io/docs/specs/otel/logs/data-model/ Fields: `Timestamp` (source clock), `ObservedTimestamp` (collector clock), `TraceId`, `SpanId`, `TraceFlags`, `SeverityText`, `SeverityNumber` (1..24), `Body` (string or structured), `Resource` (who produced it), `InstrumentationScope`, `Attributes`, `EventName`. A record with a non-empty `EventName` is an Event, and the name should uniquely identify the event's structure. Mapping to CloudEvents: `EventName` ~ `type`, `Resource` ~ `source`, `Timestamp` ~ `time`, `ObservedTimestamp` ~ `recordedtime`.

**Claude Code's OTel output (a first source).** [vendor] https://code.claude.com/docs/en/monitoring-usage

- Enabled with `CLAUDE_CODE_ENABLE_TELEMETRY=1`; logs and metrics via OTLP (grpc, http/json, http/protobuf) or console; traces in beta.
- Events: `claude_code.user_prompt`, `assistant_response`, `tool_result` (`tool_name`, `tool_use_id`, `success`, `duration_ms`, `error_type`, input and result sizes), `tool_decision` (`decision` accept/reject, `source` config/user/..., `tool_source`), `api_request` (model, cost, tokens, `duration_ms`), `api_error`, `api_refusal`, and others. All carry `event.name`, `event.timestamp`, `event.sequence`, plus `session.id` and `prompt.id`.
- `tool_use_id` matches the ID passed to hooks, so OTel events and hook-captured data join.
- Privacy defaults: prompt text, response text, tool parameters, tool output and raw API bodies are all off unless an env var turns them on. Repository settings files cannot set the exporter variables.
- Metrics: `session.count`, `lines_of_code.count`, `commit.count`, `pull_request.count`, `cost.usage`, `token.usage`, `code_edit_tool.decision`, `active_time.total`, delta temporality by default.

**GenAI semantic conventions.** Agent and tool spans (`invoke_agent`, `execute_tool`, `gen_ai.agent.name`, `gen_ai.tool.name`, `gen_ai.tool.call.id`) exist but are in Development status. [standard, unverified detail] https://raw.githubusercontent.com/open-telemetry/semantic-conventions-genai/main/docs/gen-ai/gen-ai-agent-spans.md

**Versioning event schemas.**

- Snowplow self-describing JSON: every payload carries `{"schema": "iglu:vendor/name/jsonschema/1-0-0", "data": {...}}`; SchemaVer `MODEL-REVISION-ADDITION`: MODEL for a breaking change, REVISION for a change that may break some historical data, ADDITION for a change compatible with all data. [vendor docs] https://docs.snowplow.io/docs/api-reference/iglu/common-architecture/self-describing-json-schemas/ and https://github.com/snowplow/iglu/wiki/SchemaVer [partly unverified: the fetched SchemaVer page described the three numbers only generically]
- Stripe (above) and OTel's `EventName` rule point the same way: the event type names a fixed structure; a breaking change is a new type or a new major version, never a silent change.

---

## 3. Local storage for one user

**Reference points for what local-first telemetry looks like.**

- Claude Code itself: conversation transcripts as JSONL, one file per session under `~/.claude/projects/<project>/<session>.jsonl`, plaintext, deleted after `cleanupPeriodDays` (default 30, minimum 1); `history.jsonl` of prompts kept until deleted; `stats-cache.json` holds aggregated token and cost counts; `claude purge` deletes per project. The docs warn that whatever passes through a tool, a secret included, lands in the transcript. [vendor] https://code.claude.com/docs/en/claude-directory
  - This is the pattern "append-only JSONL raw with short retention, small derived aggregate kept".
- otel-desktop-viewer: a local OTLP receiver (4317/4318) with a UI and a queryable CLI "for humans and coding agents", storing in DuckDB (`current.duckdb`, or `--db` file). [independent open source] https://github.com/CtrlSpice/otel-desktop-viewer
- Jaeger all-in-one: one container, UI on 16686, OTLP ports, in-memory storage by default, lost on stop. Good for a glance, not a warehouse. [standard, CNCF] https://www.jaegertracing.io/docs/latest/getting-started/

**DuckDB.** [standard: project docs]

- Reads newline-delimited JSON directly: `read_json(..., format='newline_delimited')` or `read_ndjson`, schema auto-detected from a sample of 20,480 objects by default (`sample_size=-1` scans all), `union_by_name=true` unifies schemas across files, globs like `events/*.jsonl.gz`, max object 16 MiB by default, `filename` virtual column. https://duckdb.org/docs/2.0/data/json/loading_json.html
- Hive partitioning: `read_parquet('events/day=*/*.parquet', hive_partitioning=true)`; filters on partition keys skip whole folders. `COPY ... (FORMAT parquet, PARTITION_BY (day))` writes them; `APPEND` adds files with UUID names; DuckDB warns many small partitions are expensive and suggests at least 100 MB per partition. https://duckdb.org/docs/2.0/data/partitioning/hive_partitioning.html and https://duckdb.org/docs/2.0/data/partitioning/partitioned_writes.html
- Concurrency: one process may read and write; several processes may only read; writing from several processes needs a server mode or DuckLake. https://duckdb.org/docs/2.0/connect/concurrency.html
  - Consequence for Minifactory: parallel agent sessions, CI jobs and the CLI cannot all write one `.duckdb` file. They can all append to files.
- Benchmarks: DuckDB's own guide says its TPC-H style figures are not official; an arXiv study found DuckDB far ahead of other embedded engines on analytical queries at larger scale, while noting such studies disagree. [standard and independent] https://duckdb.org/docs/lts/guides/performance/benchmarks.html and https://arxiv.org/html/2601.20015v1 [unverified: search snippet]. Claims of "938x faster than SQLite" circulate from old versions without method; ignore them.

**SQLite.** [standard]

- JSON functions built in since 3.38.0 (2022), `->` and `->>` operators, binary JSONB since 3.45.0 (2024). https://sqlite.org/json1.html
- WAL mode: readers and the writer do not block each other, but only one writer at a time, and all processes must be on the same host (no network filesystem). https://sqlite.org/wal.html
- Good for small indexed state (cursors, alert state, rule last-fired times); row-oriented, so weaker than DuckDB for scans and aggregates over months of events.

**Format comparison for this use (synthesis, figures from the sources above).**

| Format | Write from many processes | Query | Size (Morrell, 1M events/day) | Role |
|---|---|---|---|---|
| JSONL (one file per writer per day) | yes, `O_APPEND`, no lock | DuckDB reads it directly | ~1.6 GB raw, ~102 MB gzip | raw landing zone, source of truth |
| Parquet partitioned by day | batch only | fastest scans, partition pruning | ~89 MB | compacted cold tier |
| DuckDB file | one writer process | full SQL | ~80 MB | optional derived cache, rebuildable |
| SQLite | one writer at a time, locks | indexed lookups | larger, row store | small mutable state |

Minifactory's volume is far below Morrell's example: a few thousand events per day per project. At that scale a full year of JSONL is likely tens to hundreds of MB, and DuckDB can scan it in place. [my estimate, unverified]

**Retention and compaction patterns.** Claude Code: age-based sweep of raw transcripts, aggregates kept. ClickHouse: column TTL (drop the heavy column, keep the row), rollup before delete. OTel file exporter: size rotation plus `max_days`. A daily compaction of closed JSONL days into one Parquet file per day keeps file counts low (DuckDB's small-file warning) while JSONL stays the write path.

---

## 4. Alerts and rules over events

- **Prometheus alerting rules** are YAML files: `groups` of rules with `alert`, `expr`, `for` (condition must hold this long; pending before, firing after), `keep_firing_for` (anti-flap), `labels`, `annotations` templated with `$labels` and `$value`. Routing and deduplication are delegated to Alertmanager. [standard, CNCF] https://prometheus.io/docs/prometheus/latest/configuration/alerting_rules/
- **Grafana** can provision alert rules from YAML files in `provisioning/alerting` (`apiVersion: 1`, rule groups with an evaluation interval, unique `uid` per rule), loaded at start or by an admin API; a provisioned rule can only be changed through its file. Not available on Grafana Cloud. [vendor] https://grafana.com/docs/grafana/latest/alerting/set-up/provision-alerting-resources/file-provisioning/ [unverified: via search summary]
- **Honeycomb triggers**: a saved query, a threshold, a duration (the window evaluated) and a frequency (how often it runs), with recipients; two triggers on the free tier. [vendor] https://docs.honeycomb.io/notify/alert/triggers/
- **Honeycomb SLO burn alerts**: Exhaustion Time (extrapolates the burn rate over a window of one quarter of the target horizon; notifies if the budget would reach zero within N hours) and Budget Rate (budget dropped by X over a sliding window, expressible as a burn rate). Suggested routing: budget empty within 24 h, message; within about 4 h, page. [vendor] https://docs.honeycomb.io/notify/alert/slos/monitor/ and https://docs.honeycomb.io/get-started/best-practices/alerts [unverified: via search summary]
- **Google SRE workbook, multiwindow multi-burn-rate**: alert only when both a long and a short window (about 1/12 of the long one) exceed the burn rate. Recommended: 14.4x over 1 h with 5 min (2% of a 30-day budget, page), 6x over 6 h with 30 min (5%, page), 1x over 3 days with 6 h (10%, ticket). The short window makes the alert reset within minutes of recovery. [standard / independent of a vendor product] https://sre.google/workbook/alerting-on-slos/
- **Avoiding fatigue**: Rob Ewaschuk's "My Philosophy on Alerting" (Google SRE): alert on symptoms, put causes on dashboards; every page must be actionable and urgent, else it is a ticket. [independent] https://docs.google.com/document/d/199PqyG3UsyXlwieHaqbGiWVa8eMWi8zzAn0YfcApr8Q/mobilebasic [unverified: body not fetched, from excerpts]; echoed by Datadog https://www.datadoghq.com/blog/monitoring-101-alerting/ [vendor]

**Rule shape that recurs everywhere:** name, query over events, threshold, window, minimum hold (`for`), anti-flap (`keep_firing_for` or a short window), severity that maps to a channel (page vs ticket; for Minifactory: Inbox item vs a line in a report), and an annotation pointing to what to read. Small samples need a minimum count before a rate is compared (consistent with the Wilson-interval idea in proposed DEC-0087).

---

## 5. Privacy and safety at ingest

- **OTel guidance**: collect only what serves observability; hashing small or predictable inputs (numeric user IDs) does not anonymize; truncation is an alternative (year only, email domain only, drop last IP octet). Collector tools: attributes processor (remove, hash, modify), redaction (allowlist), transform (regex and OTTL), filter (drop whole records). [standard] https://opentelemetry.io/docs/security/handling-sensitive-data/
- **OTel redaction processor**: default closed (empty `allowed_keys` removes everything unless `allow_all_keys`); `blocked_key_patterns` masks whole values under keys like `.*token.*`; `blocked_values` regexes mask matching substrings; `ignored_keys` bypass checks; optional `hash_function` (HMAC variants recommended for low-entropy data); summary attributes in debug/info/silent. Alpha for logs. [standard] https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/redactionprocessor/README.md
- **Gitleaks** (MIT): TOML rules with `id`, Go `regex`, `secretGroup`, `entropy`, `keywords` (cheap prefilter), allowlists by path, regex or stopword; can extend the default ruleset (`useDefault = true`); scans git history, directories or stdin; `--redact` masks fully or by percentage. [independent open source] https://github.com/gitleaks/gitleaks
  - Its default rule file is a usable pattern source for a Rust scrubber (patterns are data, MIT).
- **TruffleHog**: 800+ secret types, 700+ detectors that verify a secret live by calling the service; AGPL-3.0 since v3, so excluded as a dependency by CLAUDE.md; its approach (keyword prefilter, then detector, then verification) is the design lesson, and live verification is out of place at ingest. [vendor open source] https://github.com/trufflesecurity/trufflehog
- **Claude Code's own stance** is the right default: content fields off unless opted in, transcripts plaintext with an age sweep, `claude purge`. [vendor] https://code.claude.com/docs/en/monitoring-usage and https://code.claude.com/docs/en/claude-directory
- **Retention tiers**: ClickHouse column TTL and rollup (above) and CloudEvents `dataref` (keep heavy or sensitive content out of the event, behind a pointer that can expire) give the mechanics for "raw content short, derived long". CloudEvents `recordedtime` lets a redacted re-record coexist with, then replace, the original.

---

## What Minifactory should take

1. **One store of raw events, everything else derived.** Views, rates, Health signals, alerts and the inspection agent's findings are queries or derived records over the same events, never a second ingestion path (Majors; Stripe). A derived table can always be rebuilt from raw.

2. **Envelope: CloudEvents 1.0 attributes, flat, as one JSON object per line.** Recommended fields:
   - `specversion` = "1.0"
   - `id`: ULID (sortable, unique per producer); `source` + `id` is the dedup key
   - `source`: URI-reference of the producer instance, e.g. `minifactory://cli/<host>`, `github-actions://<repo>/<run_id>`, `claude-code://<session.id>`, `git://<repo>`
   - `type`: reverse-DNS, versioned by suffix, e.g. `dev.minifactory.mission.phase.ended.v1`, `com.anthropic.claude_code.tool_result.v1`
   - `time`: when it happened (RFC 3339, UTC, millisecond)
   - `recordedtime`: when this record was written (extension; the OTel ObservedTimestamp)
   - `subject`: the entity it is about, e.g. `MIS-0042`, `SES-...`, `DEC-0087`
   - `dataschema`: path of the JSON Schema for `type` (optional until a type is stable)
   - Minifactory extensions (lowercase, 20 chars max): `project`, `mission`, `session`, `role`, `traceparent`, `actor` (human/agent/ci/cli), `dataclassification` (public/internal/confidential/restricted), `sampledrate`
   - Version tags as extensions so every record carries what produced it: `cliversion`, `instrversion` (instructions set, DEC-0011), `model`
   - `data`: the source payload, kept raw; or `dataref` to a content blob when the payload is heavy or sensitive.

3. **Source adapters as declared, named instances of plugin types** (Collector/Vector/Fluent Bit shape): `[[sources]] name = "claude" kind = "otlp"`, `kind = "ci-checks"`, `kind = "git"`, `kind = "inbox"`, later `github-issues`, `sentry`, `cloudflare-logs`. Each adapter only maps its input to the envelope and calls one ingest function; the order is always: parse, scrub, envelope, append. Config lives outside the working tree (DEC-0013/0033 accepted).

4. **Write path: append-only JSONL, one file per writer per UTC day**, e.g. `events/raw/day=2026-12-04/<source>-<pid-or-run>.jsonl`. Appending to files needs no lock and survives parallel sessions and CI jobs, which a single DuckDB file cannot (one writer process) and SQLite only serializes. This matches DEC-0034's "one append takes no lock".

5. **Read path: DuckDB over the files, no server.** `read_ndjson('events/raw/day=*/*.jsonl', union_by_name=true, hive_partitioning=true)` for recent days; a nightly compaction writes each closed day to `events/cold/day=YYYY-MM-DD/part.parquet` (zstd) and verifies row counts before removing JSONL. Query views are SQL files in the repository's config. A `.duckdb` cache is optional and always rebuildable. DuckDB is MIT; check the cost of `duckdb-rs` bundled builds before adding it, or shell out to the `duckdb` binary first.

6. **Keep the model crate pure.** `minifactory-model` defines the envelope type, its validation (CloudEvents naming rules, required fields), the event type registry and rule evaluation over already-loaded rows; the CLI crate owns files, DuckDB and adapters (CLAUDE.md: no I/O in the model).

7. **Schema discipline at the edges only.** The envelope and the Minifactory-owned types get a JSON Schema and a version suffix; a breaking change is a new `type` version, never an edited one (Stripe, Snowplow, OTel EventName). Third-party payloads (`data` from Claude Code, GitHub, Sentry) stay schema-on-read, with the adapter recording the producer's version.

8. **Use Claude Code's OTel export and hooks as the agent source**, joined on `session.id`, `prompt.id` and `tool_use_id` (the docs say `tool_use_id` matches the hook payload). Run a tiny local OTLP/HTTP receiver in the CLI (logs only, http/json) instead of a full Collector. Keep `OTEL_LOG_USER_PROMPTS`, `OTEL_LOG_TOOL_DETAILS` and raw bodies off; human message text comes from the local transcript reader, scrubbed, with short retention.

9. **Scrub before append, never after.** A built-in Rust scrubber in the ingest path: key-pattern masking (`*token*`, `*secret*`, `*password*`, `authorization`), value regexes taken from gitleaks' MIT default rules with keyword prefilter and entropy check, env-var value matching (mask any value of the current process environment longer than 8 chars), and a summary field `scrubbed = n`. No TruffleHog (AGPL) and no live verification. HMAC, not plain hash, for identifiers that must stay joinable.

10. **Retention in two tiers, declared per field class.** Content (`data.prompt`, tool output, transcript excerpts, `dataref` blobs): short, default 30 to 90 days. Envelope plus numeric and categorical fields: kept for the project's life. Compaction rewrites a day without content columns past the content horizon and stamps a new `recordedtime` (ClickHouse column TTL idea, CloudEvents `recordedtime` semantics).

11. **Rules as files, Prometheus-shaped, evaluated by the CLI.** Each rule: `name`, `query` (SQL over the events view, returning a value per group), `threshold`, `window`, `for` (minimum hold), `keep_firing_for`, `min_count` (no rate below N events), `severity` = `inbox` or `report`, and `annotation` (what to read). Rule state (pending, firing, last fired) in a small SQLite or JSON file, not in the event log. Fired and resolved alerts are themselves events (`dev.minifactory.alert.fired.v1`), so the inspection agent reads them like anything else.

12. **Few alerts, on symptoms.** Start with symptoms the human feels (mission blocked past N hours, check failure rate per day, fix rounds per mission, cost per mission over budget) and use the SRE two-window pattern for rates: a long window to be sure, a short one to reset fast. Causes (tool errors, permission rejects) go to views and the inspection agent, not to the Inbox (Ewaschuk).

13. **The periodic inspection agent reads views, not raw logs.** Give it saved SQL views and the CLI's query command (otel-desktop-viewer's "for humans and coding agents" CLI is the model); its output is findings that cite event IDs, never a mutation of the warehouse.

14. **Do not put the warehouse in git refs.** Accepted DEC-0006/0039 put records and session logs in refs because they must be shared; high-volume telemetry would bloat every clone and make every secret public. Keep raw events local and per machine; CI events reach the warehouse by the CLI pulling them (check runs, workflow runs) rather than CI pushing files. If a shared view is ever needed, share derived daily aggregates, which is a later decision. Flag: this point interacts with proposed DEC-0087 and should be decided, not assumed.

15. **Test the adapters on replayed files.** Because raw JSONL is the source of truth, each adapter can be tested by feeding a recorded input file and comparing the envelope output, and the whole warehouse can be rebuilt from raw after a schema or scrubber change (with `recordedtime` marking the re-record).
