+++
id = "DEC-0004"
title = "One drive per mission: a real folder, saved in a git ref, with a structure the CLI imposes"
status = "proposed"
kind = "architecture"
+++

## Context

Agents need a scratch space that survives a crash, that a later session or the reviewer can read, and that they use with `ls`, `cat` and `grep` instead of a special API.

## Choice

- A drive is a real folder in the agent's working environment. A git ref points to a commit whose tree is the folder, so saving is committing and pushing it, and restoring is checking it out. The folder is excluded from the code's git.
- One drive per mission. The CLI creates its structure: `milestones/<id>/`, `fixes/<round>/` and `findings/`.
- One writer at a time (the coder, then the fixer), so there is nothing to merge.
- Synchronization: at the boundaries the CLI knows (milestone start and end, resume after a crash), and continuously by a `minifactory drive watch` daemon that batches writes after a few seconds without change, in the way of Notion. An agent may also declare that it starts and finishes a set of file edits, so one coherent batch is pushed instead of half-written files. Start and end of every edit appear in the logs.
- A drive write is not a state change: like a comment, it works offline and catches up on the next sync. A failed push never blocks the agent.
- Text only, a size cap, no secrets. A CLI command cleans a drive up after the mission lands or is canceled.

## Consequences

- Whether the daemon, a hook on the agent's writes, or both is decided by a small spike before building.
- Size cap, format and cleanup of a canceled mission are still to set.
