+++
id = "MIS-0272"
title = "Runners: the runner runs `start` and the watcher before the agent and the `finish` checks at its end, in place of its own drive saves"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0115",
  "DEC-0116",
  "DEC-0117",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0117-drives-sync-by-themselves-and-a-session-cannot-finish-with-a-conflict.md",
  "work/missions/MIS-0170-running-a-job-end-to-end/mission.md",
  "crates/minifactory-cli/src/runner.rs",
]
touches = [
  "crates/minifactory-cli/src/runner.rs",
  "crates/minifactory-cli/src/runner/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/tests/**",
  "crates/minifactory-cli/src/start.rs",
  "crates/minifactory-cli/src/finish.rs",
  "crates/minifactory-cli/src/watch.rs",
]
drives = []
+++

## Objective

The runner of MIS-0170 prepares the worktree, runs `start` for the job's role and mission, starts the watcher beside the session, launches the agent with a prompt that is one line pointing at `.minifactory/README.md`, and at the session's end runs the checks of `finish`: a job is not marked `done` while a refusal stands, and the refusal is the job's failure reason. The saves of drives "when writing stops" that MIS-0170 wired are removed in favour of the watcher.

## Scope

**Out of scope.**
- The work of the earlier slices.

**Accepted risks.**
- None.

**Review focus.**
- A job marked done with a standing refusal: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Wiring, tests first.**

## Checklist

- [ ] A fake agent that ends without calling `finish` while a drive file is unsynced leaves the job not done with the refusal as its reason, shown by a CLI test.
- [ ] The fake agent's prompt is one line naming `.minifactory/README.md`, shown by a test.
- [ ] The fake agent finds `.minifactory/` and the skills in its worktree and none of them in the pushed branch, shown by a test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0170, MIS-0268, MIS-0271 and MIS-0275.
- Name the branch `claude/mis-0272-...` so CI runs `check mission`.
