+++
id = "MIS-0279"
title = "Tests: `ask_refuses_a_session_that_is_not_live_or_not_its_role` no longer depends on the wall-clock second"
status = "draft"
difficulty = "low"
model = "sonnet"
decided = [
  "DEC-0085",
]
context = [
  "CLAUDE.md",
  "crates/minifactory-cli/tests/cli/questions.rs",
]
touches = [
  "crates/minifactory-cli/tests/cli/questions.rs",
  "crates/minifactory-cli/tests/cli/common.rs",
]
drives = []
+++

## Objective

The test builds a lost session at `now() - 60 + 3 * 300` and expects the command to see it as lost, which holds only from the first stale second, so it fails when the second turns between the clock of the test and that of the command. After this mission the test places the loss clearly inside the lost interval (a margin of several intervals, not the boundary) or runs the command with a clock the test sets, and passes or fails the same on every run.

## Scope

**Out of scope.**
- Any change to the rule that decides when a session is lost.

**Accepted risks.**
- None.

**Review focus.**
- A margin that makes the test pass on a case the rule should not call lost: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The test.** First show the failure by forcing the second boundary, then fix it.

## Checklist

- [ ] The test passes 200 times in a row, shown by the command and its output in the report.
- [ ] A session one second before the lost boundary is still live in a separate assertion of the same test, shown by the test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing. Do not change non-test code.
- Name the branch `claude/mis-0279-...` so CI runs `check mission`.
