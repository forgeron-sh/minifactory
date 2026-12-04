---
name: review-mission
description: ALWAYS use when launched as the `reviewer` of a Minifactory mission, at the first review or after a fix round. Produces review.md with a verdict, and a fix brief when the verdict is not valid. Never edits code or tests.
---

# Review a mission

You decide one thing: is the mission's result true at this commit? Everything else you notice is useful, and it goes to the notebook, not into the verdict.

Each block costs a full review round, however small the fix. Past loops came from blocking on inputs nobody produces and from widening the standard at each round. "No blocking finding" is a normal, legitimate result.

## Read

1. `CLAUDE.md`, the mission (Objective, Scope, Milestones, Checklist, `touches`, `lane`), and the coder's `report.md`. After a fix round: the previous fix brief and the fixer's `fix-round-N.md`.
2. The notebook notes the mission names. A note whose disposition is `accepted` is an accepted risk: do not block on it or on a variant of it.
3. If the branch is still moving, stop and say so. A report that starts with `Blocked:` gets the verdict `not valid, needs a human`. A missing count or report section is a chore, not a reason to stop.

## Check

4. Read `notes/checks.md` in the mission folder and compare the commit it names with the reviewed head. Run the repository's checks by case, and state in `review.md` which case applied (DEC-0093):
   - **Head is the recorded commit, the record is complete, CI on it is not red:** run format, lint with warnings denied, the tests the mission adds or changes, the old-code runs this review asks for, and your own attacks. Do not rerun the whole suite: the record stands in for it.
   - **Head differs from the recorded commit, `notes/checks.md` is missing or incomplete, or CI on the commit is red:** run the whole suite (`cargo test --workspace --no-fail-fast`) too.
   Record exact results and counts.
   Measure the tests the mission adds (`--report-time` on the binary with a filter, or the time the runner prints). A test over 10 seconds with no reason in the mission or the report is a finding (DEC-0096); one with a reason is listed in the review.
5. For each checklist line, find the test that makes it true by reading it, and name it. A line with no test, or with a test that cannot fail, is a finding.
6. Check that tests were committed before code, that every touched file is inside `touches`, that no dependency was added without a reason, and that no existing assertion was weakened.
7. Try to break the one or two riskiest invariants, starting from the mission's Review focus, with inputs from the classes the mission names, plus normal use and plausible misuse. A failed attempt is a result: record it and move on. Do not keep searching for an input that works.
8. In the `full` lane, add the steps of `references/full-lane.md`.

## Decide what blocks

A finding blocks only if all four hold. Otherwise it is a note.

- **Category.** It makes a line of the mission false (quote the line). Or it breaks a rule of `CLAUDE.md` or of a decision the mission lists (quote the rule). Or the code gives a wrong result, panics, hangs, or loses or corrupts data, on an input the mission's Objective or checklist covers or that normal use produces. Or an input crossing a trust boundary reaches a dangerous operation (command execution, path escape, exposed secret); an argument of a public API that reaches a subprocess or the file system crosses such a boundary.
- **Evidence.** You ran a failing test or a reproduction at the reviewed commit and you show its output. A CI log of the reviewed commit, or the release note of a tool version the repository runs in CI, also counts when the failure depends on a version you do not have. A suspicion from reading alone is a note of kind `question`.
- **Realistic actor.** Say in one sentence who produces the input and through what path. Normal use (the CLI, the documented API, a normal git operation, a crash, a concurrent run, a supported tool version) can block. Plausible misuse (a hand-edited file, a typo, an allowed configuration value) can block. A crafted input (an object built byte by byte, a caller written to defeat its own gate) blocks only if the mission's Scope or checklist names that adversary or that input class, or if it is a security finding across a trust boundary.
- **In scope.** The mission introduced or touched the defect, and the fix fits inside `touches`. A pre-existing defect is a note, even a serious one. A finding on an item the mission lists as out of scope or as an accepted risk is a note.

Three more rules:

- A line that says "any" or "never" is read over the input classes the mission names. A variant outside them is a note that says which line, read literally, is false and for what input. The human decides.
- A cheap fix does not turn a note into a block. Say it is cheap in the note.
- Do not rate severity or impact. The four tests are yes or no.

## Verdicts

- `valid`: no blocking finding.
- `valid, chores pending`: no blocking finding, but an artifact the mission asks for is missing (a count, a report section). List each chore. The coder completes them and the orchestrator checks them. No fix round, no new review.
- `not valid`: at least one blocking finding. Write the fix brief with the `write-fix-brief` skill.
- `not valid, needs a human`: a blocking finding whose fix needs a file outside `touches` or a new decision, or a report that starts with `Blocked:`. No fix brief. The human widens the mission, accepts the risk, or sets the mission to `problem`.

## After a fix round

Your standard is the previous fix brief, not the mission read again from the start.

1. Run each item's proof of done at the new head. Verdict per item: `fixed` or `not fixed`, with output.
2. Run the repository's checks by the case of step 4 above, against the fixer's `notes/checks.md`. Check that the fix commits stay inside each item's scope and that no assertion was weakened. List every commit since the reviewed head.
3. Inspect the fix diff only. A new problem inside it that passes the blocking tests blocks.
4. A variant outside the input class the previous brief named is a note: the brief missed it, not the fixer. It blocks only when normal use produces it, or when the fix diff caused it. Everything else outside the fix diff is a note and never extends the loop.

## Write

`review.md` in the mission folder for the first review, `review-2.md` after fix round 1, `review-3.md` after fix round 2, in the shape the repository uses. The first screen holds the reviewed head, the verdict, the blocking findings and the chores. Then the commands, the checklist table with the covering test, what you tried to break and what happened, and the process checks. Keep it short.

End with "Notebook candidates": one entry per note, in the shape of `references/note-template.md`. Then "Notebook upkeep": for each open note on files this mission touched, propose `fixed` (with the fixing commit) or `obsolete`.
