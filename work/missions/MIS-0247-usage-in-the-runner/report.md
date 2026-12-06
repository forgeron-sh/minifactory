# MIS-0247 report

The runner now turns what a session did into DEC-0112 usage records and spools them with the session's telemetry. `minifactory_events::usage::usage_events` makes one record per model and speed (the existing `usage_of`), or, when the agent reported no request, one zero record. `runner/session.rs::settle` builds the `Span` from the job (session, job id, mission) and from the pool's account (name, provider, default billing), and spools the records through the same pipeline as the other events. `Context` gained the pool's `Account`, found before the claim so a pool naming an undeclared account holds no lease.

Every session now settles, not only Claude Code ones: an agent with no receiver exports nothing as far as the runner can tell, so it leaves the zero record too. The session's `Costed` is unchanged (`cost_of` of the heard events) and is not written for a session that exported nothing.

The `reported_nothing` flag is a key of the event's data, added by `usage_events`. `UsageRecord` and the event's JSON schema (`minifactory-model`, outside this mission's touches) do not name it yet. The schema does not forbid extra keys, and the server reads records without it. Adding the field to the model and the schema is a small follow-up, and the `cloud` launcher of MIS-0248 needs it to write its duration record.

## Checklist

- Account and billing on a fake session: `a_session_on_a_subscription_account_writes_records_stamped_with_it` (records carry account `max`, provider, job, mission; non-fast records are `subscription` with `billing_source = account`).
- Zero record: `a_session_that_exports_nothing_leaves_one_zero_record_flagged_reported_nothing`.
- Session total equals the sum of the records: same first test, comparing the session's recorded cost with `session_cost` of the spooled records. This reads the session's cost, not a server view: the test server has no warehouse.
- `cargo test -p minifactory-cli --bin minifactory serve_tests`: 11 passed. Clippy and the full suite are left to CI.
