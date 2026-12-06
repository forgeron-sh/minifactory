+++
id = "MIS-0277"
title = "Workspace: the server refuses a pack for a role other than the one of the requesting job"
status = "draft"
difficulty = "low"
model = "sonnet"
decided = [
  "DEC-0115",
  "DEC-0102",
]
context = [
  "CLAUDE.md",
  "work/missions/MIS-0266-workspace-pack/report.md",
]
touches = [
  "crates/minifactory-server/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

The pack route refuses a job token that asks for another mission's pack but does not bind the requested role to the role of the job (report of MIS-0266). After this mission a job token asking for the pack of a role other than its job's role is refused with both roles named; a human token may ask for any role, to look at what a session would see.

## Scope

**Out of scope.**
- Any other route.

**Accepted risks.**
- None.

**Review focus.**
- A reviewer job reading the scratch of the coder through a role it names: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The binding, tests first.**

## Checklist

- [ ] A reviewer job token asking for the pack of the coder is refused naming both roles, and asking for its own passes, shown by server tests.
- [ ] A human token may ask for the pack of any role, shown by a test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing.
- Name the branch `claude/mis-0277-...` so CI runs `check mission`.
