+++
id = "MIS-0016"
title = "run: read the agent configuration from the user's configuration directory"
status = "draft"
lane = "full"
difficulty = "medium"
model = "opus"
decided = ["DEC-0010", "DEC-0013"]
context = ["CLAUDE.md", "work/decisions/DEC-0013-agent-config-outside-the-repository.md", "work/notebook/NB-0052-the-agent-config-is-writable-by-the-sessions.md", "crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/tests/cli/run.rs"]
touches = ["crates/minifactory-cli/src/run.rs", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/run/tests.rs", "crates/minifactory-cli/tests/cli/run.rs", "crates/minifactory-cli/tests/cli/common.rs"]
drives = []
+++

## Objective

`minifactory run` reads `.minifactory/agent.toml` from the working tree (`config_path` in `crates/minifactory-cli/src/run.rs`), which agent sessions can write (NB-0052). After this mission, per DEC-0013, it reads the file from the user's configuration directory only: `$XDG_CONFIG_HOME/minifactory/agent.toml` (when `XDG_CONFIG_HOME` is absolute) or `$HOME/.config/minifactory/agent.toml` on Unix, `%APPDATA%\minifactory\agent.toml` on Windows. A file left in the working tree is never read and draws one warning line. The format of the file does not change. The help text of `run` in `crates/minifactory-cli/src/cli.rs`, which names the old path, names the new one.

## Scope

**Out of scope.**
- Any change to the file's format, the launch plan, the timeout or signal handling (MIS-0014).
- An option or environment variable to override the path: DEC-0013 excludes it.
- Moving an existing file for the user: `run` says where to put it; it never moves or deletes a file.
- Tests on Windows: CI runs Linux. The Windows path is a pure function tested on Linux.

**Accepted risks.**
- An agent that runs as the same OS user with an unrestricted shell can write the user's configuration directory (DEC-0013, Consequences).
- `HOME` unset or relative and `XDG_CONFIG_HOME` unset or relative on Unix: `run` refuses with one line naming both variables; it never falls back to the working tree.

**Review focus.**
- Any path through which `run` still reads the working tree's `.minifactory/agent.toml`: milestone 2, end to end with a file planted there.
- The resolution order of `XDG_CONFIG_HOME` and `HOME`, a relative value of each: milestone 1.

## Milestones

1. **Where the configuration is, as a pure function, tests first.** In `run.rs` (exists), a pure function takes the values of `XDG_CONFIG_HOME`, `HOME` and `APPDATA` and the platform (Unix or Windows), and returns the configuration path or a refusal. Unix: `XDG_CONFIG_HOME` absolute gives `<it>/minifactory/agent.toml`; otherwise `HOME` absolute gives `<it>/.config/minifactory/agent.toml`; otherwise a refusal naming both variables. Windows: `APPDATA` absolute gives `<it>\minifactory\agent.toml`; otherwise a refusal naming `APPDATA`. An empty value counts as unset. Unit tests in `run/tests.rs` written first, one per case: XDG set; XDG empty and HOME set; XDG relative and HOME set; both unset; HOME relative; Windows set; Windows unset; Windows relative. Leaves the wiring to milestone 2.

2. **run reads only that file, end to end, tests first.** `config_path` uses the function of milestone 1 with the process's environment, and no longer looks at the working tree. When `.minifactory/agent.toml` exists in the working tree, `run` (and `run --dry-run`) prints one warning line on stderr naming that file and the path it reads instead, and goes on. When the configuration file is missing, the refusal names the path looked at and the format, as today's message does for the old path. End-to-end tests in `tests/cli/run.rs`, written first, with `HOME` and `XDG_CONFIG_HOME` pointed at temporary directories: a config in `$XDG_CONFIG_HOME/minifactory/` is used; with `XDG_CONFIG_HOME` unset, one in `$HOME/.config/minifactory/` is used; a config only in the working tree is not used (the refusal names the user path, and the planted command never runs); a config in both places uses the user's, warns once naming the working-tree file, and the planted command never runs. The existing end-to-end tests of `run` move their configuration from the working tree to the temporary configuration directory: a setup change, every assertion stays; the report lists them.

## Checklist

- [ ] The path function returns the path or the refusal written in milestone 1 for each of the eight cases listed there, shown by unit tests that fail before the code.
- [ ] `run` uses `$XDG_CONFIG_HOME/minifactory/agent.toml`, and with `XDG_CONFIG_HOME` unset `$HOME/.config/minifactory/agent.toml`, shown by end-to-end tests.
- [ ] A command planted in the working tree's `.minifactory/agent.toml` is never launched, with or without a user configuration, and with a user configuration one warning line names the planted file, shown by end-to-end tests that fail before the change.
- [ ] A missing user configuration is refused with one line naming the path looked at and the format, shown by an end-to-end test.
- [ ] `HOME` and `XDG_CONFIG_HOME` both unset or relative are refused with one line naming both, and nothing is launched, shown by an end-to-end test.
- [ ] Preserved behaviour: the existing tests of `run` pass with their assertions unchanged after their configuration moves to the temporary configuration directory; the report lists each changed setup.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

DEC-0013 is the rule; NB-0052 is the defect it settles (the reviewer proposes it `fixed`). The end-to-end tests run the compiled binary, so they set `HOME` and `XDG_CONFIG_HOME` on the child process; never write to the real home directory. No new dependency: the three variables are read with `std::env::var_os`. If a change is needed outside `touches`, stop and say so in the report: in particular, if another test file writes `.minifactory/agent.toml`, name it before changing it.
