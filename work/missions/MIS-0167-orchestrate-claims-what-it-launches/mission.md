+++
id = "MIS-0167"
title = "Queue: the server starts each job by itself when a runner is free, the `dispatch` setting, and `run` as a request to the server"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0110", "DEC-0102", "DEC-0104", "DEC-0109", "DEC-0021", "DEC-0064", "DEC-0074", "DEC-0080"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0102-work-waits-in-one-queue-per-project-and-runners-claim-it-on-a-lease.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "work/decisions/DEC-0109-the-server-is-the-only-store-and-the-git-refs-store-is-removed.md",
  "work/decisions/DEC-0064-a-mission-goes-through-a-pull-request.md",
  "work/decisions/DEC-0110-the-cli-is-the-factory-and-the-server-starts-the-work-by-itself.md",
  "crates/minifactory-cli/src/next_step.rs",
]
touches = [
  "crates/minifactory-model/src/schedule.rs",
  "crates/minifactory-model/src/schedule/**",
  "crates/minifactory-model/src/lib.rs",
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

> Today `minifactory orchestrate` decides, on the human's machine, which session a mission needs next (`next_step` in `orchestrate.rs`, which MIS-0127 extended with `checks` and `human`), while the server drives the pull request (MIS-0127). After this mission that decision lives in `minifactory-model` as a pure function, and the server calls it natively after each write to create the job it calls for: one session to run with its needs (role, model, agent tool, whether it builds, priority, budget). Runners claim jobs with a runner token and get a job token and a lease; a heartbeat renews it; an expired lease puts the job back. No runner exists yet: MIS-0152 builds it, and this mission tests the queue through the protocol.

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

## Milestones

1. **The server dispatches, `run` asks.** After each write the server hands each job to a free runner that meets its needs, with no command; the factory setting `dispatch` is `auto` or `manual`, and under `manual` jobs wait `held`. `minifactory run <MIS-ID>...` and `run --steward` only ask the server to release a job and print where it waits; they start nothing locally. A test drives one mission from `ready` to merged with a fake runner and the recorded GitHub of MIS-0127.

## Checklist

- [ ] Two fake runners never get the same job, one mission runs from `ready` to merged under `auto`, `manual` holds jobs until `run` releases them, and `run` launches no process, shown by tests against an in-process server.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0151; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Read the report of MIS-0146 first, once merged.
- Why `orchestrate.rs`: `next_step` (line 86 when this mission was written) is the decision to move; it is pure. Move it, do not rewrite it.
- MIS-0147 and MIS-0127 must be merged first: they change `orchestrate.rs` and the flow this mission moves. MIS-0128 too: the budget is read from its Settings. If any is not, stop.
- Author's choices: the lease is 5 minutes and the heartbeat 60 s (DEC-0102); the job token is a token of kind `job` in the table MIS-0146 made, with the job's id.
- Tests made false: the tests of `next_step` in `crates/minifactory-cli/src/orchestrate/tests.rs` move to the model, unchanged in what they assert. Search run: `git grep -n "next_step" crates/` (list hits in the report).
