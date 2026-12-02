+++
id = "MIS-0112"
title = "Flow: the orchestrator runs up to three building agents, reuses the coder's record, launches nothing under nohup, and leaves no process behind"
status = "ready"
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

`work/FLOW.md` says what the orchestrator does and no more, and `work/prompts/` holds the launch prompts. Neither says how many agents may build at once, what the orchestrator tests after a merge, how a long run is launched, or what an agent does with a long-lived process it started. After this mission, `FLOW.md` and the three prompts say what DEC-0063 (points 4 and 5) and DEC-0067 decide.

## Scope

**Out of scope.** The skills (MIS-0111). Any script or tool: the steps are written as instructions in `FLOW.md`.

**Accepted risks.** None.

**Review focus.** A rule of DEC-0067 or of DEC-0063's points 4 and 5 missing from `FLOW.md`: milestone 1.

## Milestones

1. **`FLOW.md`.** The section "What the orchestrator does, and no more" gains: up to three agents that build or test at once on a 4-core machine; no local test run after a merge with no conflict, the tests of the conflicted crates after one with a conflict; one push per merged mission, bookkeeping included; a red CI on a merged head fixed before the next merge; long-lived processes ended when an agent reports and after any full run of the CLI test suite; no run launched under `nohup` or a wrapper that ignores SIGHUP (`setsid` for a detached run); a merged mission's worktree and build folder removed.
2. **Prompts.** `coder.md`, `fixer.md` and `reviewer.md` each tell the agent to end any `minifactory view` or other long-lived process it started, with `kill -9` if it does not end, before it reports, and never to launch a run under `nohup`.

## Checklist

- [ ] `FLOW.md` states each of the seven rules of milestone 1, shown by the lines quoted in the report next to the decision point each comes from.
- [ ] The three prompts each hold both rules of milestone 2, shown by the lines quoted.
- [ ] Preserved behaviour: every other rule of `FLOW.md` is unchanged, shown by `git diff work/FLOW.md` in the report.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- No code changes, so the repository checks are not part of this checklist.
- Write the rules as instructions to the orchestrator, in the style of the existing section.
