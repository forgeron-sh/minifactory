# MIS-0016 review

Reviewed head: `c373925f59ad22c184d7d0e329dca80e809f7bdd` on `claude/mis-0016-agent-config` (base `claude/charming-keller-nq6s5p`, merge base `2b4a668`). The standard is `mission.md` at that head. Lane `full`.

Review started 2026-11-25 16:33 UTC, finished 16:38 UTC.

## Verdict: valid

No blocking finding. No chore: the report maps every checklist line to its tests and commands, and lists each changed setup.

## Commands

At `c373925`:

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, no warning |
| `cargo test --workspace` | exit 0: 64 (cli unit), 157 (cli e2e), 174 (model), 0, 121 (store e2e), 0, 1, 2; 0 failed |
| `cargo test -p minifactory-cli --bin minifactory run::tests` at `fb39d15` (tests commit, stub), own worktree and target dir | 8 failed (all eight new unit tests), 17 passed |
| `cargo test -p minifactory-cli --test cli run:: -- --skip the_deadline_starts_after_the_config_is_read` at `26096d7` (tests commit, old wiring), own worktree and target dir | 30 failed, 5 passed |
| `cargo test -p minifactory-cli --test cli run::`, five times in a row at `c373925` | 36 passed each time; 6.16 s, 6.30 s, 6.19 s, 6.20 s, 6.30 s |

The diff against the merge base touches `run.rs`, `cli.rs`, `run/tests.rs`, `tests/cli/run.rs` and the mission's own folder: all inside `touches`. (A two-dot diff against the base branch also shows DEC-0014, MIS-0017 and MIS-0018 removed: those were added to the base after the fork, not removed by this branch.)

## Checklist

U is `crates/minifactory-cli/src/run/tests.rs`, E is `crates/minifactory-cli/tests/cli/run.rs`.

| Line | Covering test | Holds |
| --- | --- | --- |
| Path function, eight cases, tests fail before | U `unix_xdg_config_home_set_is_used`, `unix_empty_xdg_config_home_falls_back_to_home`, `unix_relative_xdg_config_home_falls_back_to_home`, `unix_both_unset_is_refused_naming_both`, `unix_relative_home_is_refused_naming_both`, `windows_appdata_set_is_used`, `windows_appdata_unset_is_refused`, `windows_relative_appdata_is_refused`; all eight fail at `fb39d15` | yes |
| `$XDG_CONFIG_HOME/...`, else `$HOME/.config/...`, end to end | E `a_config_in_xdg_config_home_is_used`, `a_config_in_home_is_used_when_xdg_config_home_is_unset` (XDG unset, empty, relative; launch and dry run); both fail at `26096d7` (the old code looks in the working tree) | yes |
| Planted command never launched, with or without a user config; one warning with one | E `a_config_only_in_the_working_tree_is_not_used`, `a_config_in_both_places_uses_the_users_and_warns_once` (asserts exactly one stderr line naming both files, and the planted mark file absent); both fail at `26096d7` | yes |
| Missing user config: one line, path and format | E `a_missing_config_names_the_file_and_launches_nothing` (existing, now on the user path), `a_config_only_in_the_working_tree_is_not_used` (asserts `command = ` and `prompt = `) | yes |
| HOME and XDG both unset or relative: one line naming both, nothing launched | E `no_absolute_home_or_xdg_config_home_is_refused_naming_both` (unset, empty, relative; launch and dry run; agent and planted command both not run); fails at `26096d7` | yes |
| Preserved behaviour, setup-only changes, listed | diff of E `2b4a668..c373925`: the only removed lines are the old `Setup` doc line and the bodies of `config_path` and `config`; every other change adds `HOME`/`XDG_CONFIG_HOME` to children. No assertion removed or changed. The report lists the changed setups | yes |
| fmt, clippy, tests, code rules | commands above; new non-test code has no unwrap, panic, `let _ =` or unchecked index; `Platform` is matched without `_`; no dependency added | yes |
| Report maps each line | `report.md`, Checklist and Commands tables | yes |

## What I tried to break

Review focus 1, any path that still reads the working tree's `.minifactory/agent.toml`. `grep` of `src/` for `LOCAL_DIR`, `agent.toml` and `config_path`: the only use in `run.rs` is `planted_config`, which only calls `symlink_metadata` on the file to name it in the warning. With the binary at `c373925`, in a scratch repository outside this one with a ready MIS-0001, a planted config whose command touches `planted-ran`, and a user config in a temporary `XDG_CONFIG_HOME`:

- run from a subdirectory: the user's command is shown, one warning names the planted file at the root. Holds.
- planted file is a dangling symlink: still warned about, never followed. Holds.
- `XDG_CONFIG_HOME` set to the repository root, with a `minifactory/agent.toml` there: `run` reads it (dry run shows the planted command). Same with `XDG_CONFIG_HOME` unset and `HOME` set to the repository root, with `.config/minifactory/agent.toml`. This is DEC-0013's rule applied to an environment the invoking human chose; a session cannot change the human's environment. Note 1, not a block.
- `planted-ran` never appeared in any of these runs.

Review focus 2, resolution order and relative values: the unit tests cover XDG over HOME, empty as unset, relative XDG falling back, relative HOME refused with XDG unset and with XDG relative. By hand, `XDG_CONFIG_HOME` with `..` and a trailing slash is used verbatim (the path is not canonicalised, and the refusal names it as given). Holds.

Full-lane step 4, bypass: `config_location` is a pure function. `config_path` is private and takes only the process environment. No override variable or option exists: `run.rs` reads exactly three variables (`XDG_CONFIG_HOME`, `HOME`, `APPDATA`, lines 408 to 410), and `cli.rs` adds no option to `run`. No bypass found.

## Process checks

- Tests before code: `fb39d15` (unit tests and a stub returning `Err("")`) precedes `f0fea01`; `26096d7` (e2e tests) precedes `186eda2`. Each tests commit compiles alone: I built and ran both in separate worktrees.
- `the_deadline_starts_after_the_config_is_read` was skipped at `26096d7`, as the report says: on the old code its FIFO writer blocks. It passes at `c373925`.
- No dependency added. `common.rs` unchanged.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0016 review 1, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "c373925"
kind = "risk"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

When `XDG_CONFIG_HOME`, or `HOME` with `XDG_CONFIG_HOME` unset, points into the working tree `run` is invoked in (a dotfiles repository at `$HOME`, or a human who exports `XDG_CONFIG_HOME=$PWD`), the user configuration file is inside the working tree that sessions write, and `run` reads it. Reproduced with the binary at `c373925`: `XDG_CONFIG_HOME=<repo> minifactory run MIS-0001 coder --lane full --dry-run` shows the command from `<repo>/minifactory/agent.toml`; likewise `HOME=<repo>` with `<repo>/.config/minifactory/agent.toml`. It is DEC-0013's rule applied as written, and only the invoking human sets that environment, so it does not block.

A later mission could refuse a configuration path inside the working tree, about ten lines in `run.rs` plus a test; it needs a decision first, since DEC-0013 does not say so.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0016 review 1, note 2 (coder's candidate)"
file = "crates/minifactory-cli/src/main.rs"
commit = "c373925"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`run`'s warning about a planted `.minifactory/agent.toml` is an `Output` warning, which `main.rs` prints after the command returns, so for a launch the human sees it only after the session ends, possibly hours later. A dry run shows it at once. The mission asks for one warning line, not for its timing.

A later mission could print configuration warnings before the spawn; small, but it touches `main.rs` or the `Output` flow.
```

## Notebook upkeep

- NB-0052 (`crates/minifactory-cli/src/run.rs`, the agent config is writable by the sessions): propose `fixed` by `186eda2`. `run` no longer reads the working tree's file, shown by E `a_config_only_in_the_working_tree_is_not_used` and `a_config_in_both_places_uses_the_users_and_warns_once`. The residual case of note 1 above is a different path.
- NB-0051 (`run.rs`, two runs of one role both launch): untouched by this mission, stays `open`.
