+++
id = "MIS-0248"
title = "Runners: the `cloud` kind starts Claude Code with `claude --cloud`, the session reports itself over MCP, and a silent lease expires"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0113", "DEC-0111", "DEC-0112", "DEC-0103", "DEC-0102"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0113-claude-cloud-is-claude-code-started-with-cloud-and-the-session-reports-itself.md",
  "work/decisions/DEC-0111-a-machine-declares-accounts-and-capabilities-and-a-job-names-what-it-needs.md",
  "work/spikes/2026-12/SPK-DEC-0103-cloud-runners.md",
  "work/missions/MIS-0170-running-a-job-end-to-end/mission.md",
]
touches = [
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/src/machine.rs",
  "crates/minifactory-cli/src/machine/**",
  "crates/minifactory-server/src/**",
  "crates/minifactory-server/tests/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-cli/tests/**",
  "docs/getting-started.md",
  "Cargo.lock",
]
drives = []
# Nanofactory 0.3.0 (migration of 2026-12-06):
delivery = "DLV-0001"
mode = "afk"
review = ["contract", "data", "concurrency", "secrets"]
depends_on = ["MIS-0170", "MIS-0244", "MIS-0247", "MIS-0171"]
budget = 240
+++

## Objective

DEC-0113 makes the `cloud` kind Claude Code run with `claude --cloud`: executed and sandboxed at Anthropic, started from a machine signed in to the human's claude.ai account, so one old machine can hold about twenty cloud runners. This mission builds that launcher. For a claimed job the runner pushes the job's branch, runs `claude --cloud` with the job's prompt in a checkout on that branch, and keeps the session id and url. The prompt carries the job's token and the instructions to heartbeat and finish through the project's MCP. The server renews the lease on each heartbeat, ends the job on `finish`, and requeues it when the lease is silent for 5 minutes, after which the runner sends the old session a stop message. `kind = "cloud"` is then accepted for a pool with a signed-in machine. It needs MIS-0170, MIS-0244 and MIS-0247 merged first.

## Scope

**Out of scope.**
- Following or stopping a cloud session by API: there is none (DEC-0113); the session reports itself and the lease guards it.
- Token counts of cloud sessions: one record per job with its duration, flagged `reported_nothing` (DEC-0112).
- Claude Managed Agents: the `managed` kind stays refused by name.

**Accepted risks.**
- The job token is in a prompt that the cloud session reads. It is scoped to one job and dies with its lease.
- A session that ignores the heartbeat instructions is lost after 5 minutes and its work is picked up by the next runner from the pushed branch.

## Milestones

Each milestone is a commit, tests first.

1. **Heartbeat and finish over MCP, tests first.** The project's MCP offers `job_heartbeat` and `job_finish` for a job token, the first renewing the lease, the second ending the job with `done` or `failed` and its report; a silent lease requeues the job.
2. **The launcher.** The runner checks the sign-in, pushes the branch, starts `claude --cloud` through a command that tests replace with a fake, records session id and url from its JSON output, holds the slot until the server ends the job, and sends the stop message on expiry or cancel.

## Checklist

- [ ] A job token calling `job_heartbeat` renews the lease and `job_finish` ends the job and frees the pool's slot, shown by server tests; a token of another job is refused.
- [ ] A cloud job whose lease is silent for 5 minutes is requeued and the runner then sends one stop message to its session, shown by a test with a controlled clock and a fake `claude`.
- [ ] A machine not signed in to claude.ai makes `runner start` refuse the cloud pool by name on one line, shown by a test.
- [ ] A pool of 20 slots started with 25 queued jobs starts 20 fake sessions and no more, and one `finish` starts the next, shown by a runner test.
- [ ] The runner's own token appears in no argument, prompt or environment of the fake `claude`, only the job's, shown by a test.
- [ ] `kind = "managed"` is refused with the reason on one line, shown by a unit test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0170, MIS-0244, MIS-0247 and the project's MCP of MIS-0171. Read their reports and the spike report first.
- Read the current Claude Code cloud documentation (`claude-code-on-the-web`, `cloud-environments`, `cli-reference`) for the exact flags, the form of the JSON output, how the cloud environment and its network access are chosen, and whether `--cloud` can name an environment; cite the pages and the date in the report. Facts checked on 2026-12-05 are in DEC-0113.
- A real end-to-end run needs the human's signed-in machine and a server reachable from the cloud: tests use a fake `claude`. If the human offers a machine, run once and record the session url in the report. Never use another person's login.
- The prompt template for cloud jobs lives with the other role prompts and says, in short sentences, how often to heartbeat and how to finish.
- Before this mission is set `ready`, its author refreshes `context`, `touches` and the checklist against `main` and `work/plan.md`.
