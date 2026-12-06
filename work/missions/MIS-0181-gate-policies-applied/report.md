# MIS-0181 report

## What was done

Gate policies now apply to the merge gate, in one milestone.

- **Route of a valid review.** The checks that pass settle a `ReviewRoute` (`Merge` or `Human(gate)`) from the policies of that moment and record it in `ChecksPassed`, and the mission snapshot keeps it. A valid verdict then goes to `done` or to `human` by that route. A record with no route follows the mission's own `human_gate`, as before. `review_route` is the model function: a mission that asks for a human waits on `human-before-merge` unless it is `auto`, any other waits on `merge-on-valid-review` unless it is `auto`.
- **Defaults.** With no Settings record, `merge-on-valid-review` is `auto` (a valid review merged without a human before policies), every other gate is `human`. `Gate::default_policy` says so and `Settings::policy` uses it.
- **The policy as actor.** The server sweep (MIS-0251) now also reads what waits at a gate and calls `decide` through `sweep::gates_due`. It writes, as the policy and with no token id: `Validated` for a draft mission (`validate-mission`), `HumanApproved` for a mission at `human` (`human-before-merge` or `merge-on-valid-review`, by the route), `Activated` for a planned delivery (`start-delivery`). The model lets the policy write only those three events. A human refusal is the existing request for changes (a not valid verdict at `human`), which leaves `human`, so nothing is left to pass.
- **Accept a decision** is fixed: `decide` answers `waits` whatever is written, shown by a model test. The sweep has no wait state to read for it.
- **Gating jobs from Settings.** `gating_workflow` of Settings is read at each look of the checks and of the merge, and the `gate` key of `server.toml` is gone. A check run carries no workflow name (MIS-0156), so the value is matched against job names, and several names may be separated by commas.

## Checklist

- `auto`, `human`, `veto 1h` and a refusal within the hour: `crates/minifactory-server/tests/server/merge.rs`, the four tests `with_auto_...`, `with_human_...`, `with_veto_an_hour_...` (59 min 59 s waits, 1 h merges, the approval's actor is the policy and its token is empty) and `a_refusal_within_the_veto_hour_holds_the_merge`. The clock is the `now` the sweep is given.
- Human gate before the merge on `auto` and on `veto`: the two last tests of the same file.
- Validate mission and start delivery: `tests/server/sweep.rs`, module `gates`.
- Model: `gate/tests.rs`, `sweep/tests.rs`, `flow/tests.rs`, `settings/tests.rs`.
- `cargo test -p minifactory-model` passes. `cargo test -p minifactory-server`: the merge, sweep, checks and settings tests pass; five tests that need the `duckdb` binary fail here for want of it (warehouse, one query test, two checks events tests), as on any machine without it. `cargo clippy` on the three crates passes with `-D warnings`.

## Not done, and limits

- **Chained human gates.** A mission that asks for a human waits on `human-before-merge` alone: once that gate lets it through (`auto`, or `veto` expired), the policy of `merge-on-valid-review` is not asked again. This is a choice, to keep one wait per mission.
- **`server.toml`.** A file that still has `[projects.<slug>] gate = [...]` no longer loads (unknown field): move the jobs into the `gating_workflow` Setting first.
- **Start of a `veto` delay.** It starts at the last write to the record, so any write while it waits restarts the delay, and a draft mission's delay counts from its last edit.
- **A mission in `human` routed to the merge** is left alone by the sweep.

- **The due time is not stored.** `Due::PassGate` carries the time the deadline fell, but `Validated`, `HumanApproved` and `Activated` have no time field, so the event is logged with the sweep's time. The delay of up to one sweep interval is the accepted risk of the mission; the exact due time is only in the function's answer.
- **Start of a delivery by the CLI** is unchanged: the human still starts it by hand. Only the policy path is new.
- `veto` and `auto` for gates whose records do not exist yet (triage, release, trial) are the missions' own, as the scope says.

## Touches widened

Ely authorised widening for exhaustive matches. Files outside the listed touches: `crates/minifactory-model/src/flow.rs` and `flow/tests.rs`, `stored.rs`, `schedule/tests.rs`, `settings/tests.rs`, `sweep/tests.rs`, `gate/tests.rs` (the model has no listed `flow.rs` or `stored.rs`), `crates/minifactory-cli/src/run/tests.rs`, `crates/minifactory-cli/src/orchestrate/queue/tests.rs` (a new snapshot field), and the server's `server.rs`, `http.rs`, `config.rs`, `checks_flow.rs`, `merge_flow.rs`, `sweep.rs` (covered by `crates/minifactory-server/**`).

## Tests removed

None. `every_gate_is_human_on_a_store_with_no_record` became `every_gate_but_the_merge_on_a_valid_review_is_human_on_a_store_with_no_record`, since the default of that one gate is `auto` by design.
