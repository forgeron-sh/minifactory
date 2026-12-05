+++
id = "DEC-0110"
title = "`minifactory` alone shows the factory, the server starts each job as soon as a runner is free, `run` only asks the server to queue a job and never executes locally, and the commands of the git-refs era go"
status = "accepted"
amended_by = ["DEC-0114"]
kind = "architecture"
+++

## Context

DEC-0109 makes the CLI a client of the server. MIS-0147 ports every command to that client. On 2026-12-05 the human asked to sort the commands before porting them, so that nothing is ported that is going to disappear:

- `minifactory` alone should show the factory.
- The factory should start work by itself as soon as a runner is ready, with no manual `run`, except when a setting requires a start. Ideally `run` would not even be needed.
- `run` must never execute a session on the machine it is typed on: it asks the server to run the job on a runner.
- `view` is not needed, `overview` makes no sense, and names such as `orchestrate` should say what happens where that is clearer.

Until now, `run` and `orchestrate` launched agent sessions in the foreground of the human's machine (DEC-0021), `view` and `view --all` opened the screens (DEC-0030, DEC-0098), `status` printed what waits on a human, and `sync` moved git refs (DEC-0006).

## Choice

**The server dispatches.**

- Each time a mission, a job or a runner changes, the server creates the jobs the flow calls for (DEC-0102) and hands each to a free runner that meets its needs (DEC-0103), by itself. Nobody types a command for a job to start.
- A factory setting, `dispatch`, says per project how that works: `auto` (the default) starts every job as soon as a runner is free; `manual` creates jobs but holds them in `held` until a human starts them. The `human` gate of the flow (DEC-0064) is not a dispatch setting and is unchanged.
- The server never launches a process. Only runners do (DEC-0102), so the foreground orchestrator of DEC-0021 has no place: there is no `orchestrate` command. What a machine runs is the runner (`minifactory runner start`, DEC-0103), and the server is the orchestrator.

**`run` asks, it does not do.**

- `minifactory run <MIS-ID>...` sends the server a request to start the next job of each mission now: it releases a `held` job, or says the job is already running, queued or not due. `minifactory run --steward` asks for a steward job (DEC-0051). Under `auto` it is almost never needed and says so when it finds nothing to release.
- It prints the job's identifier and where it waits (queued, or leased by which runner) and returns. It does not wait for the session and starts no agent on this machine, with no flag to change that.
- `--step`, `--dry-run`, `--timeout` and the hidden `--launch` are removed. A timeout is a property of the job, from Settings (DEC-0074).

**`minifactory` alone is the factory.**

- On a terminal, in a configured project, it opens the full-screen view of that project (DEC-0076, DEC-0082). Outside a configured project it lists the projects of `projects.toml` with what runs, what waits on a human and what is queued, which is what `overview` and `view --all` showed; Enter opens one.
- Without a terminal, or with `--json`, it prints once what `status` printed: what waits on a human, oldest first, then what runs and what is queued.
- `--read-only` stays, as a flag of the bare command.
- `view`, `view --all`, `overview` and `status` are removed as commands. The screens and their model stay; only the entry point changes.

**Removed with the git-refs era.**

| Command | Why |
| --- | --- |
| `sync` | there are no refs to fetch and push (DEC-0109) |
| `merge` | the server merges the change through the code backend (DEC-0107, MIS-0158) |
| `orchestrate` | the server dispatches and runners run (above) |
| `notebook`, `note import` | no import of a git-refs project (DEC-0109); notes are read with `notes` |
| `events ingest` | the machine's spool sends events and the server ingests them (DEC-0106) |

**Renamed.** `init --authority REMOTE` becomes `init --server URL`: a project's authority is a server, not a git remote.

**Kept, on the client.** `init`, `list`, `show`, `search`, `diff`, `log`, `logs` (`-f`), `notes`, `answer`, `question`, `decision`, `initiative`, `mission`, `milestone`, `review`, `fix`, `drive`, `note`, `rules check`, `agents`, `instructions`, `events query`, and the commands on the code: `checks`, `check mission`, `worktree`. Later missions rename or merge some of them as their kind changes (initiatives into deliveries, notes into tickets); this decision does not.

## Consequences

- MIS-0147 ports only the kept commands and deletes the removed ones with the store. Its `run` is the request above, answered by a clear "queue not available yet" until the queue exists in the protocol (MIS-0166).
- MIS-0167 is no longer "`orchestrate` claims what it launches": it is the server's dispatch, the `dispatch` setting and `run` as a request. MIS-0170's session runs under `runner start`, not under `run`.
- MIS-0123 and MIS-0150 keep the view and move its entry point to the bare command; the overview becomes the bare command outside a project.
- `next_step` stays a pure function, moved to the model by MIS-0165, and the server calls it.
- Amends, once accepted: DEC-0021 (the foreground orchestrator, already replaced by DEC-0102 and DEC-0103), DEC-0030 (the overview is the bare command outside a project), DEC-0098 and DEC-0076 where they name `view`, and DEC-0102 where jobs wait for a human to start them (only under `dispatch = "manual"`).
