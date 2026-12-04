+++
id = "DEC-0023"
title = "The repository names its checks in a tracked file, and the orchestrator runs them before any merge"
status = "accepted"
amended_by = ["DEC-0064"]
kind = "architecture"
+++

## Context

DEC-0021 merges only when "the repository's checks pass on the merged result", and DEC-0022 merges locally. Minifactory does not know which commands a repository's checks are: in this repository they are `cargo fmt`, `cargo clippy` and `cargo test`, written in `CLAUDE.md` and the CI file, read by agents but not by the CLI. The direction puts what runs against the code in the git tree, so it follows the code's version.

The human accepted this decision on 2026-11-26.

## Choice

- A repository names its checks in `.minifactory/checks.toml`, tracked in git: an ordered list, each with a `name` and a `command` (a program and its arguments, run without a shell), and an optional `timeout_seconds`.
- The orchestrator runs every check, in order, in the temporary worktree of the merged result (DEC-0022), and merges only when each exits 0. The first failure stops the run of checks; its name, exit code and the last lines of its output go into the inbox item, and the full output into a file of the mission's drive.
- A repository without the file has no checks: the orchestrator refuses to merge there and says to create it, rather than merging unchecked.
- `minifactory checks` runs the same list in the current directory, so a human or a reviewer runs exactly what the orchestrator runs.

## Consequences

- One list, versioned with the code, read by the orchestrator, the reviewer and the human alike.
- The CI file and `checks.toml` can disagree; keeping them aligned is the repository's business, and the CI may call `minifactory checks`.
- This repository gets a `checks.toml` with its three commands when the orchestrator is built.
