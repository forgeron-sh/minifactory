+++
id = "DEC-0004"
title = "Drives are entities: real folders saved in git refs, bound to a mission or shared and permanent"
status = "accepted"
amended_by = ["DEC-0117"]
kind = "architecture"
+++

## Context

Agents need a scratch space that survives a crash, that a later session or the reviewer can read, and that they use with `ls`, `cat` and `grep` instead of a special API. The same mechanism must also serve memory that outlives a mission and is shared by several of them, such as the repository notebook (DEC-0005). So the drive is a general entity, not a feature of one mission.

## Choice

**What a drive is.** A named entity with these fields:

| Field | Values | Meaning |
| --- | --- | --- |
| `id`, `name` | text | how missions and agents refer to it |
| `scope` | `mission` or `shared` | bound to one mission, or usable by several |
| `lifetime` | `mission` or `permanent` | removed by a CLI command after the mission lands or is canceled, or kept |
| `layout` | `imposed` or `free` | the CLI creates the structure, or the writers choose it |
| `writers` | list of roles | who may write; default none |
| `readers` | list of roles | who may read; default all |

**What it is made of.** A real folder in the working environment, so agents use `ls`, `cat` and `grep`. A git ref points to a commit whose tree is that folder: saving is committing and pushing it, restoring is checking it out. The folder is excluded from the project's code history.

**The mission drive.** Every mission gets one automatically: scope `mission`, lifetime `mission`, imposed layout `milestones/<id>/`, `fixes/<round>/` (and `fixes/merge-<n>/` for a merge round, DEC-0042, added by MIS-0071 on the human's delegation of 2026-12-01) and `findings/`, writers `coder` then `fixer`, readers everyone. It is the drive of DEC-0003's progress tracking.

**Other drives.** A mission may declare more in its `mission.md`: create a new drive, shared and permanent or not, or use an existing one with read or write access, within the writers that drive allows. A human validates the mission, so a human validates every drive it creates or opens to a role.

**Access.** Read-only for roles that may not write, enforced by mounting the folder read-only and by a CLI check. A drive has one writer at a time so there is nothing to merge. A shared drive that several missions may write is written with one file per entry under unique names, or under a lease taken by the CLI.

**Synchronization.**

- At the boundaries the CLI knows: milestone start and end, resume after a crash.
- Continuously, by a `minifactory drive watch` daemon that batches writes after a few seconds without change, in the way of Notion.
- An agent may declare that it starts and finishes a set of file edits, so one coherent batch is pushed instead of half-written files. Start and end of every edit appear in the logs.
- A drive write is not a state change: like a comment, it works offline and catches up on the next sync. A failed push never blocks the agent.

**Limits.** Text only, a size cap per drive, no secrets. A CLI command cleans up a drive according to its lifetime.

## Consequences

- The repository notebook is a permanent shared drive, not a separate mechanism.
- Whether the daemon, a hook on the agent's writes, or both, is decided by a small spike before building.
- To set: the size cap, how two missions writing one shared drive are sequenced, and name collisions.
