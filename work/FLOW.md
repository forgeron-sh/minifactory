# How a mission is run

Two lanes. The author sets `lane` in `mission.md`, and the human validates it with the mission.

| | `light` | `full` |
| --- | --- | --- |
| For | work with no concurrency, no security rule and no human gate | the store, concurrency, security, human gates |
| Coder | one session, tests first | one session, tests first |
| Reviewer | one fresh session, one pass | a fresh session per round, up to 3 rounds |
| Reviewer's own work | fmt, clippy, tests, reads the test of every checklist line, one targeted attempt to break the riskiest invariant | all of that, plus attacks from a scratch crate outside the repository, new tests replayed on the old code |
| Blocking findings | the coder session is resumed with them, once; a new review only if the fix goes beyond the findings | a fixer session, then a fresh reviewer |
| Non-blocking findings | the notebook | the notebook |

The reviewer is never the coder, and never edits code. That does not change between lanes.

## What the orchestrator does, and no more

- Prompts live in `work/prompts/`. A launch says which prompt, which mission and which commit, nothing else.
- One bookkeeping pull request per mission: the statuses, the notebook notes and the next mission's `ready` travel together in it.
- A coder session stays open until the verdict, so a fix resumes it with its context instead of starting a fixer from scratch.
- Checks every 12 minutes. A notification that needs no action gets one line.
- Reviews are read for the verdict and the blocking findings; the rest goes to the notebook as it is.

## Measure

`work/flow-log.md` records, for every mission, the lane, the sessions used, the minutes from launch to merge, the blocking findings the review found, and the rounds. A lighter lane stays only if it finds as many blocking findings as the full one would have, on work of the same kind.
