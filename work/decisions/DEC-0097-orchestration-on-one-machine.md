+++
id = "DEC-0097"
title = "Orchestration on one machine: up to three building agents, no process left behind, no launcher that ignores SIGHUP"
status = "accepted"
amended_by = ["DEC-0103"]
kind = "process"
+++

## Context

On 2026-12-02 the orchestrator ran up to three agents at once, each in its own worktree with its own `CARGO_TARGET_DIR`, on a 4-core container. Suites then ran 1.9 to 3.3 times slower than with one other agent, and four `minifactory view` processes started by a reviewer in tmux survived the end of their terminal for two hours, at about 75 % of a CPU each, ignoring SIGTERM (NB-0302).

The spike of the same day (`work/spikes/2026-12-02/SPK-DEC-0093-0097.md`) separated the two causes:

- On an otherwise idle machine, full test runs in parallel slow down by 1.24 times for two and 1.42 times for three; work done per hour rises from 9 full runs for one to 14.4 for two and 18.9 for three. The large slowdowns seen earlier came with the orphaned views, not with the number of agents.
- The CLI test suite itself can leave a view spinning: two were found after one run.
- Seeding a new worktree's build folder from the main one saves about 20 s (50 s to 28 s to the first build), for 3 GB of disk per worktree.
- A run launched through `nohup` ignores SIGHUP in every child: six signal tests failed and a view was left behind.

## Choice

- Up to three agents that build or test run at once on a 4-core machine.
- No seeding of build folders: the gain does not pay for the disk.
- The prompts tell every agent to end any `minifactory view` or other long-lived process it started, with `kill -9` if it does not end, before it reports. The orchestrator ends any such process still running when an agent reports, and after any full run of the CLI test suite, until MIS-0109 is merged.
- No test run and no agent is launched through `nohup` or any wrapper that ignores SIGHUP; a detached run uses `setsid`.
- The orchestrator removes a worktree and its build folder once its mission is merged.

## Consequences

- `work/FLOW.md` and the prompts change (MIS-0112).
- NB-0302 is fixed in the product by MIS-0109; the rule on processes stays as a guard for any long-lived process.
- Expected effect: suites at the speed measured on an idle machine, and three missions in flight without the slowdowns of 2026-12-02.
