# MIS-0188 report

The eight agents are declared once in `minifactory-model` (`agent.rs`: `Agents::declared`, with kind, trigger, purpose, skill flag, reads and writes). `Agents::new` is the loader: it refuses a reserved name (`list`, `file`), a duplicate, a malformed name and a name Settings has no role for. `minifactory agents list` and `minifactory agents <name> --help` read that table; the model comes from Settings through a new `Client::settings` and `Store::settings`, and the last run from the sessions of the agent's role. The bare `agents` and `agents --check` still write `AGENTS.md`: moving them to `agents file` belongs to MIS-0190.

Touches added beyond the mission's list, because `list` needs Settings from the server: `client/mod.rs`, `state.rs` and `main.rs` in the CLI.

## Checklist, line by line

- `agents list` prints eight lines with kind, trigger, model and last run: CLI test `list_prints_one_line_per_agent_with_kind_trigger_model_and_last_run`.
- An agent named `list` or `file` fails at load: model test `an_agent_named_list_or_file_fails_at_load`.
- Each of the eight agents' `--help` says what it is for, when it runs, what it reads and writes, and its verbs: CLI test `each_agent_says_what_it_is_for_when_it_runs_what_it_reads_and_writes_and_its_verbs`. It checks the content of the text rather than a stored snapshot.
- Repository checks: CI. Locally only `cargo fmt` and the tests of the two touched crates ran.

## Left to other slices

The verbs after `--help` (`run`, `instructions`, `status`, `history`) fail saying they are not built yet: MIS-0189 and MIS-0190. A `last run` is shown for the five agents that have a session role; inspection, product and bench show `never` until they have sessions.
