+++
id = "MIS-0285"
title = "Triage: the server queues one `triage` job for the project when tickets wait in triage, and a runner claims it with a project token"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = [
  "DEC-0114",
  "DEC-0102",
  "DEC-0110",
  "DEC-0074",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0114-the-steward-is-dropped-and-a-triage-agent-treats-the-tickets.md",
  "work/missions/MIS-0166-jobs-and-leases/report.md",
  "work/missions/MIS-0170-running-a-job-end-to-end/report.md",
  "work/missions/MIS-0266-workspace-pack/report.md",
  "crates/minifactory-model/src/schedule/job.rs",
]
touches = [
  "crates/minifactory-model/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/settings.rs",
  "crates/minifactory-cli/src/view/factory.rs",
  "crates/minifactory-cli/src/start.rs",
  "crates/minifactory-cli/src/client/mod.rs",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

The jobs table, `Job`, `JobScope` and the job token are keyed by a mission, so a job for the project cannot exist and `run --triage` asks for something the server cannot queue (report of MIS-0265). Design chosen: a job has a `kind`, `flow` (today's, with a mission) or `triage`, and its mission is optional exactly when its kind is `triage`; the job token of a triage job is scoped to the project and the role `triage`, so it may act as that role (tickets through their gate, questions at the project scope, draft deliveries, project drives) and as nothing else. The server queues a `triage` job a settle time after a ticket enters `triage` or when the human runs `minifactory run --triage`, never while one is queued or running, and the job's batch is the `triage_batch` oldest tickets in `triage` with no standing recommendation. The Settings keys `triage` (`auto` or `manual`; under `manual` the job waits `held`), `triage_settle` (seconds) and `triage_batch` are changed by the human only. A runner claims it like any job, with the needs of the role `triage`; its session runs with no worktree in a scratch folder, and `start` gives it a project pack: one file per ticket in the batch with the context it needs, the list of open missions and deliveries and the accepted decisions' titles.

## Scope

**Out of scope.**
- The recommendation event and the sweep: MIS-0284.
- The `ticket recommend` command and the Inbox row: MIS-0286.

**Accepted risks.**
- The settle time is a fixed wait, not a count; a burst longer than the wait makes two jobs one after the other.

**Review focus.**
- A triage token acting on a mission it was not given: milestone 1.
- Two triage jobs at once, or a job queued for tickets already treated: milestone 2.
- A runner starting the session in a worktree of a mission that does not exist: milestone 3.

## Milestones

Each milestone is a commit, tests first.

1. **The project-bound job, tests first.** The kind, the optional mission, the migration, the claim and the token scope.
2. **Queueing.** Settle time, one at a time, the batch, the Settings keys, `run --triage` releasing a held job.
3. **The runner and the pack.** The scratch folder, the project pack of `start`, and the session record bound to the project.

## Checklist

- [ ] A triage job exists with no mission, a flow job without one is refused, and the existing flow tests pass unchanged, shown by model and server tests.
- [ ] The token of a triage job may write a ticket's recommendation, a question at the project scope and a draft delivery, and is refused on a mission or on a ticket outside its batch, shown by server tests.
- [ ] Five tickets entering `triage` together queue one job after the settle time, none while one lives, and the batch holds at most `triage_batch` of them, shown by server tests with a fake clock.
- [ ] Under `manual` the job waits `held` and `run --triage` releases it, shown by a CLI test.
- [ ] A fake runner claims the job, runs the fake agent in a scratch folder with the project pack, and ends it, shown by a CLI test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0284 (the batch excludes tickets with a standing recommendation).
- The design above is the decision of the planner under the human's delegation: change it only if the code shows it cannot hold, and say so in the report.
- Name the branch `claude/mis-0285-...` so CI runs `check mission`.
