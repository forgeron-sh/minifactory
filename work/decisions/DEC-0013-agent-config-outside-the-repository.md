+++
id = "DEC-0013"
title = "The agent configuration of run lives in the user's configuration directory, outside the repository"
status = "accepted"
amended_by = ["DEC-0074", "DEC-0086"]
kind = "architecture"
+++

## Context

`minifactory run` (MIS-0010) reads the command to launch from `.minifactory/agent.toml` in the working tree. Agent sessions write to that working tree, so a coder session can rewrite the command, and the role marker, that the human's next `run reviewer` executes (NB-0052). The human asked on 2026-11-25 for the file to move to `~/.config/minifactory/`, and accepted this decision in the same instruction.

## Choice

- `run` reads its configuration from one file per user and machine, never from the repository:
  - on Unix (Linux and macOS): `$XDG_CONFIG_HOME/minifactory/agent.toml` when `XDG_CONFIG_HOME` is set to an absolute path, otherwise `$HOME/.config/minifactory/agent.toml`;
  - on Windows: `%APPDATA%\minifactory\agent.toml`.
- No environment variable or option of Minifactory overrides that path: a session could set it for the commands it runs itself, and nothing gains from it.
- A file still at `.minifactory/agent.toml` in the working tree is never read. `run` prints one warning line that names it and says where the configuration is read from.
- When the file is missing, `run` names the path it looked at and the format to write there.

## Consequences

- Each machine has its own configuration, which matches what it is: the agent command depends on what is installed there. A fresh clone has none until the user writes it.
- A coder session can no longer change the next session's command through the repository, a commit or its working tree. An agent that runs as the same operating system user with an unrestricted shell can still write the user's configuration directory: the remaining protection is the agent's own sandbox, which limits its writes to its working tree. Accepted, as DEC-0010 accepts detection after the fact.
- NB-0052 is settled by the mission that implements this decision.
