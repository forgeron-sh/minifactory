# MIS-0051 report

`run` and `run --dry-run` now refuse a configuration path that, after symbolic links are resolved for the part that exists, is inside the current working tree or the main working tree. Nothing is blocked. No test, decision or file outside `touches` changed.

## What changed

- `run.rs`: `config_variable` (milestone 1), `resolve_existing` and `refuse_inside_tree`. `run` calls the last one right after `config_path`, before `planted_config` and `read_config`. The refusal names the path as computed, the variable, the tree it is inside, and the fix `set <VARIABLE> to a folder outside <tree>`.
- `worktree.rs` (store): `main_root` is `pub`, nothing else.
- Tests: `run/tests.rs` (5 unit tests) and `tests/cli/run.rs` (6 binary tests, each looping over `LAUNCHES`).

## Checklist to evidence

- `config_variable`: the five `the_variable_*` and `there_is_no_variable_*` tests in `run/tests.rs`. `there_is_no_variable_when_neither_is_absolute` already passed on the empty function (it guards `None`).
- `XDG_CONFIG_HOME=<repo>/cfg`: `a_config_in_the_working_tree_through_xdg_config_home_is_refused`.
- `HOME=<repo>`, `XDG_CONFIG_HOME` removed then empty: `a_config_in_the_working_tree_through_home_is_refused_naming_home`.
- Missing folder inside the tree: `a_config_that_does_not_exist_yet_in_the_working_tree_is_refused_not_reported_missing`.
- Link from outside into the tree, to `<repo>/cfg` and to `<repo>`: `a_link_from_outside_into_the_working_tree_is_refused`.
- Link inside the tree pointing out is used, then retargeted into the tree and refused: `a_link_from_the_working_tree_is_judged_by_where_it_leads`.
- Run in the worktree made by `minifactory worktree MIS-0001`, with `XDG_CONFIG_HOME` in the main tree and in the worktree: `a_config_in_the_main_tree_or_the_worktree_is_refused_for_a_run_in_a_worktree`.
- On each refusal (`refused_in_tree`): one line, the path, the variable, `outside`, `fix:`, not `does not exist`, not the other variable; the agent mark absent; `refs` and `git status --porcelain` unchanged; planted command not run (a planted `.minifactory/agent.toml` is present in every case).
- Existing tests unchanged: `cargo test --workspace` passes, including `tests/cli/run.rs`, `run/tests.rs` and `tests/cli/orchestrate.rs`.

All six binary tests failed before the code (the agent ran, or the line said the file does not exist) and pass after.

## Final checks, on the last code commit

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 295, 417 (1 ignored, as before), 270, 247, 1 and 2 passed, 0 failed.

## Rulings

- A path component that cannot be resolved for a reason other than not existing or not being a folder (for example permission denied) stops `run` with `cannot resolve <path>: <error>`. It fails closed.
- A dangling symbolic link at the variable's folder is not followed: the path is read as missing and launches nothing, like the accepted `..` risk in the mission.
- The configuration variables are read from the environment again in `refuse_inside_tree`, so `config_path` stays untouched for MIS-0054.
- The unit test for the Windows `APPDATA` case runs on any host; no binary test runs on Windows (accepted in the mission).

## Notebook candidates

None.
