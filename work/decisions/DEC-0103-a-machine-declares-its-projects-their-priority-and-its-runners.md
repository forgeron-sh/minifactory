+++
id = "DEC-0103"
title = "A machine is set up once: the projects it serves with a priority each, and pools of runners of several kinds (local, cloud, container), each with its agent tool, models and number of slots; one process runs them all"
status = "accepted"
amended_by = ["DEC-0104", "DEC-0111", "DEC-0113"]
kind = "architecture"
+++

## Context

DEC-0102 has runners claim jobs from each project's queue. On 2026-12-04 the human asked for one way to set up a machine:

- which projects it serves, with a priority for each;
- what it runs, mixing kinds, for example Claude cloud sessions and a number of local Codex sessions at once.

A runner that only starts a session in Claude's cloud uses almost nothing of its machine. A local runner that builds Rust uses a full share of it: DEC-0097 measured three on a 4-core machine.

## Choice

**Words.**

- A *machine* is one host that runs `minifactory runner`.
- A *runner* is one slot that runs one session at a time.
- A *pool* is a set of runners of one kind with the same tool and models.

**Kinds of runner.**

| Kind | Where the session runs | What bounds the number of slots |
| --- | --- | --- |
| `local` | on the machine, in a worktree | its cores and memory |
| `cloud` | a remote session the machine starts and follows, such as Claude Code on the web | the account's concurrency, quotas and budget |
| `container` | a container or VM the machine starts, such as Cloudflare Containers | cost per hour and budget |

**The machine file.**

- `machine.toml` lives in the user's configuration directory (DEC-0013), never in a repository. It holds no secret: tokens stay in the system's credential store.
- `minifactory machine setup` writes it by asking. `minifactory machine show` prints it with each pool's state.

```toml
name = "laptop"

[[project]]
url = "https://minifactory.example.workers.dev"
priority = 10

[[project]]
url = "https://other.example.workers.dev"
priority = 3
pools = ["claude-cloud"]   # this project only gets cloud runners

[[pool]]
name = "claude-cloud"
kind = "cloud"
tool = "claude-code"
models = ["opus", "sonnet"]
slots = 20
builds = true              # the cloud environment builds the project

[[pool]]
name = "codex-local"
kind = "local"
tool = "codex"
models = ["default"]
slots = 2
builds = true
```

**One process.**

- `minifactory runner start` reads the file, registers the machine with each project's server, and keeps one connection per project.
- When a slot is free, it asks the projects in turn, weighted by their priority: a project of priority 10 is asked ten times as often as one of priority 1, and is always asked first when both have work.
- A pool may be limited to some projects, and a project to some pools.
- Stopping the process lets each running session finish, unless asked to end now. Either way, every lease is returned, never left to expire.

**What the server sees.** Each machine, its pools, their free and busy slots, and the session in each busy slot. The view's Settings and the overview (DEC-0030) show them.

**Delegated sessions.**

- A `cloud` or `container` runner starts the session with the job's token alone, never the machine's runner token.
- It follows the session and renews the lease while the session lives.
- It returns the job when the session ends or can no longer be reached.

## Consequences

- One laptop can serve several projects with dozens of cloud sessions and two local ones, and a build server can serve every project of a team, with no change on the server.
- DEC-0097's three building agents on four cores becomes the default `slots` of a `local` pool on a 4-core machine. DEC-0021's single orchestrator becomes one `runner` process per machine.
- Starting a Claude Code cloud session from a program depends on what Anthropic exposes for that. The first mission on `cloud` runners checks it, and adds the kind only once it works end to end.
- The agent tools are pluggable per pool. A new tool needs its launcher and the way it reports tokens and cost, nothing on the server.
