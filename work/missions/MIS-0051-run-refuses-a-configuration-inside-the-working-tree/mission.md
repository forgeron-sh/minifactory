+++
id = "MIS-0051"
title = "run refuses an agent configuration whose path is inside the working tree"
status = "ready"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0013", "DEC-0022", "DEC-0033"]
context = ["CLAUDE.md", "work/decisions/DEC-0033-a-configuration-inside-the-working-tree-is-refused.md", "work/decisions/DEC-0013-agent-config-outside-the-repository.md", "work/notebook/NB-0065-when-xdg-config-home-or-home-with-xdg-config-home-.md", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/tests/cli/run.rs", "crates/minifactory-store/src/worktree.rs"]
touches = [
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/tests/cli/run.rs",
  "crates/minifactory-store/src/worktree.rs",
]
drives = []
+++

## Objective

Today `minifactory run` computes its configuration path from `XDG_CONFIG_HOME` or `HOME` on Unix, `APPDATA` on Windows (`config_location` in `run.rs`, DEC-0013), and reads the file wherever that path lands, the working tree included: NB-0065 reproduced it with `XDG_CONFIG_HOME=<repo>` and with `HOME=<repo>`. DEC-0033 (accepted, amends DEC-0013) refuses that path. After this mission, `run` and `run --dry-run` stop with one line that names the path, the variable it came from and the fix, launch nothing and write nothing, when the configuration path, after symbolic links are resolved for the part that exists, is inside the working tree `run` is invoked in or inside the main working tree that holds the mission worktrees of DEC-0022. A path outside both is read as today. `orchestrate` launches `run` in a mission worktree, so it gets the refusal through `run` with no change of its own.

## Scope

**Out of scope.**
- Any change to `orchestrate.rs` or its tests: it already turns a failed `run` into a stop (DEC-0033's consequences). The mission worktree case is proved by running `run` inside a worktree made by `minifactory worktree`.
- The signature and the results of `config_location`, and `overview/projects.rs`, which calls it: unchanged.
- Refusing a path whose unresolved form is inside the tree but whose resolved form is outside (a symbolic link in the tree pointing out). DEC-0033 compares after resolution; see Notes.
- Any option or variable that lifts the refusal: DEC-0033 forbids one.
- Checking the role marker in `run` beyond what it does today: MIS-0054 (DEC-0035) takes it.
- A bare repository (`Store::workdir` is `None`): there is no working tree to compare with; `run` behaves there as today.

**Accepted risks.**
- The `APPDATA` path on Windows is handled by the same code and its variable is unit-tested on any host (milestone 1), but no binary test runs on Windows: the CI and the test helpers run on Unix only.
- Between the check and the read, another process could replace a component of the path with a symbolic link into the tree. Accepted: no session of this `run` exists yet, and DEC-0013 already accepts that an agent outside its sandbox can write the user's configuration directory.
- A `..` after a component that does not exist is appended as written to the resolved part. The kernel cannot reach a file through a missing folder, so such a path is read as missing and launches nothing.
- In a linked worktree of a bare repository, the main root (the parent of the shared git directory) is a folder that holds the bare repository, not a working tree: a configuration under it is refused. Accepted: Minifactory places its worktrees under that root already (`Store::worktree_path`), and the refusal fails closed.

**Review focus.**
- A configuration file that does not exist yet, inside the tree: refused, not reported as missing (milestone 2).
- A symbolic link outside the tree pointing into it, at the variable's folder and at the tree root with nothing under it yet (milestone 2).
- `run` invoked in a mission worktree with the variable pointing into the main working tree, which is not the worktree's own root (milestone 2).
- The message naming `HOME` when `XDG_CONFIG_HOME` is unset or empty, and never the other variable (milestones 1 and 2).
- A refusal after the session is recorded or after the planted-file warning, so something is written or printed first (milestone 2).

## Milestones

1. **The variable that placed the configuration, tests first.** A pure function in `run.rs`, `config_variable(platform: Platform, vars: &ConfigVars<'_>) -> Option<&'static str>`, next to `config_location` (exists, unchanged), gives the name of the variable `config_location` used: on Unix `"XDG_CONFIG_HOME"` when it is set to an absolute path, otherwise `"HOME"` when that is; on Windows `"APPDATA"` when it is set to an absolute path; `None` exactly when `config_location` fails. It reuses `set` and `absolute_on` (exist), so both functions apply one rule. Unit tests in `run/tests.rs`, next to the MIS-0016 tests and with `unix`, `windows` and `os` (exist), written first: `XDG_CONFIG_HOME` absolute gives `XDG_CONFIG_HOME`; `XDG_CONFIG_HOME` unset, empty or relative with `HOME` absolute gives `HOME`; neither absolute gives `None`; `APPDATA` `C:\Users\a\AppData\Roaming` and `\\server\share` on Windows give `APPDATA`, a relative or empty `APPDATA` gives `None`; for each input of these tests, the result is `None` exactly when `config_location` returns an error. Leaves the refusal to milestone 2.

2. **`run` refuses a configuration inside the working tree, tests first.** In `run`, right after `config_path` and before `planted_config` and `read_config`, the computed path is resolved: its longest existing ancestor through `std::fs::canonicalize`, the rest appended as written. It is refused when the result starts, by path components, with the canonical form of `Store::workdir` or of the main root (`Store::main_root`, exists in store `worktree.rs`, made `pub` with no other change). The refusal is a `Failure` with the `what` of `run`, a `why` naming the path as computed, the variable from milestone 1 and the tree it is inside, and the fix `set <VARIABLE> to a folder outside <tree>`; it is the same with `--dry-run`. When the tree or the main root cannot be resolved, `run` stops with that error, launching nothing. Binary tests in `tests/cli/run.rs`, with `Setup`, `run_vars`, `run_with`, `LAUNCHES`, `write_file`, `refs` and `git` (exist), written first, one per checklist case, each failing before the code. If `minifactory worktree MIS-0001` cannot be made on `Setup::new`'s mission, or a test needs a file outside `touches`, stop and say so in the report.

## Checklist

- [ ] `config_variable` gives `XDG_CONFIG_HOME`, `HOME` or `APPDATA` as `config_location` used it, and `None` exactly when `config_location` fails, for the Unix and Windows inputs listed in milestone 1. Shown by unit tests in `run/tests.rs` (milestone 1).
- [ ] With `XDG_CONFIG_HOME=<repo>/cfg` and a valid `<repo>/cfg/minifactory/agent.toml`, `minifactory run MIS-0001 coder --lane full`, and the same with `--dry-run`, exit non-zero with one stderr line containing `<repo>/cfg/minifactory/agent.toml`, `XDG_CONFIG_HOME`, `outside` and `fix:`; the agent does not run and stdout does not show its command. Binary test (milestone 2).
- [ ] With `HOME=<repo>` and `XDG_CONFIG_HOME` removed, then empty, and a valid `<repo>/.config/minifactory/agent.toml`, both launches of `LAUNCHES` are refused on one line containing the path, `HOME` and `fix:`, and not containing `XDG_CONFIG_HOME`. Binary test (milestone 2).
- [ ] With `XDG_CONFIG_HOME=<repo>/new`, where `<repo>/new` does not exist, both launches are refused naming the path, and the line does not contain `does not exist`. Binary test (milestone 2).
- [ ] With `XDG_CONFIG_HOME=<outside>/link`, a symbolic link outside the repository pointing at `<repo>/cfg` that holds a valid configuration, and again with a link pointing at `<repo>` itself and no `minifactory/` under it, both launches are refused naming `<outside>/link/minifactory/agent.toml` and `XDG_CONFIG_HOME`. Binary test (milestone 2).
- [ ] With `XDG_CONFIG_HOME=<repo>/link`, a symbolic link inside the repository pointing at a folder outside it that holds the setup's configuration, `run` launches the setup's agent as `a_config_in_xdg_config_home_is_used` shows; when the link is pointed at `<repo>/cfg` with the same configuration, both launches are refused. Binary test (milestone 2).
- [ ] In the worktree made by `minifactory worktree MIS-0001` (`<repo>/.minifactory/worktrees/MIS-0001`), `run` invoked there is refused with `XDG_CONFIG_HOME=<repo>/cfg` (the main working tree) and with `XDG_CONFIG_HOME=<worktree>/cfg` (its own tree), each holding a valid configuration. Binary test (milestone 2).
- [ ] On each refusal of the tests above: the setup's agent mark does not exist, `refs(<repo>)` and `git status --porcelain` in `<repo>` are the same before and after, and with a planted `.minifactory/agent.toml` (`Setup::plant`) the line is the refusal and the planted command does not run. Binary test (milestone 2).
- [ ] A configuration outside the repository is still read as before: the existing tests of `tests/cli/run.rs` pass unchanged, `a_config_in_xdg_config_home_is_used` and `a_config_in_home_is_used_when_xdg_config_home_is_unset` among them, and so do `run/tests.rs` and `tests/cli/orchestrate.rs` (milestone 2).
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0033 is the rule; DEC-0013 gives the path rules it keeps; NB-0065 is the reproduction this mission settles. `run.rs` holds `config_location`, `config_path`, `planted_config` and the order of checks in `run`. `tests/cli/run.rs` holds `Setup`, whose `xdg` and `home` folders are outside the repository, and the refusal helpers to follow (`config_refused`, `no_absolute_home_or_xdg_config_home_is_refused_naming_both`). Store `worktree.rs` holds `main_root`, the root that DEC-0022's worktrees live under.

**Choices made by the author** (the human delegated them).
- The trees compared are the current working tree (`Store::workdir`) and the main root. `orchestrate` runs `run` with the mission worktree as its current directory, so the worktree's own root alone would miss a configuration in the main tree, which DEC-0033 names as holding the worktrees; the current tree alone also covers a linked worktree made outside `.minifactory/worktrees/`.
- `main_root` is made `pub` rather than copied into the CLI: one rule for where the main tree is. Its error goes through `Failure::store`.
- Which variable placed the path is a new function, not a new return value of `config_location`: `overview/projects.rs` calls `config_location` and stays untouched, and the parallel mission MIS-0054 may edit files around it.
- A symbolic link inside the tree pointing outside is allowed, because DEC-0033 compares after resolution. It stays safe under DEC-0013's assumption: a sandboxed session writes only its tree, so a link it retargets can point only into the tree, which the resolved comparison refuses; the checklist proves that retargeting.
- The path named in the message is the one computed from the variable, not the resolved one: it is what the human set and can recognise. The tree named is the canonical root it was found inside.
- The check sits before `planted_config` and `read_config`, so the refusal is the only output, a missing file inside the tree is refused rather than reported missing, and `--dry-run` refuses as a launch does (as `deadline` already does).
- `difficulty` is `medium`: the diff is small and tests decide it, but resolving a path that exists only in part, through links, is new code, and it is a security rule. `model` is `sonnet`, the coder's model at every difficulty in `work/FLOW.md`.

**Existing code to reuse.** `config_location`, `set`, `absolute_on`, `Platform`, `ConfigVars`, `config_path` and `Failure::new` in `run.rs`; `unix`, `windows`, `os` in `run/tests.rs`; `Setup`, `run_vars`, `run_with`, `plant`, `ran`, `LAUNCHES` in `tests/cli/run.rs`; `write_file`, `refs`, `git` and `Repo::outside` in `tests/cli/common.rs` (use, do not edit); `Store::main_root` and `Store::workdir` in the store.

**Parallel work.** MIS-0054 may edit `run.rs` for the role marker. Keep this mission's change in `run.rs` to the new function and the lines next to `config_path` in `run`, and do not reformat or move other code there.

**Stop conditions.** Stop and say so in the report when:
- an existing test of `tests/cli/run.rs`, `run/tests.rs` or `tests/cli/orchestrate.rs` must change to pass;
- the refusal needs a change to `config_location`'s signature or to a file outside `touches`;
- `main_root` cannot become `pub` without changing its behaviour.

**Notebook.** This mission settles NB-0065.
