+++
id = "MIS-0271"
title = "Workspace: `minifactory finish` ends a session and refuses with its reasons while something is unsynced, unpushed or missing"
status = "draft"
difficulty = "medium"
model = "sonnet"
decided = [
  "DEC-0117",
  "DEC-0116",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0117-drives-sync-by-themselves-and-a-session-cannot-finish-with-a-conflict.md",
  "work/decisions/DEC-0116-role-instructions-are-skills-loaded-into-the-worktree.md",
  "crates/minifactory-cli/src/milestone.rs",
  "work/missions/MIS-0241-the-coder-is-done-pushes-and-the-server-opens-the-change/report.md",
]
touches = [
  "crates/minifactory-cli/src/finish.rs",
  "crates/minifactory-cli/src/finish/**",
  "crates/minifactory-cli/src/cli.rs",
  "crates/minifactory-cli/src/main.rs",
  "crates/minifactory-cli/src/actor.rs",
  "crates/minifactory-cli/src/help.rs",
  "crates/minifactory-cli/src/start.rs",
  "crates/minifactory-cli/src/watch.rs",
  "crates/minifactory-cli/src/watch/**",
  "crates/minifactory-model/src/finish.rs",
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-cli/tests/**",
]
drives = []
+++

## Objective

`minifactory finish` flushes the watcher and then refuses, one reason per line, while a drive file is unsynced or in conflict, a milestone the session started is not at a state its role may leave it in, the branch is not pushed, or the report the role writes is missing. When nothing is left it removes the loaded skills and ends the session. The rules are a pure function of the model so the runner applies the same ones to a session that ended without calling it.

## Scope

**Out of scope.**
- The runner calling it: MIS-0272.
- The gates of `milestone done` and `fix done`, which stay as they are.

**Accepted risks.**
- None.

**Review focus.**
- A refusal that cannot be cleared by the agent (a conflict only a human can settle): milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **The rules and the command, tests first.** `finish::check` over the session's state, then the command and the removal of the skills.

## Checklist

- [ ] Each reason refuses with its own line and none passes, shown by one model test per reason.
- [ ] With nothing left the loaded skills are removed and the session ends, shown by a CLI test.
- [ ] A conflict file that exists makes `finish` refuse and name the file, and after it is renamed or removed and synced `finish` passes, shown by a test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0270.
- `Watcher::unsynced` (the files not yet sent or in conflict) is not in MIS-0270 because it would have been dead code without `finish` (its report): add it here, used by the first reason of the command.
- Name the branch `claude/mis-0271-...` so CI runs `check mission`.
