+++
id = "MIS-0151"
title = "Queue: jobs created from the flow on the server, claimed on a lease, matched by needs, priority and budget; a code backend interface with GitHub behind it, merging a valid verdict on green checks"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0102", "DEC-0104", "DEC-0107", "DEC-0021", "DEC-0064", "DEC-0074", "DEC-0080"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0102-work-waits-in-one-queue-per-project-and-runners-claim-it-on-a-lease.md",
  "work/decisions/DEC-0104-the-factory-server-is-a-self-hosted-rust-binary.md",
  "work/decisions/DEC-0107-minifactory-grows-into-the-factory.md",
  "work/decisions/DEC-0064-a-mission-goes-through-a-pull-request.md",
  "crates/minifactory-cli/src/orchestrate.rs",
]
touches = [
  "crates/minifactory-model/src/schedule.rs",
  "crates/minifactory-model/src/schedule/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "Cargo.lock",
]
drives = []
+++

## Objective

Today `minifactory orchestrate` decides, on the human's machine, which session a mission needs next (`next_step` in `orchestrate.rs`) and merges a valid verdict on green checks (DEC-0021, DEC-0064). After this mission that decision lives in `minifactory-model` as a pure function, and the server calls it natively after each write to create the job it calls for: one session to run with its needs (role, model, agent tool, whether it builds, priority, budget). Runners claim jobs with a runner token and get a job token and a lease; a heartbeat renews it; an expired lease puts the job back. The server reaches the code through a `CodeBackend` trait (DEC-0107) whose first implementation is GitHub: it receives check runs and pull requests by webhook and merges through a GitHub App on a valid verdict with green checks. No runner exists yet: MIS-0152 builds it, and this mission tests the queue through the protocol.

## Scope

**Out of scope.**
- The runner process and `machine.toml`: MIS-0152.
- Cloud runners and the MCP endpoint: MIS-0153.
- Changing the flow itself: the moved function gives the same steps as `next_step` does today.
- Any code backend other than GitHub (DEC-0107).

**Accepted risks.**
- The GitHub App's private key is a file named in `server.toml`. Whoever controls the server can merge on the repository: accepted, it is the project's own server (DEC-0104).

**Review focus.**
- Two runners getting the same job: milestone 2.
- A job token used for an entity outside its job: milestone 2.
- A merge of a verdict that is not valid, with a check not green, or of a mission in `human` (DEC-0064): milestone 3.
- A job handed out after the project's budget is spent: milestone 2.
- GitHub types leaking out of the GitHub backend into the server's flow: milestone 3.

## Milestones

1. **The next step in the model, tests first.** `next_step` and the types it needs move from `orchestrate.rs` to a `schedule` module of `minifactory-model`, with no change of behaviour; `orchestrate` calls it there. Its tests move with it and pass unchanged.
2. **Jobs and leases on the server, tests first.** After each accepted write on a mission, the project's writer calls the model's next step and creates the job it calls for, in the same transaction, if none is queued or leased for that mission and role. A claim, with a runner token and an offer (agent tools, models, builds or not), picks in one transaction the oldest job of the highest priority it meets and returns a job token scoped to that job's mission and session, and a lease of 5 minutes. Heartbeats every 60 s renew it and report tokens, minutes and cost. An expired lease marks the session `lost` and requeues the job. No job is handed out once the project's budget for the period is spent, and the inbox says so. A runner ends a job with `done` or `failed`, the session's end and its log, in one command (DEC-0044). The protocol gains `claim`, `heartbeat` and `finish`.
3. **The code backend and GitHub, end to end.** A `CodeBackend` trait in the server: read a change's checks, merge a change, read the base. The GitHub implementation holds the App's id, installation and key from `server.toml`, checks webhook signatures, records `check_run` and `pull_request` events on the mission, and merges through the API when the model says a valid verdict on green checks is to be merged, never for a mission in `human`. A test drives one mission from `ready` to merged with fake runners and a recorded GitHub behind the trait.

## Checklist

- [ ] `next_step` gives the same step as before for every case of its existing tests, now in `minifactory-model`, shown by `cargo test -p minifactory-model`.
- [ ] Twenty claims sent at once for five queued jobs give each job to exactly one runner and five claims get nothing, shown by a server test.
- [ ] A job token can write the entities of its mission and session and nothing else, and cannot write a record whose actor is `human`, shown by server tests on an entity of another mission and on a gate.
- [ ] A lease not renewed for 5 minutes requeues its job and marks its session `lost`, and a renewed one does not, shown by server tests with a controlled clock.
- [ ] A claim whose offer lacks the job's agent tool, model or build need gets another job or none, shown by a server test with three jobs of different needs.
- [ ] Once the project's budget for the period is spent, claims get no job and the inbox holds one entry saying so, shown by a server test.
- [ ] A webhook with a wrong signature is refused and changes nothing, shown by a server test.
- [ ] A mission with a valid verdict and green checks is merged once; one with a red check, a verdict that is not valid, or in state `human` is not, shown by server tests against a recorded GitHub.
- [ ] No type of the GitHub implementation appears outside its module, shown by a `git grep` in the report.
- [ ] `minifactory orchestrate` on a git-refs project behaves as before, shown by its existing CLI tests.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the report of MIS-0146 first, once merged.
- Why `orchestrate.rs`: `next_step` (line 86 when this mission was written) is the decision to move; it is pure. Move it, do not rewrite it.
- MIS-0147 and MIS-0127 (a mission goes through a pull request) must be merged first: it changes `orchestrate.rs` and the flow this mission moves. If it is not, stop.
- Author's choices: the lease is 5 minutes and the heartbeat 60 s (DEC-0102); the job token is a token of kind `job` in the table MIS-0146 made, with the job's id. HTTP to GitHub through reqwest with rustls (MIT or Apache-2.0) and JWTs for the App through jsonwebtoken (MIT); give each its reason.
- Tests made false: the tests of `next_step` in `crates/minifactory-cli/src/orchestrate/tests.rs` move to the model, unchanged in what they assert. Search run: `git grep -n "next_step" crates/` (list hits in the report).
