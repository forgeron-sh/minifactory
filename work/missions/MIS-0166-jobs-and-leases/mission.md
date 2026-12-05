+++
id = "MIS-0166"
title = "Queue: jobs created by the server's writer, claimed on a lease with a job token, matched by needs, priority and budget"
status = "draft"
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
  "crates/minifactory-cli/src/next_step.rs",
]
touches = [
  "crates/minifactory-model/src/schedule.rs",
  "crates/minifactory-model/src/schedule/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

This mission delivers jobs, claims, leases and the budget stop. It is one slice of the feature below, first written as one mission, MIS-0151, and cut on 2026-12-05 into slices of a few hours each. It needs MIS-0165, MIS-0180 merged first.

The feature as a whole, of which this slice does only its own milestones:

> Today the decision of which session a mission needs next is `next_step`, a pure function that MIS-0147 left in the CLI's `next_step.rs` when it removed `orchestrate` (DEC-0110). After the three queue slices, `next_step` lives in `minifactory-model` and the server calls it after each write to create the job the flow calls for: one session to run with its needs (role, model, agent tool, whether it builds, priority, budget). Runners claim jobs with a runner token and get a job token and a lease; a heartbeat renews it; an expired lease puts the job back. The server starts each job by itself as soon as a runner is free, unless the project's `dispatch` setting is `manual`, and `minifactory run` only asks the server to release a job. The server never launches a process: only runners do (MIS-0170).

## Scope

**Out of scope.**
- The move of `next_step` to `minifactory-model`: MIS-0165.
- The server's dispatch and `run` as a request (DEC-0110): MIS-0167.
- The runner process and `machine.toml`: MIS-0152.
- Cloud runners and the MCP endpoint: MIS-0153.
- Changing the flow itself: the moved function gives the same steps as `next_step` does today.
- The code backend and the merge: MIS-0127.

**Accepted risks.**
- Until MIS-0152, jobs are claimed only by tests and by fake runners.

**Review focus.**
- Two runners getting the same job: milestone 1.
- A job token used for an entity outside its job: milestone 1.
- A job handed out after the project's budget is spent: milestone 1.

## Milestones

1. **Jobs and leases on the server, tests first.** The job takes its model and effort from the Settings record when the writer creates it: the role's model for the mission's difficulty (a fixed model, or one per difficulty, as MIS-0180's record holds them) and the role's effort, so a claim carries them and a later change of Settings does not move a job already queued or leased. After each accepted write on a mission, the project's writer calls the model's next step and creates the job it calls for, in the same transaction, if none is queued or leased for that mission and role. A claim, with a runner token and an offer (agent tools, models, builds or not), picks in one transaction the oldest job of the highest priority it meets and returns a job token scoped to that job's mission and session, and a lease of 5 minutes. Heartbeats every 60 s renew it and report tokens, minutes and cost. An expired lease marks the session `lost` and requeues the job. No job is handed out once the project's budget for the period is spent, and the inbox says so. A runner ends a job with `done` or `failed`, the session's end and its log, in one command (DEC-0044). The protocol gains `claim`, `heartbeat` and `finish`.

## Checklist

- [ ] Twenty claims sent at once for five queued jobs give each job to exactly one runner and five claims get nothing, shown by a server test.
- [ ] A job token can write the entities of its mission and session and nothing else, and cannot write a record whose actor is `human`, shown by server tests on an entity of another mission and on a gate.
- [ ] A lease not renewed for 5 minutes requeues its job and marks its session `lost`, and a renewed one does not, shown by server tests with a controlled clock.
- [ ] A job created for a `coder` mission of difficulty `high` carries the model and effort that Settings names for that role and difficulty; after `settings set` changes them, that job keeps its own and the next job created carries the new ones, shown by server tests.
- [ ] A claim whose offer lacks the job's agent tool, model or build need gets another job or none, shown by a server test with three jobs of different needs.
- [ ] Once the project's budget for the period is spent, claims get no job and the inbox holds one entry saying so, shown by a server test.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- This slice comes from MIS-0151; the text below is that mission's, and its mission numbers MIS-0126 to MIS-0154 map to slices as `work/plan.md` lists them. Where it speaks of another slice's milestones, that work is out of scope here.
- Moved here from MIS-0239 (DEC-0110): the CLI no longer chooses models, because `run` only asks; the model of a session is the model of its job. Read the Settings record's model fields from the report of MIS-0180.
- Read the report of MIS-0146 first, once merged.
- Why `next_step.rs`: `next_step` is the decision to move; it is pure and sits there since MIS-0147 removed `orchestrate` (DEC-0110). Move it, do not rewrite it.
- MIS-0147 (all its pull requests, which remove `orchestrate`, `merge` and local `run`) and MIS-0157 and MIS-0158 (the flow this mission moves) must be merged first. MIS-0180 too: the budget and `dispatch` are read from Settings. If any is not, stop.
- Author's choices: the lease is 5 minutes and the heartbeat 60 s (DEC-0102); the job token is a token of kind `job` in the table MIS-0146 made, with the job's id.
- Tests made false: the tests of `next_step` in `crates/minifactory-cli/src/next_step.rs` move to the model, unchanged in what they assert. Search run: `git grep -n "next_step" crates/` (list hits in the report).

## Since DEC-0111

The job's needs and the matching are widened by MIS-0244 (model class and fallback, isolation, billing, tags, account slots). This mission keeps the needs it lists; MIS-0244 builds on it.
