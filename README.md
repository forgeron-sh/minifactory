# Minifactory

A mini-factory for software built by agents, supervised by a human, with git as its only infrastructure.

A mission is validated by a human, built milestone by milestone by a coder agent, judged by a fresh reviewer, and corrected by a fixer until it passes or is flagged as a problem. Everything agents do is declared to the CLI, so a human can see at any moment who is doing what.

This repository restarts the project. The previous attempt lives in `forgeron-sh/minifactory-legacy`.

## Status

The `minifactory` CLI runs the whole cycle on a local machine: decisions, missions, agent sessions launched through `run` (missions, or one phase with `--step`) or `orchestrate` (the queue), review, fix rounds and a checked merge. [`docs/getting-started.md`](docs/getting-started.md) takes a project from `init` to a merged mission. The direction is in [`docs/direction.fr.md`](docs/direction.fr.md) and the decisions in [`work/decisions/`](work/decisions/).

## Layout

| Path | What |
| --- | --- |
| `work/` | decisions and missions of this repository, as plain files (no dogfooding, see DEC-0001) |
| `docs/` | the direction and the notes about the legacy code |
| `crates/minifactory-model` | data model and rules, no I/O |
| `crates/minifactory-cli` | the `minifactory` binary |

## Licence

Apache-2.0.
