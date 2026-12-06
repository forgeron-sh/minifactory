+++
id = "DEC-0011"
title = "Each role follows a versioned skill; a finding blocks only when it passes four tests"
status = "accepted"
amended_by = ["DEC-0116", "DEC-0119"]
kind = "process"
+++

## Context

The method of each role lived in short prompts in `work/prompts/`, and there was no instruction for the author. The history of MIS-0001 to MIS-0010 (`docs/research/07-internal-history.md`) shows two causes for the long review loops: checklist lines worded as universals with no written set of inputs, and blocks on crafted inputs nobody produces; and fixes that closed the instance a review named instead of its class. The instructions set 1.0.0 (`instructions/`) answers both. The human accepted it on 2026-11-25, with the instruction to keep the current model as far as possible and to measure by logging only, with no evaluation protocol for now.

## Choice

- Each role follows a skill in `.claude/skills/`: `write-mission` and `write-milestone` (author), `implement-mission` (coder), `review-mission` and `write-fix-brief` (reviewer), `apply-fixes` (resumed coder or fixer). The set is versioned as one unit in `instructions/`. A launch prompt names the skill to use.
- A mission gains a Scope section: out of scope, accepted risks, review focus.
- A finding blocks only if it passes four tests: category, evidence, realistic actor, in scope. Everything else is a notebook note.
- A refusal comes with `fix-brief-N.md`, and the next review checks that brief and the fix diff only.
- The verdicts `valid, chores pending` and `not valid, needs a human` are added to the files of this repository. They map onto the existing model: the first is `valid` once the chores are done, with no new review; the second is a mission the human widens, accepts as it is, or sets to `problem`.
- The limit of three fix rounds stays. Rounds 1 and 2 resume the coder; round 3 is a fresh `fixer`.
- New notebook notes carry `kind`, `actor`, `evidence` and `disposition`. Existing notes are not rewritten.
- Coder and fixer notes go to `notes/` inside the mission folder while this repository runs without drives (DEC-0001).

## Consequences

- `work/FLOW.md`, `work/prompts/`, `work/README.md`, `work/notebook/README.md` and `work/flow-log.md` follow this decision.
- The CLI model is unchanged: its review verdicts stay `valid` and `not valid`. Bringing the new verdicts, or the installation of the skills by `minifactory init`, into the product is a mission of its own.
- A crafted input no longer blocks unless the mission names it. Recall of the reviewer on such inputs may drop; this is accepted for speed, and the flow log records blocks raised and confirmed to see it.
- No claim of a gain is made from live missions (`instructions/EVALUATION.md`, Limits).
