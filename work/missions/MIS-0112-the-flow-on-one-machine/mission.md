+++
id = "MIS-0112"
title = "Flow: the orchestrator runs two building agents at most, seeds their build folders, reuses the coder's record, and leaves no process behind"
status = "draft"
lane = "light"
difficulty = "low"
model = "sonnet"
decided = ["DEC-0063", "DEC-0067"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0063-a-commit-is-tested-in-full-once.md",
  "work/decisions/DEC-0067-orchestration-on-one-machine.md",
  "work/FLOW.md",
]
touches = [
  "work/FLOW.md",
  "work/prompts/coder.md",
  "work/prompts/fixer.md",
  "work/prompts/reviewer.md",
]
drives = []
+++

## Objective

`work/FLOW.md` says what the orchestrator does and no more, and `work/prompts/` holds the launch prompts. Neither says how many agents may build at once, how a worktree's build folder starts, what the orchestrator tests after a merge, or what an agent does with a long-lived process it started. After this mission, `FLOW.md` and the three prompts say what DEC-0063 (points 4 and 5) and DEC-0067 decide.

## Scope

**Out of scope.** The skills (MIS-0111). Any script or tool: the steps are written as commands in `FLOW.md`.

**Accepted risks.** None.

**Review focus.** A rule of DEC-0067 or of DEC-0063's points 4 and 5 missing from `FLOW.md`: milestone 1.

## Milestones

1. **`FLOW.md`.** The section "What the orchestrator does, and no more" gains: at most two agents that build or test at once on a 4-core machine; the command that seeds a new worktree's build folder (`cp -a --reflink=auto`) and when it applies; no local test run after a merge with no conflict, the tests of the conflicted crates after one with a conflict; one push per merged mission, bookkeeping included; a red CI on a merged head fixed before the next merge; long-lived processes ended when an agent reports; a merged mission's worktree and build folder removed.
2. **Prompts.** `coder.md`, `fixer.md` and `reviewer.md` each tell the agent to end any `minifactory view` or other long-lived process it started, with `kill -9` if it does not end, before it reports.

## Checklist

- [ ] `FLOW.md` states each of the seven rules of milestone 1, shown by the lines quoted in the report next to the decision point each comes from.
- [ ] The three prompts each hold the process rule of milestone 2, shown by the lines quoted.
- [ ] Preserved behaviour: every other rule of `FLOW.md` is unchanged, shown by `git diff work/FLOW.md` in the report.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- No code changes, so the repository checks are not part of this checklist.
- Write the rules as instructions to the orchestrator, in the style of the existing section.
