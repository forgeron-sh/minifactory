+++
id = "MIS-0268"
title = "Workspace: the role instructions become skills that `start` loads into the worktree and `finish` removes"
status = "ready"
difficulty = "high"
model = "sonnet"
decided = [
  "DEC-0116",
  "DEC-0011",
  "DEC-0037",
]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0116-role-instructions-are-skills-loaded-into-the-worktree.md",
  "crates/minifactory-cli/src/instructions.rs",
  ".claude/skills/implement-mission/SKILL.md",
  "instructions/CHANGELOG.md",
]
touches = [
  "crates/minifactory-cli/src/instructions.rs",
  "crates/minifactory-cli/src/instructions/**",
  "crates/minifactory-cli/instructions/**",
  "crates/minifactory-cli/src/start.rs",
  "crates/minifactory-cli/src/start/**",
  "crates/minifactory-cli/src/machine/**",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/**",
  "crates/minifactory-cli/tests/**",
  "instructions/**",
]
drives = []
+++

## Objective

The embedded role texts become skills (a folder with `SKILL.md` and `references/`) that `minifactory start` writes into the skills folder of the agent tool, named `minifactory-<role>`, excluded from commits. `agent.toml` gains the name of an agent's skills folder, and a tool with none gets `.minifactory/INSTRUCTIONS.md` that the README points to. The skills read from `.minifactory/` and name the writing commands; none asks the agent to run `minifactory instructions`. The command stays and prints the same text. The instructions version moves to the next minor with its changelog entry.

## Scope

**Out of scope.**
- Removal at the end of a session: MIS-0271 (`finish`).
- The roles' method itself: it moves as it is, restructured only where it said "run minifactory show".

**Accepted risks.**
- The skills of this repository (`.claude/skills/`) and the embedded ones are kept in line by hand, as DEC-0037 said.

**Review focus.**
- A skill that still tells the agent to fetch its instructions or to `show` what the pack holds: milestone 1.
- A skill name that collides with a project skill: milestone 1.

## Milestones

Each milestone is a commit, tests first.

1. **Skills, tests first.** The embedded set as skill folders, `start` writes the role's, the exclusion, the fallback file, the version and changelog.

## Checklist

- [ ] After `start` with role coder the skills folder holds `minifactory-implement-mission` with `SKILL.md`, and `git status` shows nothing, shown by a CLI test.
- [ ] No embedded skill contains the text `minifactory instructions`, and each command a skill names exists in the binary, shown by a test over the set.
- [ ] An agent declaring no skills folder gets `.minifactory/INSTRUCTIONS.md`, and the README names it, shown by a test.
- [ ] `minifactory instructions coder` still prints the coder's text, shown by the existing test.
- [ ] The instructions version and changelog moved, shown by the instructions test.
- [ ] `cargo fmt` and the tests of the touched crates pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- Needs MIS-0267.
- Name the branch `claude/mis-0268-...` so CI runs `check mission`.
