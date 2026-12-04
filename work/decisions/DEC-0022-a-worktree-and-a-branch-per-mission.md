+++
id = "DEC-0022"
title = "Each mission's code is written in its own worktree and branch, and the orchestrator merges it locally"
status = "accepted"
amended_by = ["DEC-0064"]
kind = "architecture"
+++

## Context

DEC-0021 lets the orchestrator merge a mission's work when the last verdict is valid and the checks pass. Nothing yet says where that work is written. Today `run` launches the agent in the current directory, so every session of every mission writes into the human's working tree, on whatever branch is checked out. The direction lists "how missions are materialised in working environments" as open.

The options weighed:
- **Everything on the current branch and working tree.** Nothing to merge, but nothing to refuse either: a `not valid` mission leaves its code in the human's tree, and the human cannot work beside the orchestrator.
- **A branch per mission in the human's working tree.** The orchestrator switches branches under the human's feet; uncommitted work of the human blocks it.
- **A worktree and a branch per mission.** The human's tree is never touched; each mission's code stays apart until merged, and a later decision can run two missions at once without changing this one.

The human accepted this decision on 2026-11-26.

## Choice

- When a mission's coder is first launched, the orchestrator creates the branch `minifactory/<MIS-ID>` from the branch the orchestrator runs on (the base), and a git worktree for it at `.minifactory/worktrees/<MIS-ID>/`, outside what git tracks.
- Every session of that mission (coder, reviewer, fixer) runs with that worktree as its working directory, through `run`. The mission's drives are restored there, so DEC-0020's saves work unchanged.
- When the mission's last verdict is `valid` and the checks pass on the result (DEC-0023), the orchestrator merges the mission branch into the base, in a temporary worktree of the base, with a merge commit, and moves the base only if that merge and its checks succeed. A conflict or a failing check stops the mission with an inbox item; the base does not move.
- After the merge, the orchestrator removes the mission's worktree; the branch stays until the human deletes it.
- The orchestrator never pushes the base branch to the authority's default branch (DEC-0021). It pushes the mission branch and the base branch to the authority when one is configured.

## Consequences

- The human can keep working in their own tree while the orchestrator runs.
- `run` gains a working directory per mission, given by the orchestrator; a human who runs `run` by hand keeps today's behaviour.
- A `not valid` or abandoned mission leaves no code in the base.
- Disk use grows by one worktree per mission in flight, which is one at a time under DEC-0021.
