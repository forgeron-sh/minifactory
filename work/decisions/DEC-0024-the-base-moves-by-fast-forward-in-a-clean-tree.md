+++
id = "DEC-0024"
title = "The orchestrator moves a base checked out in a worktree only by fast-forward, and only when that worktree is clean"
status = "accepted"
amended_by = ["DEC-0064"]
kind = "architecture"
+++

## Context

DEC-0022 merges a mission's branch into the base in a temporary worktree. It then moves the base only if that merge and its checks succeed, and it never touches the human's tree. The base is the branch the orchestrator runs on, so it is normally checked out in the human's own worktree. If the orchestrator moves that branch's ref without updating the checked-out files, the worktree no longer matches its branch: git shows the merged changes as undone in the human's tree, and a commit made there would revert them.

The options weighed:
- **Fast-forward the human's worktree when it is clean.** The base advances, and the human's files follow it. A worktree with changes is left alone.
- **A base of the orchestrator's own**, never checked out by the human, merged by the human by hand. This is safe, but every mission then waits on a manual merge.
- **Never move the base.** The orchestrator prepares the checked merge on a branch, and the human fast-forwards it. Same cost as the option above.

The human chose the first option on 2026-11-26.

## Choice

- When the base is checked out in no worktree, the orchestrator moves its ref to the checked merge commit, as DEC-0022 says.
- When the base is checked out in a worktree, the orchestrator moves it only with a fast-forward of that worktree, as `git merge --ff-only` does there. It does so only when that worktree has no change, tracked or untracked, ignored files aside, at the moment of the move.
- When that worktree has changes, or the fast-forward fails, the base does not move. The mission waits with an inbox item that names the worktree and the checked merge commit, and the human finishes the move by hand or cleans the worktree and asks again.
- This is the one exception to "the human's tree is never touched" in DEC-0022. It only applies a fast-forward that the human's clean tree would accept from `git merge --ff-only`.

## Consequences

- With a clean tree, the human sees the base advance after each valid mission, with no manual step.
- Work in progress in the human's tree is never mixed with a merge: the orchestrator waits rather than merging into a dirty tree.
- The merge mission tests a base checked out nowhere, in a clean worktree and in a dirty one.
