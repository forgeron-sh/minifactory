+++
id = "MIS-0266"
title = "Workspace: the pack of files a session reads, composed by the server for a mission and a role"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0115",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0115-a-session-starts-in-a-workspace-of-files-made-for-its-mission.md",
  "work/decisions/DEC-0089-knowledge-cites-the-code-and-is-checked-at-every-change.md",
  "crates/minifactory-model/src/progress.rs",
]
touches = [
  "crates/minifactory-model/src/workspace.rs",
  "crates/minifactory-model/src/workspace/**",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
]
drives = []
+++

## Objective

After this mission the server answers a request for the workspace of a mission and a role with the pack of DEC-0115: the list of files (path, content, read-only flag) that `.minifactory/` holds, as one snapshot with its `syncId`. The composition is a pure function of the model: `mission.md`, one file per milestone with its state and checklist, the decisions the mission lists in full, its context entries, the tickets it closes, the open questions that concern it, the last review and fix brief for a fix or re-review, and the `README.md`. What a role gets differs: a reviewer gets no scratch drive, a coder no review. Product and architecture entries are left to MIS-0216, which adds its folders to the same function.

## Scope

**Out of scope.**
- Writing files to disk: MIS-0267.
- Skills: MIS-0268.
- Drive files: MIS-0270.
- Product and architecture folders: MIS-0216.

**Accepted risks.**
- A mission that lists a context path missing on its base gets a placeholder file naming the path and the reason, not a failure.

**Review focus.**
- A file that holds more than the role may read (a reviewer receiving the coder's scratch): milestone 1.
- Two files of one pack read at different `syncId`s: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The pure composition, tests first.** `workspace::pack(snapshot, mission, role)` returns the files; one test per role for what it holds and what it does not.
2. **The request.** A protocol call that returns the pack from one read transaction, with the `syncId` of the read.

## Checklist

- [ ] A coder's pack holds the mission, each milestone with its state, each listed decision in full and each closed ticket, and a reviewer's pack holds the reports and no scratch drive, shown by model tests.
- [ ] A mission listing a missing context path yields a placeholder file naming it, shown by a test.
- [ ] The server returns a pack whose files all come from one `syncId`, shown by a server test that writes between two reads of a slow handler.
- [ ] The `README.md` names each folder present and the commands that write, shown by a test that compares it to the folders of the pack.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing.
- Read DEC-0115 first: it names the layout.
- Name the branch `claude/mis-0266-...` so CI runs `check mission`.
