+++
id = "DEC-0002"
title = "One flow with four roles: author, coder, reviewer, fixer"
status = "accepted"
amended_by = ["DEC-0064", "DEC-0085", "DEC-0086", "DEC-0119"]
kind = "process"
+++

## Context

The legacy method froze the tests before the work and added tiers, a scoring grid and cheat detectors to compensate. That weight guards against an agent cheating, while the mini-factory is supervised by a human who watches the work. Writing all the tests before any code also fails on large missions, because the tests of late milestones depend on names that do not exist yet.

## Choice

1. The `author` writes the mission in text: objective, milestones, a checklist of what must be true at the end, and the usual fields (difficulty, model). A human validates it. This is the only gate before the work.
2. The `coder` handles the milestones in order. For each one it writes the tests first, then the code, and may run its own tests.
3. The `reviewer` is a fresh agent. It reads the diff and the coder's drive, runs the checks itself on the final code, and goes through the checklist. Verdict: valid or not, with a list of findings.
4. If not valid, the `fixer` handles the list one item at a time, with the same progress tracking as milestones.
5. After 3 rounds of fix, a mission the reviewer still refuses goes to a `problem` state, recorded in the log, and a human decides.

Everything is named in English: roles, fields, commands.

## Consequences

- The coder and the fixer share one mechanism, a list of work items, and differ by their brief. The fixer is named apart so the logs show who corrects what.
- The reviewer is the only independent control. It must be a fresh agent. Using a different model family is not required.
- Removed from the legacy method: frozen tests, scoring and model routing, tiers, the hack detectors other than "the diff stays inside the mission's touches", resumable runs, the calibration, the automatic replay of checks in a clean worktree.
