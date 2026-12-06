+++
id = "MIS-0267"
title = "Workspace: `minifactory start` writes `.minifactory/` read-only in the worktree, excluded from commits, and refreshes it"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0115",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0115-a-session-starts-in-a-workspace-of-files-made-for-its-mission.md",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/client/mod.rs",
  "work/missions/MIS-0266-workspace-pack/mission.md",
]
touches = [
  "crates/minifactory-cli/src/start.rs",
  "crates/minifactory-cli/src/start/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/client/**",
  "crates/minifactory-cli/src/check.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

`minifactory start <MIS-ID | SES-ID>` asks the server for the pack of MIS-0266 and writes it under `.minifactory/` of the current worktree, files read-only, adds `.minifactory/` to the worktree's exclusion file, and prints the path of the README. `start --refresh` rewrites only the files whose content changed in a newer snapshot. A commit that holds a path of `.minifactory/` is refused by `check`. Started again after a crash it gives the same layout with the session's progress in it.

## Scope

**Out of scope.**
- Skills: MIS-0268.
- Launching it from the runner: MIS-0272.
- Drives: MIS-0270.

**Accepted risks.**
- A file the tool made writable by hand is overwritten by `--refresh`; the files are generated, not edited.

**Review focus.**
- `.minifactory/` reaching a commit through `git add -f`: milestone 1.
- A refresh leaving a file of a milestone that no longer exists: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Write, exclude, refresh.** Write the pack, set read-only, exclude via `info/exclude`, `--refresh` by comparing contents, remove files no longer in the pack.

## Checklist

- [ ] `start` writes every file of the pack read-only and the folder never appears in `git status`, shown by a CLI test in a temporary repository.
- [ ] `start --refresh` after the server changed one milestone rewrites that file only, and removes the file of a milestone that went away, shown by a test.
- [ ] A commit holding `.minifactory/mission.md` is refused by `check`, shown by a test.
- [ ] `start` run twice gives the same files, shown by a test comparing the trees.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0266.
- Name the branch `claude/mis-0267-...` so CI runs `check mission`.
