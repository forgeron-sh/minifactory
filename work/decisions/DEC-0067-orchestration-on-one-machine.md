+++
id = "DEC-0067"
title = "Orchestration on one machine: at most two building agents, warm build folders, and no process left behind"
status = "proposed"
kind = "process"
+++

## Context

On 2026-12-02 the orchestrator ran up to three agents at once, each in its own worktree with its own `CARGO_TARGET_DIR`, on a 4-core container:

- With three agents building and testing, each suite ran 1.9 to 3.3 times slower than with one other agent: binary unit tests 129 s to 381 s, CLI end-to-end 285 s to 539 s, store 66 s to 220 s. Three agents finished later than two would have.
- Every worktree compiled the workspace from nothing: nine build folders of 0.7 to 3.8 GB, 23 GB in all. The 9 to 14 minutes between a coder's launch and its first commit include that compile.
- Four `minifactory view` processes started by a reviewer in tmux survived the end of their terminal for two hours, at about 75 % of a CPU each, and ignored SIGTERM (NB-0302).

## Choice

- At most two agents that build or test run at once on a 4-core machine. A third mission waits for one of them to end.
- Before launching an agent in a new worktree, the orchestrator seeds its build folder from the main checkout's, with `cp -a --reflink=auto`, when the main checkout's build folder was built from an ancestor of the worktree's base commit.
- The prompts tell every agent that starts `minifactory view` or any long-lived process to end it before it reports, and the orchestrator ends any such process still running when an agent reports.
- The orchestrator removes a worktree and its build folder once its mission is merged.

## Consequences

- `work/FLOW.md` and the prompts change (MIS-0112).
- NB-0302 is fixed in the product by MIS-0109; the rule on processes stays as a guard for any long-lived process.
- Expected effect: suites at the speed measured with one other agent, and 3 to 8 minutes less before a coder's first commit.
