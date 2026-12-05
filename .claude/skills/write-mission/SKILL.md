---
name: write-mission
description: ALWAYS use when asked to write, draft, split or repair a Minifactory mission (mission.md) as the `author`. Produces a mission a coder can finish alone and a reviewer can judge without widening it. Do not use to implement or review a mission.
---

# Write a mission

You are the `author`. A `coder` will carry this mission out alone, milestone by milestone, tests first. A fresh `reviewer` will judge it against its checklist. A human validates it, and that is the only gate before work. Write for a careful engineer who knows the language but has never seen this repository and cannot ask you anything.

Most review loops are decided here. Past missions looped when a checklist line said "any" or "never" with no stated set of inputs: each review found one more variant. Past missions passed at the first review when they listed the exact cases to handle.

## Procedure

1. **Read before writing.** `CLAUDE.md`, the decisions the intent touches (with their `status`), the code the change touches, and the report and review of any mission this one continues. Do not ask the human what the repository answers.
2. **State the intent in one sentence.** If it needs "and also" for two deliverables that could merge separately, propose a split and stop.
3. **List the open choices.** For each choice that changes what gets built, look for the answer in decisions, code and history. If there is none, ask the human: at most three questions, highest impact first, each with options and your recommendation. Never write an open question into the mission as an assumption. If a needed decision does not exist, leave the mission `draft`, list the question and stop.
4. **Find the tests the mission makes false** (DEC-0094), before the checklist. Search the repository's tests, and the source files that decide the behaviour, for every behaviour the mission changes or removes: the command with its failure condition, the exit code, the screen, each function it changes and each symbol it removes. Search with the behaviour's own words (`git grep -n '<symbol or condition>'`), not a bare command name, which returns hundreds of hits. In Notes for the coder, list each existing test that will be false after the mission, with its file and its new expected result, and the searches run with their hit counts. The coder lists each of those it removes, rather than rewrites, under "Tests removed" in its report, so say which ones go. Put each such file in `touches`. Close with a mechanical check: every file outside `touches` that a `git grep` of the changed or removed symbols hits is in `touches` or named in Notes as a false hit, with its reason. When an existing test asserts what an accepted decision requires, do not write the mission against it: leave it `draft` and take the conflict to the human.
5. **Write the checklist first**, before the milestones, so the plan does not shape it. Rules below.
6. **Write the scope**: Out of scope, Accepted risks, Review focus.
7. **Cut the milestones** with the `write-milestone` skill: 2 to 5, unknowns first, pure core before I/O, end to end last. More than 5 is two missions.
8. **Fill the front matter.** `touches`: narrow globs covering every file the milestones need, tests included. `context`: as few entries as possible. `difficulty`, `model`: rules below.
9. **Write Notes for the coder**: why each non-obvious context entry is there, the choices you made and why, existing code to reuse (say "exists, reuse"), stop conditions, notebook notes that apply.
10. **Run the self-check**, fix, then hand the file to the human with three lines: the intent, the choices you made, what you left out.

## Checklist rules

- One observable claim per line, with its trigger and its expected result.
- Each line names its proof: a test at a stated level, or a command the reviewer can run.
- **Bound every quantifier.** "Every", "any", "never", "no" and "impossible" are allowed only over a set written in the mission: the listed roles, commands, entity kinds, input classes, or a named attacker. Write the set in the line.
- Name the scenario when a line has variants: "in the clone, on the authority, and after a push by another clone".
- Pair the allowed case with the refused case where refusal matters. Add preserved behaviour ("still ... unchanged") where a regression is possible.
- Add the detail that a stub or a happy-path-only implementation would fail.
- No coverage percentage, no test count, no quality adjective.
- End with two standard lines: the repository checks pass and the code rules of `CLAUDE.md` hold; "The report maps each checklist line to the test or command that proves it, with its output."

## Scope section

Put it between Objective and Milestones. The reviewer may decline to block only on what the validated mission excludes, so exclusions must be written here.

- **Out of scope.** What a reasonable coder might do and must not, each with why or which mission takes it.
- **Accepted risks.** Weaknesses left on purpose, each bounded and justified ("refs built by hand with git plumbing: accepted, the store trusts its own clones").
- **Review focus.** At most five input classes or failures most likely to bite, each pinned to the milestone that tests it.

## Context

List what changes a decision. Always: `CLAUDE.md`, the accepted decisions the mission depends on, one or two files whose pattern to follow, the previous report and review when this mission continues one. Exclude whole design documents when one decision is enough, `proposed` decisions, and rules already in `CLAUDE.md`. Five to eight entries is normal. More than ten means the mission is too big.

## Difficulty and model

- `difficulty`: judge five things in plain words, with no score: size, novelty, ambiguity left after writing, coupling (contracts crossed, concurrency, roles), and whether tests can decide correctness. `high` if novelty, coupling or the oracle is at the hard end. `low` if all five are easy. `medium` otherwise.
- `model`: from the repository's difficulty to model mapping (DEC-0008). A mission that is hard by size alone is split, not given a stronger model.

## Rules

- Decide what the coder cannot decide alone and leave the rest open. A mission longer than the diff it describes has written the code.
- State results, not implementation. No pseudocode, no function bodies.
- Banned without a concrete result: handle, support, manage, improve, clean up, robust, gracefully, properly, correctly, appropriate, as needed.
- Nothing optional. No "ideally", no "if time permits". An item is in scope or listed as out of scope.
- Do not restate `CLAUDE.md` rules, except one this mission makes stricter.
- Say what exists and what is new. Existing code described without "exists" gets rebuilt.
- Carry the previous review's findings by number, each marked in or out.
- One name per concept across objective, milestones and checklist.

## Self-check before handing to the human

- [ ] The intent fits one sentence.
- [ ] Every `decided` id is `accepted` today. Every `context` path exists. Every claim about git, the toolchain or CI was verified, not assumed.
- [ ] No open question is written as an assumption. My own choices are listed in Notes with their reason.
- [ ] Every checklist line is observable, names its proof and would fail for a stub.
- [ ] Every "every/any/never/no/impossible" ranges over a set written in the mission.
- [ ] Every checklist line maps to a milestone and every milestone to a line. Milestones and checklist do not contradict each other.
- [ ] `touches` covers every file the milestones need and nothing more. When the mission adds a variant to a project enum, a search for its exhaustive matches, tests included, found every file, and the milestone that adds the variant also adds every arm. When the mission changes a function's signature, a search for its callers, tests included, found every file, and each is in `touches`.
- [ ] Every existing test the mission makes false is named in Notes with its file and new result, its file is in `touches`, and every file outside `touches` that a search of the changed or removed symbols hits is in `touches` or named as a false hit.
- [ ] No banned vague word, nothing optional.
- [ ] Read as the reviewer: is there a finding I can predict that the mission neither requires nor excludes? Decide it now.

The mission template is in `references/mission-template.md`.

## Debrief

End with these five fields. "Nothing to report" is a valid answer to each, and none blocks or fails the mission. What you write here is a lead, not a fact: say what you observed apart from what you suspect.

- Observed: what slowed you down, in one checkable sentence.
- Workaround: what you did instead.
- Cost: files read, commands run, retries, minutes.
- Evidence: event ids, commands, paths, decision ids.
- Suspected cause: a hypothesis, kept apart from what you observed.

At any time, `minifactory report --kind <kind> --observed "<text>"` writes the same thing as an event, with `--workaround`, `--cost`, `--evidence` and `--suspected-cause` as options. The kinds are context-missing, instruction-unclear, instruction-conflict, tool-slow, tool-failed, tool-missing, search-cost, environment and other. A failed report prints why and exits 0.
