+++
id = "MIS-0167"
title = "Queue: the server starts each job by itself when a runner is free, the `dispatch` setting, and `run` as a request to the server"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0110", "DEC-0102", "DEC-0104", "DEC-0109", "DEC-0021", "DEC-0064", "DEC-0074", "DEC-0080"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0102-work-waits-in-one-queue-per-project-and-runners-claim-it-on-a-lease.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "work/decisions/DEC-0109-the-server-is-the-only-store-and-the-git-refs-store-is-removed.md",
  "work/decisions/DEC-0110-the-cli-is-the-factory-and-the-server-starts-the-work-by-itself.md",
  "work/decisions/DEC-0064-a-mission-goes-through-a-pull-request.md",
  "work/decisions/DEC-0110-the-cli-is-the-factory-and-the-server-starts-the-work-by-itself.md",
  "crates/minifactory-cli/src/next_step.rs",
]
touches = [
  "crates/minifactory-model/src/schedule.rs",
  "crates/minifactory-model/src/schedule/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/settings.rs",
  "crates/minifactory-model/src/change/runs.rs",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/settings.rs",
  "crates/minifactory-cli/src/client/mod.rs",
  "crates/minifactory-cli/src/view/factory.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

This mission delivers the server's own dispatch on the queue, end to end (DEC-0110): there is no `orchestrate` command. It is one slice of the feature below, first written as one mission, MIS-0151, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0166 merged first.

The feature as a whole, of which this slice does only its own milestones:

> Today the decision of which session a mission needs next is `next_step`, a pure function that MIS-0147 left in the CLI's `next_step.rs` when it removed `orchestrate` (DEC-0110). After the three queue slices, `next_step` lives in `minifactory-model` and the server calls it after each write to create the job the flow calls for: one session to run with its needs (role, model, agent tool, whether it builds, priority, budget). Runners claim jobs with a runner token and get a job token and a lease; a heartbeat renews it; an expired lease puts the job back. The server starts each job by itself as soon as a runner is free, unless the project's `dispatch` setting is `manual`, and `minifactory run` only asks the server to release a job. The server never launches a process: only runners do (MIS-0170).

## Scope

**Out of scope.**
- The move of `next_step` to `minifactory-model`: MIS-0165.
- Jobs, claims, leases and the budget stop: MIS-0166.
- The runner process and `machine.toml`: MIS-0152.
- Cloud runners and the MCP endpoint: MIS-0153.
- Changing the flow itself: the moved function gives the same steps as `next_step` does today.
- The code backend and the merge: MIS-0127.

**Accepted risks.**
- Until MIS-0170, jobs are claimed only by tests and fake runners.
- A `run` typed with no runner free is queued, not refused: it prints where the job waits.

## Milestones

1. **The server dispatches, `run` asks.** The answer "queue not available yet" that MIS-0147 gave `run` is replaced by the request below. After each write the server hands each job to a free runner that meets its needs, with no command; the factory setting `dispatch` is `auto` or `manual`, and under `manual` jobs wait `held`. `minifactory run <MIS-ID>...` and `run --triage` only ask the server to release a job and print where it waits; they start nothing locally. A test drives one mission from `ready` to merged with a fake runner and the recorded GitHub of MIS-0127.

## Checklist

- [x] Two fake runners never get the same job, one mission runs from `ready` to merged under `auto`, `manual` holds jobs until `run` releases them, and `run` launches no process, shown by tests against an in-process server.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [x] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0151; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the report of MIS-0146 first, once merged.
- Why `next_step.rs`: `next_step` is the decision to move; it is pure and sits there since MIS-0147 removed `orchestrate` (DEC-0110). Move it, do not rewrite it.
- MIS-0147 (all its pull requests, which remove `orchestrate`, `merge` and local `run`) and MIS-0157 and MIS-0158 (the flow this mission moves) must be merged first. MIS-0180 too: the budget and `dispatch` are read from Settings. If any is not, stop.
- Author's choices: the lease is 5 minutes and the heartbeat 60 s (DEC-0102); the job token is a token of kind `job` in the table MIS-0146 made, with the job's id.
- Tests made false: the tests of `next_step` in `crates/minifactory-cli/src/next_step.rs` move to the model, unchanged in what they assert. Search run: `git grep -n "next_step" crates/` (list hits in the report).
