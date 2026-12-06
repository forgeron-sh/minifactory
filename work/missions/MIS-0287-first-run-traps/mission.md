+++
id = "MIS-0287"
title = "Lift the traps the first real run found: failing jobs hold the mission, the runner says why it claims nothing, the project drive stops warning, doctor accepts a bare origin, a cost is recorded after the agent finished"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0102",
  "DEC-0111",
  "DEC-0117",
]
context = [
  "CLAUDE.md",
  "work/missions/MIS-0283-first-real-run-guide/report.md",
  "docs/self-hosting.md",
]
touches = [
  "crates/minifactory-model/src/session.rs",
  "crates/minifactory-model/src/stored.rs",
  "crates/minifactory-cli/src/client/mod.rs",
  "crates/minifactory-model/src/session/**",
  "crates/minifactory-model/src/schedule.rs",
  "crates/minifactory-model/src/schedule/**",
  "crates/minifactory-server/src/writer.rs",
  "crates/minifactory-server/src/writer/**",
  "crates/minifactory-server/tests/**",
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/src/doctor.rs",
  "crates/minifactory-cli/src/doctor/**",
  "crates/minifactory-cli/src/watch.rs",
  "crates/minifactory-cli/src/watch/**",
  "crates/minifactory-cli/tests/**",
  "docs/self-hosting.md",
  "work/plan.md",
]
drives = []
+++

## Objective

Running the guide of MIS-0283 found five traps. After this mission: (1) a job that fails three times in a row holds its mission with the reason and the next command, instead of being queued again forever, and a runner whose session fails waits longer after each failure; (2) the runner says at start when no pool runs the agent the jobs ask for, and says what the server's inbox holds about a job no pool can take, and `doctor` flags the same; (3) a job token's drive sync no longer warns about the project drive, since a batch that only pulls is accepted for any drive; (4) `doctor` passes on an `origin` that has no `HEAD`; (5) the cost of a session is recorded even when the agent ended the session itself.

## Scope

**Out of scope.**
- Changing how a mission leaves `held`: `release` already does.

**Accepted risks.**
- A mission is held after any three failed jobs of one role in a row, including three unrelated causes.

**Review focus.**
- A hold written while the job's own write is judged: milestone 1.
- A cost written after the end of a session: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **Failing jobs.** The hold after three failures and the runner's backoff.
2. **Cost after the end.** `Costed` accepted on an ended session, from the session's own job token.
3. **Say why, and the quiet warnings.** The runner's and `doctor`'s agent-name line, the inbox echoed, a pulling batch accepted outside the job's mission, `doctor` on a bare origin, and the guide.

## Checklist

- [ ] Three failed jobs of one mission and role hold the mission; a done job between resets the count; shown by server tests.
- [ ] A pool pauses longer after each failed session and starts again after a good one, shown by runner tests.
- [ ] `doctor` and `runner start` name a machine with no pool of the agent `claude`, shown by tests.
- [ ] A job token's batch that changes nothing is accepted for a drive outside its mission and one that changes a file is refused, shown by a test.
- [ ] `doctor` passes on a bare origin, shown by a test with a real bare repository.
- [ ] `Costed` is accepted after the end for the session's own job, and still refused for another session, shown by tests.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to its proof.
