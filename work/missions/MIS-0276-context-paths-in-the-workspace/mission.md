+++
id = "MIS-0276"
title = "Workspace: a mission lists its context paths in the model, the pack names them and `start` writes them from the base of the mission"
status = "ready"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0115",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0115-a-session-starts-in-a-workspace-of-files-made-for-its-mission.md",
  "work/missions/MIS-0266-workspace-pack/report.md",
  "work/missions/MIS-0267-start-command/report.md",
  "crates/minifactory-model/src/workspace.rs",
]
touches = [
  "crates/minifactory-model/src/progress.rs",
  "crates/minifactory-model/src/entity.rs",
  "crates/minifactory-model/src/entity/tests.rs",
  "crates/minifactory-cli/src/plan.rs",
  "crates/minifactory-cli/src/mission.rs",
  "crates/minifactory-model/src/workspace.rs",
  "crates/minifactory-model/src/workspace/**",
  "crates/minifactory-protocol/**",
  "crates/minifactory-server/**",
  "crates/minifactory-cli/src/start.rs",
  "crates/minifactory-cli/src/start/**",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

The model's mission does not list its `context` paths, so the pack has no `context/` folder and `start` writes none (reports of MIS-0266 and MIS-0267). After this mission a mission carries its context paths (read from `mission.md` when it is created or planned), the pack lists them, and `start` writes each file from the base commit of the mission into `.minifactory/context/` with its path preserved, or a placeholder naming the path when the file is not on the base. A decision listed as context is already in `decisions/` and is not repeated.

## Scope

**Out of scope.**
- Product and architecture folders: MIS-0216.

**Accepted risks.**
- A context file changed on the base after the session started is not refreshed until `start --refresh`.

**Review focus.**
- A context path leaving the repository (`..`, absolute): milestone 1.
- A large binary file copied whole: milestone 2.

## Milestones

Each milestone is a commit, tests first.

1. **The model and the pack, tests first.** `context` on the mission, parsed and validated, in the facts of the pack.
2. **`start` writes them.** From the base commit of the worktree, with a size cap per file.

## Checklist

- [ ] A mission created from a `mission.md` with context paths holds them and refuses a path outside the repository, shown by model tests.
- [ ] `start` writes each listed file under `.minifactory/context/` read-only and a placeholder for a missing one, shown by a CLI test.
- [ ] A file over the size cap is replaced by a note naming the path and the cap, shown by a test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs nothing: MIS-0266 and MIS-0267 are merged.
- Name the branch `claude/mis-0276-...` so CI runs `check mission`.
