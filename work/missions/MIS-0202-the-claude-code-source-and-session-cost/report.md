# MIS-0202 report

The `claude-code` source of the events warehouse (DEC-0090) and the cost of a session are delivered in two milestones. The receiver is a library of `minifactory-events`; it is not yet started by `run`, see below.

Claude Code's variables and event names were read on its monitoring page, https://code.claude.com/docs/en/monitoring-usage (4 December 2026 text): `CLAUDE_CODE_ENABLE_TELEMETRY`, `OTEL_LOGS_EXPORTER`, `OTEL_EXPORTER_OTLP_PROTOCOL=http/json`, `OTEL_EXPORTER_OTLP_ENDPOINT`, `OTEL_LOG_USER_PROMPTS`, and the events `api_request`, `tool_result`, `tool_decision`, `api_error`, `api_refusal`, `compaction` and `permission_mode_changed`.

## What was built

`otlp::Receiver::start(session)` listens on a free port of 127.0.0.1 and serves `POST /v1/logs` (JSON body with a `Content-Length`; chunked and compressed bodies are refused with 411 and 415). Metrics and traces are acknowledged and dropped. `Receiver::env()` gives the variables to set on the agent: telemetry on, logs over OTLP `http/json` to the receiver, metrics and traces off, prompt text off. `Receiver::finish()` is called once the agent has exited and returns the events and one line per export it could not read. `otlp::wants_receiver(program)` is true only for a program named `claude`, so another agent starts no receiver.

`ClaudeCodeAdapter` turns each log record of a kept event into an event of a registered type `dev.minifactory.claude_code.<name>.v1` (schemas in `minifactory-model/schemas`). It keeps a fixed list of fields per event, so the account, the prompt and the parameters of a tool never reach the warehouse. The envelope `session` is the Minifactory session, `data.agent_session` is Claude Code's `session.id`, and the id is a ULID built from the record's time and a hash of its session, name and sequence, so a replay adds nothing.

The session record gains `cost` (`SessionCost`: model, input, output, cached input, cache creation, cost in millionths of a dollar) and a `Costed` session event that writes it while the session runs. `session_cost::cost_of(events)` sums the `api_request` events; the model is the one with the most output tokens.

## Checklist

- A recorded export becomes events with the session id, one per tool call with its duration, plus tokens and cost: `a_recorded_export_becomes_events_keyed_by_the_session`, `the_same_export_gives_the_same_ids`, `prompts_and_tool_details_never_reach_an_event`.
- Another agent starts no receiver: `only_claude_code_starts_a_receiver` (the decision is `wants_receiver`; see the gap below for the wiring).
- Loopback only: `the_receiver_serves_loopback_only` (the predicate and the bound address). The listener is bound to 127.0.0.1 and a connection from another address is dropped.
- Cost equals the sums of the events: `a_session_cost_is_the_sum_of_its_requests`, and `a_cost_is_recorded_while_the_session_runs_and_once_it_ends_no_more` for the record.
- `cargo test -p minifactory-events --test claude_code` (8 pass) and `cargo test -p minifactory-model` (800 pass). Clippy with `-D warnings` on events, model and cli is clean. The other tests of `minifactory-events` that query DuckDB were not run here, the `duckdb` binary is not on this machine.

## Gap, for the coordinator

`run` is not wired to the receiver. DEC-0110 takes local execution out of `run` (MIS-0147 PR 3), and there is no runner in the tree yet, so wiring into `run.rs` would be thrown away. The runner that launches the agent calls `wants_receiver`, `Receiver::start`, adds `env()` to the agent's environment, calls `finish()` after the wait, spools the events (MIS-0175), and appends `SessionEvent::Costed` with `cost_of(&events)` before the session's end. That wiring belongs to the runner's mission. A `claude-code` source declared in `sources.toml` is still skipped by `events ingest`: it is fed by the session, not read from a file.
