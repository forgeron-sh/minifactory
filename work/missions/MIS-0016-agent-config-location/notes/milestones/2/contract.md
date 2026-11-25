# Milestone 2 contract

| Requirement | Variant | Test (tests/cli/run.rs) | Guards a fix |
| --- | --- | --- | --- |
| `run` uses `$XDG_CONFIG_HOME/minifactory/agent.toml` | run and dry run | `a_config_in_xdg_config_home_is_used` | yes |
| with XDG unset, `$HOME/.config/minifactory/agent.toml` | run and dry run | `a_config_in_home_is_used_when_xdg_config_home_is_unset` | yes |
| A config only in the working tree is not used: refusal names the user path, planted command never runs | run and dry run | `a_config_only_in_the_working_tree_is_not_used` | yes |
| Config in both: user's used, one warning naming the working-tree file and the path read, planted command never runs | run and dry run | `a_config_in_both_places_uses_the_users_and_warns_once` | yes |
| Missing user config refused on one line naming the path and the format | run and dry run | existing `a_missing_config_names_the_file_and_launches_nothing` (now with the user path) plus `a_config_only_in_the_working_tree_is_not_used` asserts `command =` (format) | yes |
| HOME and XDG both unset or relative: one line naming both, nothing launched | both unset; both relative; run and dry run | `no_absolute_home_or_xdg_config_home_is_refused_naming_both` | yes |
| Existing tests: config moves to the temporary configuration directory, assertions unchanged | every test using `Setup` | `Setup::config_path`/`config`/`isolate`; direct spawns in `the_session_inherits_stdin_stdout_and_stderr`, `an_interrupt_to_run_under_a_timeout_reaches_the_session`, `run_waiting` | no (preserved) |
| Help text of `run` names the new path | - | read in the diff of `cli.rs`; no test asked | - |
| Tests never write the real home | all | `Setup` sets HOME and XDG_CONFIG_HOME on every child it spawns | - |

Rulings:
- The warning goes through `Output::warn`, so it prints after the session ends, as other warnings do; `main.rs` is outside touches. Cost if wrong: the human sees it after the session, not before.
- With no user config and a planted file, the output stays one line (the checklist asks one line); the fix names the working-tree file as not read. Cost if wrong: none.
- `HOME`/`XDG_CONFIG_HOME` refusal comes where the config is read (after the turn check), as the missing-file refusal does.
