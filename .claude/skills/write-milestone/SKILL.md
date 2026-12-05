---
name: write-milestone
description: ALWAYS use when writing or repairing one milestone of a Minifactory mission, from the write-mission skill or alone after a review showed a milestone was unclear. Produces one paragraph a coder can finish without asking.
---

# Write a milestone

A milestone is one numbered paragraph in a mission's Milestones section. The coder opens it, writes its tests, then its code, and closes it before the next one. It is a checkpoint only because it ends with a real check: a milestone with no test of its own stops no error.

## What the paragraph contains, in this order

1. **The outcome.** What exists at the end that did not exist before, as behaviour someone can observe: a command and its output, a function's contract, a refusal and its message. The bold title is that outcome, not an activity ("The launch plan, tests first", not "Refactor config").
2. **The decisions the coder cannot make alone.** Names, signatures, file names, environment variables, error shapes and exact values that the checklist or a later milestone relies on. The existing pattern to follow, by path. The choice made where two were reasonable, with its reason in one clause. Nothing more.
3. **The edge cases, decided.** Each input or failure the milestone must handle, with its result. Those it does not handle go to the mission's Out of scope or Accepted risks.
4. **The proof.** The tests to write first, their level (unit, through the binary, end to end), and that each fails before the code. For a fix, the test reproduces the cause.
5. **The boundary.** What it leaves to a later milestone, by number.
6. **The stop condition**, when one exists: "If <condition>, stop and say so in the report."

## Size and order

- The smallest unit with its own test cycle that a reviewer could reject while accepting its neighbours, and that leaves the tree green.
- Two independent proofs means two milestones. No test of its own means merge it into its neighbour. Fold setup, configuration and documentation into the milestone that needs them.
- A milestone uses only what earlier ones produce. One that settles an unknown (a reproduction, a spike) comes first and says what it must establish and what changes if the answer is the other one.
- Pure logic before I/O and wiring. Integration and end to end last.
- A new variant of a project enum and every exhaustive match it breaks go in the same milestone, in every crate and in the tests, so the tree builds at each milestone's code commit. Find those matches by search before writing, and put their files in `touches`.

## Rules

- One paragraph, about 60 to 180 words. Longer usually means code written in prose, or two milestones.
- Behaviour, not code. A signature or an exact value is fine when something else depends on it.
- No vague verb without a result, no quantifier without its written set, nothing optional.
- Same names as the rest of the mission. Say "exists in `path`, reuse it" for existing code.

## Template

```
N. **<Outcome>, tests first.** <What exists at the end, observable.> <Names, signatures and values others rely on; the pattern in `path` to follow.> <When <input>, <result>; when <failure>, <result>.> <A <level> test per case above, written before the code, each failing before it.> <Leaves <X> to milestone M.> <If <condition>, stop and say so in the report.>
```

## Self-check

- [ ] The title is an outcome and the first sentence says what can be observed.
- [ ] An engineer who has not seen the repository would produce one reasonable result for each point the checklist judges.
- [ ] Every name or value another milestone or a checklist line relies on is written here or earlier.
- [ ] Each edge case has a result or is excluded in the mission's Scope.
- [ ] The proof is tests written first that fail before the code. "It compiles" is not a proof.
- [ ] At least one checklist line depends on this milestone.
- [ ] Every file it needs is inside the mission's `touches`, including every caller of a function whose signature it changes, found by search, tests included.

## Debrief

End with these five fields. "Nothing to report" is a valid answer to each, and none blocks or fails the mission. What you write here is a lead, not a fact: say what you observed apart from what you suspect.

- Observed: what slowed you down, in one checkable sentence.
- Workaround: what you did instead.
- Cost: files read, commands run, retries, minutes.
- Evidence: event ids, commands, paths, decision ids.
- Suspected cause: a hypothesis, kept apart from what you observed.

At any time, `minifactory report --kind <kind> --observed "<text>"` writes the same thing as an event, with `--workaround`, `--cost`, `--evidence` and `--suspected-cause` as options. The kinds are context-missing, instruction-unclear, instruction-conflict, tool-slow, tool-failed, tool-missing, search-cost, environment and other. A failed report prints why and exits 0.
