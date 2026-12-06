# MIS-0242 report

`runner start` now gives each Claude Code session its own telemetry. For a session whose agent program is named `claude`, `runner/session.rs` starts an `otlp::Receiver` keyed by the session, adds `Receiver::env()` to the agent's environment, and calls `finish()` once the watch ends, on every path, so no port outlives its session. The events it heard go through `runner/telemetry.rs`, which runs them through the same `ingest` pipeline as every other source (scrub, stamp the source, versions and recorded time, validate) and closes one spool file under `<data>/spool/<project slug>`. Then `session_cost::cost_of` sums them and a `SessionEvent::Costed` is appended to the session before its end. Another agent starts no receiver.

Telemetry never fails a session: a receiver that cannot start, an export that cannot be read, a spool that cannot be written or a cost that cannot be recorded is a warning and a line in the session log, which the end keeps. A session that exports nothing gets the line "exported no telemetry: no tokens recorded" in its log and no `Costed` record, since the model says a session without telemetry has no cost rather than a cost of zero. This is the one place the mission text ("records zero tokens") is read loosely.

The events decoded by the adapter carry no `source`, so the first run of the test failed on the spool's validation. `telemetry.rs` stamps `minifactory://claude-code/<host>`.

## Checklist

- Recorded export played by a fake `claude` under `runner start`: `a_claude_session_spools_its_events_and_records_the_sums_as_its_cost` (spooled events carry the session id, the session's cost equals `cost_of` of the spooled events).
- Another agent starts no receiver: `another_agent_gets_no_receiver_and_its_session_ends_normally`.
- Port refuses connections after the end: `the_port_of_a_receiver_refuses_connections_once_its_session_ended`.
- `cargo test -p minifactory-cli --bin minifactory serve_tests`: 9 passed. Clippy and the full suite are left to CI, per the project's local gates.

The tests need `curl`, called with `--noproxy '*'` so a proxy is not used for loopback. The spool step reads the user's data directory (`HOME`) for the scrub key, like `report`.
