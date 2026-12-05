+++
id = "DEC-0021"
title = "Orchestrator: merges only a valid verdict on green checks, one session at a time, in the foreground on the human's machine"
status = "accepted"
amended_by = ["DEC-0102", "DEC-0103", "DEC-0110"]
kind = "architecture"
+++

## Context

DEC-0019 puts the orchestrator first: a CLI mode that runs the flow for one repository on its own. It leaves three questions to a decision before any mission: what the orchestrator may merge on its own, how many sessions run at once, and where it runs. On 2026-11-25 the human delegated the chain of missions to a supervising agent, which has done by hand what the orchestrator will do: launch the coder, then the reviewer, merge on a valid verdict and green checks, resume the coder on a fix brief, start the next mission. This decision takes the conservative answer to each question so the first missions can be written; the human confirms or changes it. The human accepted it on 2026-11-25.

## Choice

- **Merges.** The orchestrator merges a mission's branch only when its last review says `valid` or `valid, chores pending`, and the repository's checks pass on the merged result (the commands listed in the repository's configuration, run locally). Any other verdict, a check that fails, or a merge conflict stops that mission and puts an item in the inbox. It never pushes to the default branch of the authority without a human gate; it pushes the working branch.
- **Concurrency.** One agent session at a time per repository. Missions run in the order the human queued them; a mission whose dependencies are not done waits.
- **Fix rounds.** Rounds follow `work/FLOW.md`: the coder is resumed for rounds 1 and 2, a fresh fixer runs round 3, and a mission still `not valid` after round 3 stops with an inbox item for the human.
- **Where.** On the human's machine, in the foreground of a terminal, through `run` (MIS-0010, DEC-0016, DEC-0020). Stopping the orchestrator (interrupt) stops the running session the way `run` does and leaves the queue as it was. No daemon, no cloud runner.
- **Questions.** A session that stops on a question (DEC-0017) leaves its mission waiting; the orchestrator moves to the next queued mission that does not depend on it.

## Consequences

- The first orchestrator missions build the loop above on top of `run`, without a terminal view; the view (DEC-0019 point 1) and the hypervision (point 2) come after.
- Raising concurrency, merging to the default branch on its own, or running elsewhere each needs a new decision.
- A supervising agent may keep chaining missions by hand until the orchestrator exists.
