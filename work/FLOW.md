# How a mission is run

Each role follows its skill in `.claude/skills/` (DEC-0011). The set is versioned in `instructions/`.

| Role | Skill | Writes |
| --- | --- | --- |
| `author` | `write-mission`, which calls `write-milestone` | `mission.md` |
| `coder` | `implement-mission` | code, `report.md`, `notes/` in the mission folder |
| `reviewer` | `review-mission`, then `write-fix-brief` on a refusal | `review.md` or `review-N.md`, `fix-brief-N.md` |
| `coder` resumed, or `fixer` | `apply-fixes` | code, `fix-round-N.md`, `notes/fixes/round-N/` |

Two lanes. The author sets `lane` in `mission.md`, and the human validates it with the mission.

| | `light` | `full` |
| --- | --- | --- |
| For | work with no concurrency, no security rule and no human gate | the store, concurrency, security, human gates, or a checklist that names an adversary |
| Reviewer's own work | the main steps of `review-mission` | the same, plus `review-mission/references/full-lane.md` |

The reviewer is never the coder, and never edits code. That does not change between lanes.

## Verdicts and rounds

- `valid`: the mission is done.
- `valid, chores pending`: the coder completes the chores, the orchestrator checks them, no new review. Then `valid`.
- `not valid`: the reviewer writes `fix-brief-N.md`. Rounds 1 and 2 resume the coder session with it; round 3 is a fresh `fixer` on a stronger model for the items still not fixed. The next review checks the brief and the fix diff only.
- `not valid, needs a human`: no fix brief. The human widens the mission, accepts the risk, or sets it to `problem`.
- After round 3, a mission still not valid goes to `problem` and the human decides.
- Parallel agents on one round only for large items on disjoint files.
- A blocking finding never becomes a separate mission. Notes are grouped into a hardening mission by a later author.

## Model

The author writes `difficulty` and `model` (DEC-0008). The mission's `model` is the coder's.

The mapping in use since 2026-11-25, set by the human to spend fewer tokens:
- the coder runs on `sonnet` at every difficulty;
- the reviewer runs on `sonnet`, except for a `high` mission, where it runs on `opus`;
- the round-3 fixer runs on `opus`.

From MIS-0005 to MIS-0027, the mapping was `low` on `sonnet`, `medium` and `high` on `opus`. `work/flow-log.md` records the model of each row, so a change in first-review results shows. A mission hard by size alone is split.

## What the orchestrator does, and no more

- Prompts live in `work/prompts/`. A launch says which prompt, which mission and which commit, nothing else.
- One bookkeeping pull request per mission: the statuses, the notebook notes and the next mission's `ready` travel together in it.
- A coder session stays open until the verdict, so a fix resumes it with its context.
- Checks every 12 minutes. A notification that needs no action gets one line.
- Reviews are read for the verdict, the blocking findings and the chores; notebook candidates go to the notebook as they are.
- Up to three agents that build or test at once on a 4-core machine (DEC-0067).
- After a merge with no conflict, no local test run: CI on the pushed head is the full run of the merge. After a merge with a conflict, run the tests of every crate that holds a conflicted file, before the push (DEC-0063).
- One push per merged mission, the bookkeeping (status, flow log, notebook) included (DEC-0063).
- A red CI on a merged head is fixed before the next merge (DEC-0063).
- End any `minifactory view` or other long-lived process still running when an agent reports, and after any full run of the CLI test suite, with `kill -9` if it does not end, until MIS-0109 is merged (DEC-0067).
- Launch no run under `nohup` or any wrapper that ignores SIGHUP: its children ignore the signal and tests fail. A detached run uses `setsid` (DEC-0067).
- Remove a mission's worktree and its build folder once the mission is merged (DEC-0067).

## Measure

`work/flow-log.md` records one row per mission (columns in its header). Live missions differ from one another, so the log shows a trend and supports no claim of a percentage gain (`instructions/EVALUATION.md`). A lighter lane stays only if it finds as many blocking findings as the full one would have, on work of the same kind.
