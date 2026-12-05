+++
id = "MIS-0151"
title = "Queue: the next step in the model, jobs created from the flow on the server, claimed on a lease, matched by needs, priority and budget"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0102", "DEC-0104", "DEC-0109", "DEC-0021", "DEC-0064", "DEC-0074", "DEC-0080"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0102-work-waits-in-one-queue-per-project-and-runners-claim-it-on-a-lease.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "work/decisions/DEC-0109-the-server-is-the-only-store-and-the-git-refs-store-is-removed.md",
  "work/decisions/DEC-0064-a-mission-goes-through-a-pull-request.md",
  "crates/minifactory-cli/src/orchestrate.rs",
]
touches = [
  "crates/minifactory-model/src/schedule.rs",
  "crates/minifactory-model/src/schedule/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

Today `minifactory orchestrate` decides, on the human's machine, which session a mission needs next (`next_step` in `orchestrate.rs`, which MIS-0127 extended with `checks` and `human`), while the server drives the pull request (MIS-0127). After this mission that decision lives in `minifactory-model` as a pure function, and the server calls it natively after each write to create the job it calls for: one session to run with its needs (role, model, agent tool, whether it builds, priority, budget). Runners claim jobs with a runner token and get a job token and a lease; a heartbeat renews it; an expired lease puts the job back. No runner exists yet: MIS-0152 builds it, and this mission tests the queue through the protocol.

## Scope

**Out of scope.**
- The runner process and `machine.toml`: MIS-0152.
- Cloud runners and the MCP endpoint: MIS-0153.
- Changing the flow itself: the moved function gives the same steps as `next_step` does today.
- The code backend and the merge: MIS-0127.

**Accepted risks.**
- Until MIS-0152, jobs are claimed only by tests and by `orchestrate`, which claims the jobs it launches so that two humans running it do not launch the same session.

**Review focus.**
- Two runners getting the same job: milestone 2.
- A job token used for an entity outside its job: milestone 2.
- A job handed out after the project's budget is spent: milestone 2.

## Milestones

1. **The next step in the model, tests first.** `next_step` and the types it needs move from `orchestrate.rs` to a `schedule` module of `minifactory-model`, with no change of behaviour; `orchestrate` calls it there. Its tests move with it and pass unchanged.
2. **Jobs and leases on the server, tests first.** After each accepted write on a mission, the project's writer calls the model's next step and creates the job it calls for, in the same transaction, if none is queued or leased for that mission and role. A claim, with a runner token and an offer (agent tools, models, builds or not), picks in one transaction the oldest job of the highest priority it meets and returns a job token scoped to that job's mission and session, and a lease of 5 minutes. Heartbeats every 60 s renew it and report tokens, minutes and cost. An expired lease marks the session `lost` and requeues the job. No job is handed out once the project's budget for the period is spent, and the inbox says so. A runner ends a job with `done` or `failed`, the session's end and its log, in one command (DEC-0044). The protocol gains `claim`, `heartbeat` and `finish`.
3. **`orchestrate` claims what it launches, end to end.** `minifactory orchestrate` claims a job with a runner token minted for the machine before launching its session, heartbeats while it runs and finishes it, so the queue is the one source of what runs. A test drives one mission from `ready` to merged with fake sessions and the recorded GitHub of MIS-0127.

## Checklist

- [ ] `next_step` gives the same step as before for every case of its existing tests, now in `minifactory-model`, shown by `cargo test -p minifactory-model`.
- [ ] Twenty claims sent at once for five queued jobs give each job to exactly one runner and five claims get nothing, shown by a server test.
- [ ] A job token can write the entities of its mission and session and nothing else, and cannot write a record whose actor is `human`, shown by server tests on an entity of another mission and on a gate.
- [ ] A lease not renewed for 5 minutes requeues its job and marks its session `lost`, and a renewed one does not, shown by server tests with a controlled clock.
- [ ] A claim whose offer lacks the job's agent tool, model or build need gets another job or none, shown by a server test with three jobs of different needs.
- [ ] Once the project's budget for the period is spent, claims get no job and the inbox holds one entry saying so, shown by a server test.
- [ ] Two `minifactory orchestrate` started at once on the same project never launch the same session, and one mission runs from `ready` to merged, shown by CLI tests against an in-process server.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the report of MIS-0146 first, once merged.
- Why `orchestrate.rs`: `next_step` (line 86 when this mission was written) is the decision to move; it is pure. Move it, do not rewrite it.
- MIS-0147 and MIS-0127 must be merged first: they change `orchestrate.rs` and the flow this mission moves. MIS-0128 too: the budget is read from its Settings. If any is not, stop.
- Author's choices: the lease is 5 minutes and the heartbeat 60 s (DEC-0102); the job token is a token of kind `job` in the table MIS-0146 made, with the job's id.
- Tests made false: the tests of `next_step` in `crates/minifactory-cli/src/orchestrate/tests.rs` move to the model, unchanged in what they assert. Search run: `git grep -n "next_step" crates/` (list hits in the report).
