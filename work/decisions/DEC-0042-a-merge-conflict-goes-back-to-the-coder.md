+++
id = "DEC-0042"
title = "A merge conflict opens a merge round: the coder merges the base into the mission branch, the reviewer judges that merge, then the merge is tried again; a human is needed only after two such rounds"
status = "accepted"
amended_by = ["DEC-0064"]
kind = "architecture"
+++

## Context

In the demo of 2026-12-01, MIS-0001 and MIS-0002 both changed `src/lib.rs` and `src/main.rs`. MIS-0002 merged first; the merge of MIS-0001, coded and reviewed on the older base, conflicted. As DEC-0021 and DEC-0022 say, the mission stopped and waited on the human, whose only way out was to merge the base into the mission branch by hand, then merge again. That code was never reviewed: the reviewer had judged the branch before the hand merge. The refusal also named `minifactory merge`, a command DEC-0040 hides.

Two missions that touch the same files are common, and will be more so once several missions are queued. On 2026-12-01 the human approved the proposal of the supervising agent and asked for it to be built.

## Choice

- When the merge of a `done` mission conflicts, `run` and `orchestrate` do not hold it. They record an event `Conflicted` on the mission: the base commit the merge was tried on, the conflicting paths, and one fix item, *merge the base into the mission branch*, whose body names the base commit and the paths. The mission goes from `done` to `running` and a **merge round** is open.
- A merge round is worked like a fix round, with the same agent commands (`fix start`, `fix done`) and the same skill (`apply-fixes`). It is always the coder, resumed when its session can be resumed and launched fresh otherwise. The coder merges the base into the mission branch with a merge commit, keeps the intent of both sides, runs the checks, commits, and closes the item; that requests the review.
- The reviewer judges the merge round as it judges a fix round: the merge commit and the diff since the last verdict, against the mission and against what the base brought. A `valid` verdict makes the mission `done` and the merge is tried again at once. A `not valid` verdict opens an ordinary fix round, counted as fix rounds are (DEC-0021, `work/FLOW.md`).
- Merge rounds are counted apart from fix rounds. The third conflict of the same mission holds it as `done` (DEC-0025), with the conflicting paths as the reason and, as the next command, resolving on `minifactory/<MIS-ID>` by hand, then `minifactory mission release <MIS-ID>`, then `minifactory run <MIS-ID>`.
- A failure of the merge other than a conflict (a check that fails on the merged result, a refused push) still holds the mission, as today.
- No refusal or hold names a hidden command (DEC-0040): what used to say `minifactory merge <MIS-ID>` says `minifactory run <MIS-ID>`.

## Consequences

- The model gains one event and a count of merge rounds on the snapshot; every exhaustive match on mission events gets its arm.
- The base never moves on code no reviewer saw: the merge that lands is the merge of a branch the reviewer judged, and a base that moved again in the meantime gives a new conflict or a clean merge whose checks still run.
- The coder, fixer and reviewer instructions say what a merge round is; the instruction set's version goes up.
- `run`'s live screen shows the merge round as one more coder and reviewer line before the merge.
- Running several missions at once (DEC-0040) stays a later decision; this one removes its main cost.
