+++
id = "DEC-0033"
title = "run refuses an agent configuration whose path is inside the working tree"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0013 moved the agent configuration of `run` out of the repository, so that a session cannot rewrite the command the next session runs. Its path comes from `XDG_CONFIG_HOME` or `HOME` on Unix, `APPDATA` on Windows (`config_location`, `crates/minifactory-cli/src/run.rs`).

Those variables can point into the working tree: a dotfiles repository at `$HOME`, or a human who exports `XDG_CONFIG_HOME=$PWD`. `run` then reads a file that sessions can write. This was reproduced with the binary at `c373925` (NB-0065). It is DEC-0013 applied as written.

The supervising agent recommended refusing that path. The human approved that recommendation on 2026-11-27 and delegated the writing of this decision. It is accepted on that delegation.

## Choice

- `run` computes the configuration path as DEC-0013 says.
- It refuses to run when that path is inside the working tree of the repository it opens. That tree holds the mission worktrees of DEC-0022, under `.minifactory/worktrees/`. The path and the tree are compared after symbolic links are resolved, for the part of the path that exists.
- The refusal is one line. It names the path, the variable it came from, and says to set that variable outside the working tree. `run` launches nothing and writes nothing.
- No option or variable of Minifactory lifts the refusal.

## Consequences

- This amends DEC-0013. It replaces DEC-0013's first point, "`run` reads its configuration from one file per user and machine, never from the repository", whose path rules stay, with the same rule plus this refusal. DEC-0013's other points stand.
- A human with a dotfiles repository at `$HOME` sets `XDG_CONFIG_HOME` to a folder outside it.
- `orchestrate` launches `run`, so it gets the refusal on its first launch, a stop like any other.
- NB-0065 is settled by the mission that implements this decision: about ten lines in `run.rs` and a test.
