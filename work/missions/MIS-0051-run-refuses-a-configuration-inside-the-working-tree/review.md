# MIS-0051 review

Reviewed head: `2d78c698c6c1a33de715ced9b9f8786026953bf5` (base `c92ea7d0b73d02c4b5af41a99c47ca43be744288`).

**Verdict: valid.** No blocking finding, no chore.

`run` and `run --dry-run` refuse a configuration path that, once symbolic links are resolved for the part that exists, is inside the current working tree or the main root. The refusal comes right after `config_path` and before `planted_config` and `read_config`, so nothing is launched, written or warned of first. `read_config` has one caller, so there is no second path to the file.

## Commands (at `2d78c69`)

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: 295, 417 (1 ignored, as before), 270, 247, 1, 2 passed; 0 failed.
- Old code, in a worktree outside the repository with its own target directory, at `2474b2c` (the binary tests, before the refusal code): the 6 new binary tests all FAIL (0 passed, 6 failed). The 5 unit tests of milestone 1 ran against the empty function at `b4a3770` per the report; I did not rerun them.

## Checklist

| Line | Covering test | Result |
| --- | --- | --- |
| `config_variable` as `config_location` used it, `None` exactly when it fails | the five `the_variable_*` and `there_is_no_variable_*` tests in `run/tests.rs` | pass |
| `XDG_CONFIG_HOME=<repo>/cfg`, both launches refused, one line with path, variable, `outside`, `fix:` | `a_config_in_the_working_tree_through_xdg_config_home_is_refused` | pass; fails on old code |
| `HOME=<repo>`, `XDG_CONFIG_HOME` removed then empty, names `HOME`, never the other | `a_config_in_the_working_tree_through_home_is_refused_naming_home` | pass; fails on old code |
| Missing folder in the tree is refused, not "does not exist" | `a_config_that_does_not_exist_yet_in_the_working_tree_is_refused_not_reported_missing` | pass; fails on old code |
| Link from outside to `<repo>/cfg` and to `<repo>` | `a_link_from_outside_into_the_working_tree_is_refused` | pass; fails on old code |
| Link in the tree pointing out is used; retargeted into the tree it is refused | `a_link_from_the_working_tree_is_judged_by_where_it_leads` | pass; fails on old code (second half) |
| Run in a worktree, variable in the main tree and in the worktree | `a_config_in_the_main_tree_or_the_worktree_is_refused_for_a_run_in_a_worktree` | pass; fails on old code |
| Each refusal: mark absent, refs and `git status` unchanged, planted command not run | `refused_in_tree`, called by each test above, with `Setup::plant` | pass |
| Outside configuration read as before, existing tests pass | whole workspace green; the diff of the two existing test files only adds lines | pass |
| fmt, clippy, tests, code rules | above; no unwrap, panic or `_` match in the new code; `main_root` only made `pub` | pass |
| Report maps lines to tests | `report.md` | yes |

## What I tried to break

All from a scratch copy of the tests at the reviewed head (a temporary test, then deleted), with `LAUNCHES[0]` and `XDG_CONFIG_HOME` set to:

- `<outside>/../<repo>/cfg`, a `..` through an existing outside folder back into the tree: refused.
- `<repo>/cfg/` with a trailing slash, and `<repo>/cfg/../cfg`: refused.
- `<repo>/new/../cfg`, `..` after a missing component: refused (fails closed; the accepted risk in the mission is the other direction).
- `<repo>/README.md/x`, a file as a path component: refused, not an error.

In each case the exit code was 1 and the agent did not run. No attempt got a configuration in the tree read. I did not run concurrency tests five times: the mission adds none and no thread or lock code.

## Process checks

- Tests before code: `b4a3770` tests, `77ddc1f` code (milestone 1); `2474b2c` tests, `88e4cdb` code (milestone 2). `2474b2c` compiles and runs alone.
- Touched files: `run.rs`, `run/tests.rs`, `tests/cli/run.rs`, `store/worktree.rs`, plus the mission's `report.md`. All inside `touches`.
- No dependency added. No existing assertion weakened or removed: the diff has one deletion, the `pub(crate)` to `pub` line.
- Bypass: `overview/projects.rs` calls `config_location` but only to show the path; the mission lists it as unchanged.

## Notebook candidates

None.

## Notebook upkeep

- NB-0065: propose `fixed` by `88e4cdb`. The reproductions with `XDG_CONFIG_HOME=<repo>` and `HOME=<repo>` are refused by `a_config_in_the_working_tree_through_xdg_config_home_is_refused` and `..._through_home_is_refused_naming_home`.
