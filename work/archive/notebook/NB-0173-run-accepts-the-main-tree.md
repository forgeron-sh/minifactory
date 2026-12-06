+++
id = "NB-0173"
status = "fixed"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/run.rs"
commit = "b69870c"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`run` launched from the main tree runs the agent on the base branch itself, and `run --dry-run` says nothing. DEC-0022 puts each mission in its own worktree; `run` of a mission role (coder, reviewer, fixer) could refuse outside the mission's worktree, with the `worktree` command as the fix.

Fixed by MIS-0056 (head `b69870c`, valid at review 1, 2026-11-28; commits listed in its review.md).
