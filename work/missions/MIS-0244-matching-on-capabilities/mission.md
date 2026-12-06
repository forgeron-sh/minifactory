+++
id = "MIS-0244"
title = "Queue: a job states its model, isolation, billing and tags, and a claim is matched on the runner's accounts and pools, with account slots counted by the server"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0111", "DEC-0102", "DEC-0110", "DEC-0074"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0111-a-machine-declares-accounts-and-capabilities-and-a-job-names-what-it-needs.md",
  "work/decisions/DEC-0102-work-waits-in-one-queue-per-project-and-runners-claim-it-on-a-lease.md",
  "work/missions/MIS-0166-jobs-and-leases/mission.md"
]
touches = [
  "crates/minifactory-model/src/job.rs",
  "crates/minifactory-model/src/job/**",
  "crates/minifactory-model/src/catalog.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/src/**",
  "crates/minifactory-server/tests/**",
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/src/view/settings.rs",
  "crates/minifactory-model/src/schedule.rs",
  "crates/minifactory-model/src/schedule/job.rs",
  "crates/minifactory-model/src/schedule/job/**",
  "crates/minifactory-model/src/settings.rs",
  "crates/minifactory-model/src/change/runs.rs",
  "crates/minifactory-cli/src/settings.rs",
  "crates/minifactory-cli/src/view/factory.rs",
  "crates/minifactory-server/migrations/project/0009-pools.sql",
  "Cargo.lock"
]
drives = []
+++

## Objective

MIS-0166 matches a job to a runner on the agent tool, the model and whether it builds. This mission widens the match to DEC-0111: the job needs `model` (id or class) with ordered `fallback`, `isolation`, `billing` and `tags`, from Settings or the mission; a runner's offer lists its pools with their account, models, isolation, tags and free slots; the server grants a lease only when the pool meets every need and its account has a free slot, preferring the account with the most free slots, and writes one inbox entry for a job no registered pool could ever meet, naming what is missing. Settings can pin a role to a billing. It needs MIS-0166 and MIS-0243 merged first.

## Scope

**Out of scope.**
- Claiming across projects by priority: MIS-0169, which uses the offer this mission defines.
- Running the session: MIS-0170.

## Milestones

Each milestone is a commit, tests first.

1. **Needs and offer, tests first.** The job's new needs, the offer's shape, the pure matching function in the model crate.
2. **Claiming and the inbox.** The server applies the function in the claim's transaction, counts account slots, and raises the "nobody can run this" entry; the Settings key to pin a role to a billing.

## Checklist

- [ ] Three jobs needing `model = "large"`, `billing = "subscription"` and `tags = ["gpu"]` respectively, claimed by one runner offering only the first two, give the third to nobody and the other two to the runner, shown by a server test.
- [ ] A job whose first model no pool offers is given to a pool offering its `fallback`, shown by a test.
- [ ] Two runners of two machines on one account with `slots = 2` hold at most 2 leases together, shown by a server test with five queued jobs.
- [ ] A job no registered pool could ever meet makes exactly one inbox entry naming the missing model or tag, and none again on the next claim, shown by a test.
- [ ] A job with no new need is matched as in MIS-0166, shown by the existing queue tests unchanged.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0166, MIS-0243. Read the report of MIS-0166 and of MIS-0243.
- Pure function first, in `minifactory-model`: `matches(job_needs, pool_offer, catalog)`; the server only gathers inputs and applies it inside the lease transaction.
- MIS-0169 and MIS-0170 wait for this mission so their offers carry the pools.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
