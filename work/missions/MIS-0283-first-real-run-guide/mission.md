+++
id = "MIS-0283"
title = "Docs: `docs/self-hosting.md` walks a person from an empty machine to a first mission merged by the factory, command by command"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0104",
  "DEC-0110",
  "DEC-0113",
  "DEC-0115",
]
context = [
  "CLAUDE.md",
  "docs/self-hosting.md",
  "docs/getting-started.md",
]
touches = [
  "docs/self-hosting.md",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

After this mission the guide gives, in order and with the expected output of each step: run the server, add a project from a GitHub repository, set the token, `machine setup`, `minifactory doctor`, start the runner, write or import a first small mission and set it ready, watch it in the view (start, drive, change, checks, review, merge), what to do when each step stops (a held job, a refused `finish`, a conflict copy, a red check), and how to stop and clean up. Every command in it is run once against a real server and its output is quoted. Anything a step needs that does not exist yet is listed at the end as a gap, not written as if it worked.

## Scope

**Out of scope.**
- Changing code.

**Accepted risks.**
- The guide is checked by a run, not by CI: the report says on which commit it was run.

**Review focus.**
- A command in the guide that the binary does not have: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The guide, run as written.**

## Checklist

- [ ] Each command of the guide was run on a real machine and its output matches the quoted one, shown by the log in the report.
- [ ] A first mission reached `merged` by following the guide alone, or the gaps list names why not, shown by the report.
- [ ] No command named in the guide is missing from `minifactory --help`, shown by a script in the report.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0272 and MIS-0282. This is the real test the human wants: do it as a person would, and write what is awkward.
- Name the branch `claude/mis-0283-...` so CI runs `check mission`.
