# How a mission is run

Each role follows its skill in `.claude/skills/` (DEC-0011). The set is versioned in `instructions/`.

| Role | Skill | Writes |
| --- | --- | --- |
| `author` | `write-mission`, which calls `write-milestone` | `mission.md` |
| `coder` | `implement-mission` | code, `report.md`, `notes/` in the mission folder |
| `reviewer` | `review-mission`, then `write-fix-brief` on a refusal | `review.md` or `review-N.md`, `fix-brief-N.md` |
| `coder` resumed, or `fixer` | `apply-fixes` | code, `fix-round-N.md`, `notes/fixes/round-N/` |

A mission has no lane (DEC-0085). The checks run the code; the review reads it. The reviewer is never the coder, and never edits code.

## One mission, one pull request

- A mission is one vertical slice of a decision or of a group of related decisions, carried in one pull request. Its milestones are commits, not separate pull requests.
- The CI runs everything mechanical on the pull request: format, lint with warnings denied, and the tests, as `.github/workflows/ci.yml` and `.minifactory/checks.toml` say (DEC-0064). A failing run goes back to the coder; the review does not start until the run at the head passes.
- The reviewer runs no build, no test and no reproduction. It reads the diff and the log from the base, the mission, the decisions it lists and the coder's report, and goes through the fixed checklist of DEC-0085. What the CI covers is never a finding.
- DEC-0086 splits that review into a pipeline of finders and verifiers. Until the next instructions set ships its skills (`review-contract`, `review-defects`, `verify-finding`), one reviewer session runs the stages in turn with `review-mission`.
- Nobody pushes to `main`. The human merges.

## Verdicts and rounds

- `valid`: the pull request goes to the human to merge.
- `valid, chores pending`: the coder completes the chores, the orchestrator checks them, no new review. Then `valid`.
- `not valid`: the reviewer writes `fix-brief-N.md`, and the coder runs one fix round. The pull request then goes back to the human, who merges it or decides what comes next.
- `not valid, needs a human`: no fix brief. The human widens the mission, accepts the risk, or sets it to `problem`.
- A blocking finding never becomes a separate mission. A finding that does not block is written as a ticket for a later mission (DEC-0065, DEC-0086).

DEC-0021's three rounds (the coder for rounds 1 and 2, a fresh `fixer` for round 3) are the rule for projects Minifactory runs. This repository stops after one round and returns to the human.

## The workspace of a session in a project Minifactory runs

This repository does not run on Minifactory (DEC-0001), so none of this applies to the sessions that build it. In a project that does, a session starts with `minifactory start` (DEC-0115): `.minifactory/` holds its mission, milestones, decisions, context, tickets and drives as read-only files made for its role, never committed. Its role's method is a skill loaded into the worktree (DEC-0116). Drives are loaded by default and kept in sync by a watcher, the server merging concurrent changes and keeping both versions when it cannot (DEC-0117). The agent reads files, writes with the CLI, and ends with `minifactory finish`, which refuses with its reasons while a drive file is unsynced or in conflict, a milestone is open, the branch is not pushed or the report is missing.

## Model

The author writes `difficulty` and `model` (DEC-0008). The mission's `model` is the coder's.

The mapping in use since 2026-11-25, set by the human to spend fewer tokens:
- the coder runs on `sonnet` at every difficulty;
- the reviewer runs on `sonnet`, except for a `high` mission, where it runs on `opus`;
- the fixer runs on `opus`.

From MIS-0005 to MIS-0027, the mapping was `low` on `sonnet`, `medium` and `high` on `opus`. `work/flow-log.md` records the model of each row, so a change in first-review results shows. A mission hard by size alone is split.

## What the orchestrator does, and no more

- Prompts live in `work/prompts/`. A launch says which prompt, which mission and which commit, nothing else.
- The mission's statuses and its next mission's `ready` travel in the mission's own pull request.
- A coder session stays open until the verdict, so a fix resumes it with its context.
- Reviews are read for the verdict, the blocking findings and the chores.
- Checks every 12 minutes. A notification that needs no action gets one line.
- Up to three agents that build or test at once on a 4-core machine (DEC-0097).
- A pull request merges only when the CI run at its head passes: that run tested the merge commit GitHub builds, so the merge needs no test run of its own (DEC-0064). A conflict goes back to the coder, whose new head the CI runs again.
- A pull request merges only on a head that contains the current `main`. If `main` moved since the CI run, update the branch with a merge commit (`gh api -X PUT repos/{owner}/{repo}/pulls/{n}/update-branch`, never a force-push) and wait for the new run to pass (DEC-0118).
- CI is one job, scoped to the crates a change touches (DEC-0099); on `main` it runs the whole suite on each merged head and is never cancelled by a newer push (DEC-0118). A red run on `main` is fixed before the next merge.
- End any `minifactory` (its view) or other long-lived process still running when an agent reports, and after any full run of the CLI test suite, with `kill -9` if it does not end, until MIS-0109 is merged (DEC-0097).
- Launch no run under `nohup` or any wrapper that ignores SIGHUP: its children ignore the signal and tests fail. A detached run uses `setsid` (DEC-0097).
- Remove a mission's worktree and its build folder once the mission is merged (DEC-0097).

## Measure

`work/flow-log.md` records one row per mission (columns in its header). Live missions differ from one another, so the log shows a trend and supports no claim of a percentage gain (`instructions/EVALUATION.md`). The reviewer is measured as DEC-0085 says: rounds and minutes per mission, blocks a human overturned or accepted as they were, and defects that escaped to the checks or to a later mission.
