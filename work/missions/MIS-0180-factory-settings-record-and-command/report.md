# MIS-0180 report

This slice delivers the Settings record on the model, the protocol and the server. The CLI half is deferred, as the mission now says, so that it does not collide with MIS-0147 PR 2.

**The model.** `gate.rs` lists the ten gates of DEC-0074, marks accept-decision, accept-risk and cut-release as fixed, parses and prints policies (`human`, `auto`, `veto 1d`), and holds `decide`, the one function that says whether a gate waits, passes, passes at a deadline, or became due at one. `settings.rs` holds the record: model and effort per role, the flow's numbers, a policy per gate, and the event `Changed` that only the human may send. `Settings::policy` reads a fixed gate as `human` whatever the record holds.

**The server.** The command `change_settings` and the query `settings`, a migration with a `settings_events` table, the two HTTP routes and the two MCP tools. A change by an agent role is refused as forbidden, a fixed gate set to anything but `human` is refused naming the gate, and a runner token writing as the human is refused.

**Checklist.**

- Every gate resolves to `human` with no record: `gate` and `settings` model tests, and `a_project_with_no_record_has_the_defaults_and_every_gate_human` on the server.
- Fixed gates refused and read as `human`: `a_fixed_gate_cannot_be_set_to_anything_but_human`, `a_record_holding_a_loosened_fixed_gate_reads_as_human`, `a_fixed_gate_set_to_anything_but_human_is_refused_naming_the_gate`.
- Agents refused: `no_agent_role_changes_a_setting` in the model, and `no_agent_role_changes_a_setting_and_nothing_is_written` for the five agent roles on the server.
- `run` reading models from Settings and the one-time read of `agent.toml`: deferred to the CLI slice.

Local runs: `cargo test -p minifactory-model` for the new tests, `cargo test -p minifactory-server -p minifactory-protocol`. The only failures here are three warehouse tests that need the `duckdb` binary, which this session lacks and CI installs.
