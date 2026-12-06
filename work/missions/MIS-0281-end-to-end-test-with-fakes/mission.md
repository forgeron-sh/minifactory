+++
id = "MIS-0281"
title = "End to end: one test drives a ready mission to merged through the server, the runner, `start`, the watcher, `finish`, the change, the checks, the review and the merge, with fakes at the edges"
status = "draft"
difficulty = "high"
model = "sonnet"
decided = [
  "DEC-0104",
  "DEC-0110",
  "DEC-0115",
  "DEC-0117",
]
context = [
  "CLAUDE.md",
  "work/plan.md",
  "work/missions/MIS-0170-running-a-job-end-to-end/report.md",
  "work/missions/MIS-0158-review-human-gate-and-merge-on-the-server/report.md",
  "work/missions/MIS-0200-review-stages-as-sessions/report.md",
]
touches = [
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-server/tests/**",
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-server/src/**",
]
drives = []
# Nanofactory 0.3.0 (migration of 2026-12-06):
delivery = "DLV-0001"
mode = "afk"
review = []
depends_on = ["MIS-0272"]
budget = 240
+++

## Objective

Each part of the factory is tested alone and no test runs them together. After this mission one test starts an in-process server and a runner with a fake agent and a recorded code backend, sets a mission `ready`, and follows it to `merged`: the server queues the job and hands it to the runner, the runner runs `start`, the fake coder reads `.minifactory/`, writes a code file, a report and a drive file, calls `milestone done` and `finish`, the server opens the change and runs the checks, the review jobs run with fake finders and verifiers, the verdict is valid and the merge happens at the gate the policy says. A second test runs the same path with a drive conflict and shows `finish` refusing, then passing once the conflict copy is removed. The test is the answer to whether the factory works end to end, before a real run.

## Scope

**Out of scope.**
- A real agent, a real GitHub or the network: the fakes of MIS-0127 and MIS-0170 stand in.

**Accepted risks.**
- The fakes agree with the real parts only as far as their own tests show; the real run of the guide (MIS-0283) covers the rest.

**Review focus.**
- A step of the path done by the test instead of by the factory: milestone 1.
- A fake that accepts what the real part would refuse: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The path, tests first.** The harness, then the happy path, then the refusal of `finish`.

## Checklist

- [ ] A ready mission reaches `merged` with its code, report and drive file in the recorded backend, and every step is done by a server, runner or CLI function, shown by the test and the events it prints.
- [ ] A drive conflict makes `finish` refuse naming the file and the mission ends only once it is cleared, shown by the second test.
- [ ] A job whose runner disappears after the claim is returned and finished by another claim, shown by a third test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0272 (the runner runs `start`, the watcher and `finish`).
- Read the reports of MIS-0170, MIS-0158 and MIS-0200 for the fakes already there; extend them, do not copy them.
- Name the branch `claude/mis-0281-...` so CI runs `check mission`.
