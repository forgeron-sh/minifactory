# Changelog

## 1.2.0 (2026-11-27)

One rule added at the human's request.

Changed:
- `write-mission` and `write-milestone`: when a mission changes a function's signature, every caller, tests included, is found by search and put in `touches`. MIS-0039 edited `orchestrate.rs` outside its touches for this reason (NB-0140).

Expected effect: no coder stopped, or edits accepted outside `touches`, because a changed signature breaks a caller the author did not list.

Measure: logging only, in `work/flow-log.md`.

## 1.1.0 (2026-11-25)

Two rules added at the human's request.

Changed:
- `implement-mission`: a new section "Asking the human". It says when a choice is a question rather than a ruling. A session launched by `run` asks through the inbox (`minifactory question ask`) and stops. A session started with `MINIFACTORY_ANSWERS` reads the answers and resumes from its notes (DEC-0017).
- `write-milestone` and `write-mission`: a new variant of a project enum and every exhaustive match it breaks go in one milestone, found by search, tests included. MIS-0020 and MIS-0022 each left the workspace unbuildable between two milestones (NB-0079).

Expected effect: no broken build between milestones when an enum grows; questions reach the human through the inbox instead of a report read only at review.

Measure: logging only, in `work/flow-log.md`.

## 1.0.1 (2026-11-25)

Installed in this repository. No change of behaviour: the skills are unchanged and live in `.claude/skills/`; this folder keeps the README, the changelog and the evaluation protocol. The orchestration rules were adopted by DEC-0011, mapped onto the current model (verdicts `valid` and `not valid` in the CLI, three fix rounds then `problem`).

Measure: logging only, in `work/flow-log.md`. No evaluation protocol is run for now.

## 1.0.0 (2026-11-24)

First versioned set. Baseline for comparison: the prompts in `work/prompts/` at the same date ("v0"), at commit a0a9714 of this repository.

Added:
- `write-mission` and `write-milestone`. No author instruction existed before.
- `write-fix-brief` and `apply-fixes`. Fix rounds were described only inside the coder and reviewer prompts.
- `implement-mission`: a contract with variants before code, a self-review gate, stop rules, notes for resuming.
- `review-mission`: four blocking tests, the verdicts `valid, chores pending` and `not valid, needs a human`, a re-review limited to the fix brief and the fix diff, notebook upkeep.

Changed against v0:
- A crafted input blocks only when the mission names that adversary.
- A reachable security defect blocks even when no checklist line covers it, and so does a wrong result on an input the mission covers or that normal use produces.
- On a later review, a variant outside the class the fix brief named is a note.
- A missing report artifact is a chore, not a fix round.

Expected effect, to be measured:
- fewer fix rounds per mission and fewer agent minutes to a clean merge;
- seeded-defect recall of the reviewer not lower than v0 by more than 10 points;
- false blocks on clean diffs not higher than v0.

Result: not measured yet. The first step is a run of v0 against itself to size the run-to-run noise.
