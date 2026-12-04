+++
id = "MIS-0151"
title = "Queue: jobs created from the flow on the server, claimed on a lease, matched by needs, priority and budget, merged through a GitHub App on a valid verdict with green checks"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0102", "DEC-0100", "DEC-0021", "DEC-0064", "DEC-0074", "DEC-0080"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0102-work-waits-in-one-queue-per-project-and-runners-claim-it-on-a-lease.md",
  "work/decisions/DEC-0064-a-mission-goes-through-a-pull-request.md",
  "crates/minifactory-cli/src/orchestrate.rs",
]
touches = [
  "crates/minifactory-model/src/schedule.rs",
  "crates/minifactory-model/src/schedule/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/**",
  "crates/minifactory-wasm/**",
  "server/src/**",
  "server/test/**",
  "server/wrangler.jsonc",
]
drives = []
+++

## Objective

Today `minifactory orchestrate` decides, on the human's machine, which session a mission needs next (`next_step` in `orchestrate.rs`) and merges a valid verdict on green checks (DEC-0021, DEC-0064). After this mission that decision lives in `minifactory-model` as a pure function the CLI and the server share, and the project server creates jobs from it: each job is one session to run with its needs (role, model, agent tool, whether it builds, priority, budget). Runners claim jobs with a runner token and get a job token and a lease; a heartbeat renews the lease; an expired lease puts the job back. The server merges the pull request of a valid verdict on green checks through a GitHub App, and receives check runs by webhook. No runner exists yet: MIS-0152 builds it, and this mission tests the queue through the API.

## Scope

**Out of scope.**
- The runner process and `machine.toml`: MIS-0152.
- Cloud runners and the MCP endpoint: MIS-0153.
- Changing the flow itself: the function moved to the model gives the same steps as `next_step` does today.

**Accepted risks.**
- The GitHub App's private key is a Worker secret. Whoever controls the Cloudflare account can merge on the repository: accepted, it is the project's own account (DEC-0102).

**Review focus.**
- Two runners getting the same job: milestone 2.
- A job token used for an entity outside its job: milestone 2.
- A merge of a verdict that is not valid, or with a check not green, or of a mission in `human` (DEC-0064): milestone 3.
- A job handed out after the project's budget is spent: milestone 2.

## Milestones

1. **The next step in the model, tests first.** `next_step` and the types it needs move from `orchestrate.rs` to a `schedule` module of `minifactory-model`, with no behaviour change; `orchestrate` calls it there; `minifactory-wasm` exports it. The tests of `next_step` move with it and pass unchanged.
2. **Jobs and leases on the server, tests first.** After each accepted write on a mission, the server calls the model's next step and creates the job it calls for, if none is queued or leased for that mission and role. A claim, with a runner token and an offer (agent tools, models, builds or not, projects), picks in one transaction the oldest job of the highest priority it meets, and returns a job token scoped to that job's mission and session and a lease of 5 minutes. Heartbeats every 60 s renew it and report tokens, minutes and cost. An expired lease marks the session `lost` and requeues the job. No job is handed out once the project's budget for the period is spent, and the inbox says so. A runner ends a job with `done` or `failed`, the session's end and its log, in one write (DEC-0044).
3. **The flow and GitHub, end to end.** The server holds a GitHub App's id, installation and key as secrets, receives `check_run` and `pull_request` webhooks with their signature checked, records check results on the mission, and merges the pull request through the API when the model says a valid verdict on green checks is to be merged, never for a mission in `human`. A test drives one mission from `ready` to merged with fake runners and a recorded GitHub.

## Checklist

- [ ] `next_step` gives the same step as before for every case of its existing tests, now run from `minifactory-model`, shown by `cargo test -p minifactory-model`.
- [ ] Twenty claims sent at once for five queued jobs give each job to exactly one runner and five claims get nothing, shown by a server test.
- [ ] A job token can write the entities of its mission and session and nothing else, and cannot write a record whose actor is `human`, shown by server tests on an entity of another mission and on a gate.
- [ ] A lease not renewed for 5 minutes requeues its job and marks its session `lost`, and a renewed one does not, shown by server tests with a controlled clock.
- [ ] A claim from a runner whose offer lacks the job's agent tool, model or build need gets another job or none, shown by a server test with three jobs of different needs.
- [ ] Once the project's budget for the period is spent, claims get no job and the inbox holds one entry saying so, shown by a server test.
- [ ] A webhook with a wrong signature is refused and changes nothing, shown by a server test.
- [ ] A mission with a valid verdict and green checks is merged once through the GitHub API; one with a red check, a verdict that is not valid, or in state `human` is not, shown by server tests against a recorded GitHub.
- [ ] `minifactory orchestrate` on a git-refs project behaves as before, shown by its existing CLI tests.
- [ ] The repository checks pass and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Read the report of MIS-0146 first, once merged: it says what the mission before this one built and measured. It is not in `context` because it does not exist when this mission is written.
- Why `orchestrate.rs`: `next_step` (line 86 when this mission was written) is the decision to move; it is pure. Exists, move it, do not rewrite it.
- MIS-0127 (a mission goes through a pull request) must be merged first: it changes `orchestrate.rs` and the flow this mission moves. If it is not, stop.
- Author's choices: the lease is 5 minutes and the heartbeat 60 s (DEC-0102); the job token is a token of kind `job` in the table MIS-0146 made, with the job's id. Cloudflare Queues is not used (DEC-0102).
- Tests made false: the tests of `next_step` in `crates/minifactory-cli/src/orchestrate/tests.rs` move to the model, unchanged in what they assert. Search run: `git grep -n "next_step" crates/` (list hits in the report); every hit outside the moved code is a caller updated to the model's path.
