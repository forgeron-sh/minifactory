---
name: apply-fixes
description: ALWAYS use when a Minifactory review returns not valid with a fix brief, as the resumed `coder` or as the `fixer`. Works every item of the brief in order, tests first, and writes fix-round-N.md. Do not use to implement a mission from the start.
---

# Apply fixes

You work one fix brief, all its items, in its order. The next review checks the brief's proofs of done and your fix diff, nothing else. Past loops lasted because each fix closed one instance and the next review found its neighbour, and because two fixes each broke something beside them.

## Before starting

1. Read the fix brief whole, then the review it comes from. If you are a fresh fixer, also read `CLAUDE.md`, the mission and the notes in the mission drive.
2. Reproduce each item's evidence at the reviewed commit. If an item is unclear or its evidence does not reproduce, stop and say which before fixing anything: items can be linked.
3. If an item looks wrong (the code is right, or the expected behaviour contradicts the mission or a decision), say so with technical reasons in `fix-round-N.md` and do not implement it. A human rules.

## For each item, in the brief's order

4. **Siblings.** List the other inputs that reach the same code path, along the dimensions the brief names. Add a test for each one the brief puts in scope.
5. **Tests first.** Write the proof-of-done tests and commit them. Check that they fail at the reviewed commit and say which.
6. **Fix the cause** inside the item's scope. Commit. Never weaken an existing assertion.
7. **Side effects.** List what the change could break beside it (listings, error paths, other callers of the function you changed) and run or add a test for each.
8. Run the item's tests and the narrowest test modules of the files the fix changed, by `cargo test` filter, not the whole crate. Record the command and its result in `fixes/round-N/` in the mission drive, or in `notes/fixes/round-N/` inside the mission folder where the repository has no drives.

## Stay in the brief

- Do not fix notes, even easy ones. List what you notice under "Notebook candidates" in `fix-round-N.md`.
- A change outside the items' scope is a reason to stop and report.
- A sibling the brief lists under Non-goals stays out.

## At the end

9. Run the repository's checks once on the final commit: format, lint with warnings denied, and `cargo test --workspace --no-fail-fast`. Write the result to `notes/checks.md` in the mission folder: the commit, each command, the passed, failed and ignored counts per test binary, the wall time. A failing test that an open notebook note names as flaky is rerun alone once, and both results are written. A commit after the record that only adds or changes tests is followed by the test binaries it touched, not by a new full run.
10. Write `fix-round-N.md` in the mission folder, in the shape the repository uses: what was wrong, what changed, the tests and how they fail on the reviewed commit, what you decided, the commands, what was not done. Add the list of every commit since the reviewed head, the siblings and side effects you checked per item, and a "Notebook candidates" section. Every claim is measured.
11. Push. Stay open.

## Debrief

End with these five fields. "Nothing to report" is a valid answer to each, and none blocks or fails the mission. What you write here is a lead, not a fact: say what you observed apart from what you suspect.

- Observed: what slowed you down, in one checkable sentence.
- Workaround: what you did instead.
- Cost: files read, commands run, retries, minutes.
- Evidence: event ids, commands, paths, decision ids.
- Suspected cause: a hypothesis, kept apart from what you observed.

At any time, `minifactory report --kind <kind> --observed "<text>"` writes the same thing as an event, with `--workaround`, `--cost`, `--evidence` and `--suspected-cause` as options. The kinds are context-missing, instruction-unclear, instruction-conflict, tool-slow, tool-failed, tool-missing, search-cost, environment and other. A failed report prints why and exits 0.
