# MIS-0190 report

The verbs and the moves are in: `agents <name> instructions`, `status` and `history`, `agents file` with its `--check`, and the `instructions <ROLE>` alias kept as it was. A bare `minifactory agents`, with or without `--check`, now fails with a one-line error that names `minifactory agents file`. The role marker gate treats only `agents file` without `--check` as a write.

`status` prints `status <name> idle|running <SES-ID> last <time|never> next <what>`. For the steward, `next` counts the missions done since its last session ended against the interval in Settings (`in-N-missions`, or `due-now`); the other agents name their trigger. `history` lists the agent's sessions newest first. For a factory agent each session also lists the records it wrote, found as the initiatives and questions whose first write by that role falls inside the session's time window (a record written while two sessions ran belongs to the one that started last). A mission agent's history lists sessions only. `instructions` of an agent with no skill (inspection, product, bench) fails saying it has no skill yet.

The repository's CI calls no `agents` command, so there was nothing to change in `.github/workflows/ci.yml`. `docs/getting-started.md` names `agents file` now.

## Checklist, with the test that proves each line

- Steward status "in N missions" from the Settings interval and the merged count: `steward_status_says_in_how_many_missions_it_starts_from_the_settings_interval`, plus `steward_status_names_a_running_session_and_the_last_run`.
- Steward history, newest first, with the records each wrote: `steward_history_lists_its_sessions_newest_first_with_the_records_each_wrote`.
- `agents file --check` on a stale and a fresh file, bare `agents --check` failing naming `agents file`: `a_stale_file_fails_check_and_names_agents_file_to_write_it`, `check_passes_right_after_a_write`, `bare_agents_with_the_old_flags_fails_naming_agents_file`.
- `instructions coder` and `agents coder instructions` print the same text: `instructions_of_an_agent_prints_what_the_old_command_printed` (all five roles).
- Checks: `cargo test -p minifactory-cli --test cli` gives 956 passed, 0 failed, run locally. Clippy and the rest are left to CI. In the crate's unit tests one test, `events::tests::every_builtin_view_answers_on_an_empty_warehouse`, fails here only because the `duckdb` binary is not installed; it fails the same on main.
