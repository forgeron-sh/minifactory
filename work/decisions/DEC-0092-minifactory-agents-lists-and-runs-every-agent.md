+++
id = "DEC-0092"
title = "`minifactory agents` lists every agent and gives each one the same verbs: run, instructions, status, history; AGENTS.md is written by `minifactory agents file`"
status = "accepted"
amended_by = ["DEC-0114"]
kind = "architecture"
+++

## Context

The CLI launches mission roles through `minifactory run <MIS-ID>`, and prints a role's method with `minifactory instructions <ROLE>`. The factory now has agents that work on no single mission:

- the inspection (DEC-0091);
- the steward;
- the product role;
- the bench.

They have no command of their own. On 2026-12-04 the human asked for one namespace, where every agent is found and used the same way:

- `minifactory agents list`;
- `minifactory agents inspection run`;
- `minifactory agents inspection instructions`;
- `minifactory agents inspection --help`.

`minifactory agents` already exists: it writes `AGENTS.md` from the accepted decisions.

## Choice

**One namespace.**

- `minifactory agents list` prints one line per agent:
  - its name;
  - its kind: `mission`, launched on a mission, or `factory`, launched on the project;
  - what starts it;
  - its model;
  - its last run.
- `minifactory agents <name>` takes the same verbs for every agent:

| Verb | Does |
| --- | --- |
| `run` | Launches a factory agent on the project, as `run` launches a role: from `agent.toml`, logged as a session. For a mission agent it is refused, and the message names `minifactory run <MIS-ID>`. |
| `instructions` | Prints the agent's method from the instructions set, as `minifactory instructions` does today. |
| `status` | Says whether it runs now, when it ran last, and what starts it next ("in 12 missions", "when DEC-0091's alert fires"). |
| `history` | Lists its past sessions, with what each one wrote: an inspection report, tickets, improvements. |
| `--help` | Says what the agent is for, when it runs, what it reads and writes, and its verbs. |

**The agents.**

- Mission agents: `author`, `coder`, `reviewer`, `fixer`.
- Factory agents: `inspection`, `steward`, `product`, `bench`.

An agent is declared with its kind, what starts it, its skill and its reads and writes, so a new one joins the list without a change to the CLI's commands.

**The former commands.**

- `minifactory agents` with no verb, which wrote `AGENTS.md`, becomes `minifactory agents file`, with the same `--check`.
- `minifactory instructions <ROLE>` stays one release as an alias of `minifactory agents <ROLE> instructions`, then goes.
- The names `list` and `file` cannot name an agent.

## Consequences

- The CLI's `cli.rs` gains the `agents` group; one mission moves the two former commands and adds `list`, `status` and `history`.
- `run` on a factory agent needs the session machinery of `run` without a mission's worktree: the inspection works in the project's root and writes only records, never code.
- The view's Agents section of Settings and the sessions list name agents as `list` names them.
- A script that calls `minifactory agents` to write `AGENTS.md` breaks. The error names `minifactory agents file`.
