+++
id = "MIS-0262"
title = "Docs: `docs/getting-started.md` documents the ticket commands in place of the removed note commands"
status = "draft"
difficulty = "low"
model = "sonnet"
decided = [
  "DEC-0067",
  "DEC-0110",
]
context = [
  "CLAUDE.md",
  "work/missions/MIS-0240-the-four-note-kinds-become-tickets/report.md",
  "docs/getting-started.md",
]
touches = [
  "docs/getting-started.md",
]
drives = []
# Nanofactory 0.3.0 (migration of 2026-12-06):
delivery = "DLV-0001"
mode = "afk"
review = []
depends_on = ["MIS-0184", "MIS-0207"]
budget = 120
+++

## Objective

`docs/getting-started.md` still documents `note claim`, `fix`, `mitigate`, `accept`, `acknowledge` and `close`, removed by MIS-0240, and the `notes` command MIS-0207 removes. After this mission it describes the ticket commands that exist (`minifactory ticket`) and the Inbox next commands, and no removed command, each example checked against `minifactory --help` output.

## Scope

**Out of scope.**
- Rewriting parts of the guide that name no removed command.

**Accepted risks.**
- None.

**Review focus.**
- A command named in the guide that the binary does not have: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The guide.** Replace each removed command by its ticket equivalent and delete the paragraphs about note kinds that no longer exist.

## Checklist

- [ ] No command of the guide is missing from `minifactory --help` (and its subcommands), shown by a script in the report listing each command with its result.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0184 (the `ticket` command) and MIS-0207 (the `notes` removal).
- Docs only: no code or test change.
- Name the branch `claude/mis-0262-...` so CI runs `check mission`.
