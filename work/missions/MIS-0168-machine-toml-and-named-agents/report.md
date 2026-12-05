# MIS-0168 report

This slice adds the machine file and named agents, and nothing of the runner itself.

`agent.toml` now reads through `AgentFile` (`run/named.rs`). The top-level form is the agent `default`, `[agents.<name>]` tables are named agents, and both may live in one file unless `[agents.default]` is also written. A fault in a named agent names its full key, such as `agents.codex.command`. `run` uses `default` through `into_default`; a file with only named agents is refused with a line saying so. `AgentConfig::parse` remains for the existing tests, which are unchanged and pass.

`machine.toml` is parsed by `machine.rs` with every refusal on one line as `key is value, expected form`: an unknown key at any level, a priority outside 1 to 100, a pool kind other than `local`, a pool naming an agent absent from `agent.toml` (the line lists the declared ones), a project naming an unknown pool, duplicate pool names, bad slots, models or addresses. The `cloud` refusal names the spike report path `work/spikes/2026-12/SPK-DEC-0103-cloud-runners.md`. `PoolKind` has the single variant `Local`, so a later kind is a compile error everywhere it matters. `machine setup` asks on stderr and reads stdin, and its answers go through the same parser, so it refuses what the file refuses. It will not overwrite without `--force`. `machine show` prints the declared machine; free and busy slots need the server's records and come with MIS-0169 and MIS-0170.

Design calls: `priority` and `url` are required for a project, `builds` defaults to false, slots are capped at 1000 to catch typos. The touches lost the protocol, server and Settings view entries because nothing of this slice needs them.

## Checklist

- Cloud refused by name with the report path: `a_cloud_pool_is_refused_by_name_with_the_spike_report`.
- The listed refusals on one line: `a_priority_outside_one_to_one_hundred_is_refused`, `an_unknown_key_is_refused_at_every_level`, `a_container_pool_is_refused_by_name`, `a_pool_naming_an_agent_absent_from_agent_toml_is_refused`, `a_project_naming_an_unknown_pool_is_refused`.
- Top-level `agent.toml` still loads as `default`, and named tables load: `the_top_level_form_is_the_agent_named_default`, `a_named_agent_keeps_the_keys_of_a_configuration` and the existing run tests, unchanged.
- Local gates: `cargo fmt` and `cargo test -p minifactory-cli --bin minifactory`: 856 of 857 pass, so this line is met except for one test that did not pass: the remaining failure, `events::tests::every_builtin_view_answers_on_an_empty_warehouse`, needs the `duckdb` binary on PATH, absent in this container, and is unrelated. Clippy and the full suite are left to CI.

Output of `cargo test -p minifactory-cli --bin minifactory -- machine:: run::named_tests`: `test result: ok. 24 passed; 0 failed; 0 ignored`. The mission file itself was refreshed (status `ready`, touches, checklist) as DEC-0109's section asks before a mission starts.
