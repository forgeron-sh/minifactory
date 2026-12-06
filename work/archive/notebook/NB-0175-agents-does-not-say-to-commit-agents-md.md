+++
id = "NB-0175"
status = "fixed"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/agents.rs"
commit = "b69870c"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`agents` writes `AGENTS.md` in the main tree, but a mission worktree sees it only once it is committed on the base. `agents` does not say so, so the first sessions run without it.

Fixed by MIS-0056 (head `b69870c`, valid at review 1, 2026-11-28; commits listed in its review.md).
