# Minifactory instructions

Version: see `VERSION`. One version covers the whole set, not one file.

The set holds the method of each role as skills, installed in `.claude/skills/` so that sessions in this repository load them. The orchestration rules below are adopted by DEC-0011 and written into `work/FLOW.md`. The launch prompts in `work/prompts/` stay short: they name the role, the mission and the commit, and point to the skill.

| Role | Moment | Skill | Writes |
| --- | --- | --- | --- |
| `author` | writing a mission | `write-mission`, which calls `write-milestone` | `mission.md` |
| `coder` | implementing | `implement-mission` | code, `report.md`, notes in the mission drive |
| `reviewer` | judging | `review-mission` | `review.md`, notebook candidates |
| `reviewer` | refusing | `write-fix-brief` | `fix-brief-N.md` |
| `coder` resumed, or `fixer` | correcting | `apply-fixes` | code, `fix-round-N.md` |

## How the roles fit

- The author bounds every checklist line and writes a Scope section (out of scope, accepted risks, review focus).
- The coder turns the mission into a contract with one row per requirement and per variant, then proves every row.
- The reviewer blocks only on a finding that passes four tests: category, evidence, realistic actor, in scope. Everything else is a notebook note.
- A refusal produces a fix brief: a few items, each naming a whole input class and its proof of done.
- One agent works all the items of a round. The next review checks the brief and the fix diff only.

## Orchestration rules that go with this set

These belong to the flow, not to a skill. They need a human decision before they replace what `FLOW.md` says today.

- The mission format gains a Scope section, the reviewer gains a second deliverable (`fix-brief-N.md`), and notebook notes gain four fields (`kind`, `actor`, `evidence`, `disposition`).
- Two verdicts are new: `valid, chores pending` and `not valid, needs a human`. After the second, the human widens the mission, accepts the risk, or sets the mission to `problem`.
- What blocks changes: a wrong result on an input the mission covers or that normal use produces now blocks without a checklist line, and so does a reachable security defect. A crafted input no longer blocks unless the mission names it.
- While the repository has no drives, coder and fixer notes live in a `notes/` folder inside the mission folder.
- Rounds 1 and 2: resume the coder with the fix brief. Round 3: a fresh `fixer` on a stronger model for any item still not fixed. After round 3, the mission goes to `problem`.
- Parallel agents on one round only for large items on disjoint files.
- `valid, chores pending`: the coder completes the chores, the orchestrator checks them, no new review.
- Notes are grouped into a hardening mission by a later author. A blocking finding never becomes a separate mission.

## Versioning

- MAJOR: the contract between roles changes (a file, a section, the verdict words, what counts as blocking).
- MINOR: a role is meant to behave differently (a step added, removed or reworded on purpose).
- PATCH: wording with no intended change in behaviour.

Write the changelog entry before running a comparison: what changes, the expected effect, the measure the claim rests on. `EVALUATION.md` says how to compare two versions.
