---
name: write-fix-brief
description: ALWAYS use as the `reviewer` when a review's verdict is not valid, to turn the blocking findings into a fix brief. Produces fix-brief-N.md, a small mission for the fixer and the standard of the next review.
---

# Write a fix brief

The fix brief is a small mission for the fixer. Only blocking findings enter it. It is the standard of the next review: what is not in it will not be checked, and what is in it will be. One agent will work all its items in order.

Write it as `fix-brief-N.md` next to the review, where N is the fix round it opens: `fix-brief-1.md` with the first refusal. The fixer answers it with `fix-round-N.md`.

## Header

- Mission, reviewed commit, round N of 3.
- The items in working order: dependencies first, then smallest.
- One line: everything not listed here is a note in the notebook, and is not to be touched in this round.
- One line: keep every existing assertion.

## One section per item

```markdown
### Item <round>.<n>: <imperative title, under 80 characters>

- **Blocks because:** <mission line, rule, wrong result or security>, with the quoted line or rule.
- **Evidence:** at `<commit>`: the command or failing test, and the observed output trimmed to the lines that show the defect.
- **Actor:** who produces the input and through what path.
- **Expected:** the behaviour after the fix, in one testable sentence that names the whole input class.
- **Scope:** the files this item may touch, inside the mission's `touches`.
- **Proof of done:** the tests to write first, which fail at `<commit>` and pass after, one per member of the input class. The commands the next reviewer will run.
- **Non-goals:** variants left out on purpose, each with its note id.
- **Depends on:** other items, if any.
```

## Rules

- **Name the class, not the instance.** If you found one bad input, list its siblings (other folders, entity kinds, paths, locations) that the mission puts in scope, and put them in Expected and in Proof of done. A brief that tests only the input you found sends the next review to its neighbour.
- Siblings the mission does not put in scope go to Non-goals with a note, not into the item.
- Describe the defect and the expected behaviour. A suggested approach is optional and marked "Suggestion". The fixer owns the design.
- One item per cause. Two symptoms with one cause are one item.
- An item whose fix needs a file outside `touches` or a new decision does not go in a brief. The verdict becomes `not valid, needs a human`.
- A brief with more than three items is a sign that a note was promoted to a block. Check each item against the four blocking tests again.

## Debrief

End with these five fields. "Nothing to report" is a valid answer to each, and none blocks or fails the mission. What you write here is a lead, not a fact: say what you observed apart from what you suspect.

- Observed: what slowed you down, in one checkable sentence.
- Workaround: what you did instead.
- Cost: files read, commands run, retries, minutes.
- Evidence: event ids, commands, paths, decision ids.
- Suspected cause: a hypothesis, kept apart from what you observed.

At any time, `minifactory report --kind <kind> --observed "<text>"` writes the same thing as an event, with `--workaround`, `--cost`, `--evidence` and `--suspected-cause` as options. The kinds are context-missing, instruction-unclear, instruction-conflict, tool-slow, tool-failed, tool-missing, search-cost, environment and other. A failed report prints why and exits 0.
