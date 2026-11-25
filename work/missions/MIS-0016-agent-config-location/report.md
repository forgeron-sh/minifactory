Complete: 8 of 8 checklist lines covered; format, lint and tests pass on 186eda2.

Started 2026-11-25 16:19 UTC, finished 2026-11-25 16:30 UTC.

## What was built

**Milestone 1.** `run.rs` gains `Platform` (`Unix`, `Windows`, with `Platform::CURRENT`), `ConfigVars` (the three variables as `Option<&OsStr>`) and the pure function `config_location(platform, &vars) -> Result<PathBuf, String>`. An empty value counts as unset; absoluteness is judged on the bytes (`/` on Unix; `X:\`, `X:/` or `\\` on Windows), and the Windows path is joined with `\` by hand, so the Windows rule is tested on Linux.

**Milestone 2.** `config_path` now reads `XDG_CONFIG_HOME`, `HOME` and `APPDATA` with `std::env::var_os` and calls `config_location`; it no longer looks at the working tree. `planted_config` only checks whether `.minifactory/agent.toml` exists in the working tree; when it does, `run` (launch, timeout and `--dry-run`) adds one warning, `<planted> is not read: the configuration is read from <user path>; delete it, or move it there`, and a missing user configuration's one-line refusal adds `(<planted> is not read)` to its fix. The help of `run` in `cli.rs` and the module docs name the new location.

## Checklist

| Line | Tests | Variants | Evidence |
| --- | --- | --- | --- |
| Path function, eight cases | `run::tests::unix_xdg_config_home_set_is_used`, `unix_empty_xdg_config_home_falls_back_to_home`, `unix_relative_xdg_config_home_falls_back_to_home`, `unix_both_unset_is_refused_naming_both`, `unix_relative_home_is_refused_naming_both`, `windows_appdata_set_is_used`, `windows_appdata_unset_is_refused`, `windows_relative_appdata_is_refused` (src/run/tests.rs) | XDG wins over HOME; empty = unset for both and for APPDATA; relative HOME with XDG unset and with XDG relative; Windows drive and UNC; relative, rooted without drive, Unix-style | all 8 fail on fb39d15 (stub), pass on f0fea01 and 186eda2 |
| `$XDG_CONFIG_HOME/...`, else `$HOME/.config/...` | `run::a_config_in_xdg_config_home_is_used`, `run::a_config_in_home_is_used_when_xdg_config_home_is_unset` (tests/cli/run.rs) | launch and dry run; XDG unset, empty, relative | fail on 26096d7, pass on 186eda2 |
| Planted command never launched; one warning with a user config | `run::a_config_only_in_the_working_tree_is_not_used`, `run::a_config_in_both_places_uses_the_users_and_warns_once`, also `no_absolute_home_or_xdg_config_home_is_refused_naming_both` with a planted file | without and with user config; launch and dry run; warning names both files, exactly one stderr line | fail on 26096d7 (the planted command ran), pass on 186eda2 |
| Missing user config: one line, path and format | `run::a_missing_config_names_the_file_and_launches_nothing` (existing, now the user path), `run::a_config_only_in_the_working_tree_is_not_used` (asserts `command = ` and `prompt = `) | launch and dry run | fail on 26096d7, pass on 186eda2 |
| HOME and XDG both unset or relative: one line naming both, nothing launched | `run::no_absolute_home_or_xdg_config_home_is_refused_naming_both` | unset, empty, relative; launch and dry run | fail on 26096d7 (planted config ran), pass on 186eda2 |
| Preserved behaviour of existing run tests | the 31 existing tests in tests/cli/run.rs | - | 36 of 36 run tests pass on 186eda2, 3 more consecutive runs: 36 passed each |
| fmt, clippy, tests | commands below | - | all exit 0 |
| Report maps each line | this table | - | - |

## Commands on 186eda2

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: 64 (cli unit), 157 (cli e2e), 174 (model), 121 (store e2e), plus 0, 1, 2 in the remaining targets; 0 failed |
| `cargo test -p minifactory-cli --test cli run::` three more times | 36 passed each time |

## Tests run against the code before the change

Milestone 1: on fb39d15 `config_location` is a stub returning `Err("")`; all 8 new unit tests fail. Milestone 2: 26096d7 is the tests commit on the old wiring of `run`. The 5 new e2e tests fail there (the planted command runs, or the user config is not found), and so do the existing tests whose config moved, as expected. `the_deadline_starts_after_the_config_is_read` was skipped there: the old code never opens its FIFO, so its writer thread blocks; said in the commit message.

## Commits that changed tests

26096d7 changes the existing tests of `tests/cli/run.rs` in setup only: `Setup` gains `xdg` and `home` directories under the test's temporary `outside`, `config_path` and `config` point at `$XDG_CONFIG_HOME/minifactory/agent.toml`, and every child `Setup` spawns gets `HOME` and `XDG_CONFIG_HOME` (`run_with`, plus `.envs(setup.config_env())` in `the_session_inherits_stdin_stdout_and_stderr`, `an_interrupt_to_run_under_a_timeout_reaches_the_session` and `run_waiting`, which serves the two hangup tests). Removed lines in the diff are the old doc line and the two lines of the old `config_path`/`config`; no assertion was touched. Tests that therefore use the new location: every test built on `Setup`, among them `a_missing_config_names_the_file_and_launches_nothing`, `a_malformed_config_...`, `a_config_that_is_not_toml_...`, `a_prompt_naming_the_lane_needs_the_lane`, `a_refused_role_is_refused_before_the_config_is_read`, `a_session_that_ends_during_the_grace_exits_with_its_own_code` and `the_deadline_starts_after_the_config_is_read`. No other test file writes `.minifactory/agent.toml` (searched), and `common.rs` was not changed.

## Decisions where the mission left room

- Absoluteness on bytes, not `Path::is_absolute`: so the Windows rule runs on Linux. Cost if wrong: a rare Windows form (`\foo` without a drive) is refused, a verbatim `\\?\` path is accepted.
- The warning uses `Output::warn`, the existing warning path printed by `main.rs` after the command; for a launch it appears after the session ends. `main.rs` is outside touches. Cost if wrong: the human sees it late.
- With no user config and a planted file, the refusal stays one line (the checklist asks for one); its fix names the planted file as not read rather than printing a second warning line.
- The HOME/XDG refusal comes where the config is read, after the role and mission checks, like the missing-file refusal; its fix is "set HOME, or XDG_CONFIG_HOME, to an absolute path".

## Assumptions that turned out false

None.

## Not done, and why

Nothing in scope. NB-0052 can be proposed `fixed` by the reviewer; the notebook is not mine to edit.

## Notebook candidates

- `run`'s warnings print after the session ends, since `main.rs` prints `Output` warnings at the end (crates/minifactory-cli/src/main.rs, 186eda2). A warning about the configuration might be more useful before the launch.
