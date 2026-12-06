+++
id = "RSK-0187"
type = "RSK"
title = "Since run pipes the agent's output, a background descendant left by an agent that exits normally delays run…"
status = "triage"
priority = ""
source = "NB-0187, MIS-0059 review 1, candidate 1"
closed_by = ""
+++

## What

Since `run` pipes the agent's output, a background descendant left by an agent that exits normally delays `run` by 2 s, then its output is lost (not forwarded, not logged) and it gets EPIPE or SIGPIPE once `run` exits. Before the pipes, its output reached the terminal.

## Where

- Note: `work/archive/notebook/NB-0187-a-background-descendant-loses-its-output.md` (kind `risk`)
- File: crates/minifactory-cli/src/run.rs
- Commit: 79136b9
- Actor: agent
- Evidence: reproduced
- Disposition: none
