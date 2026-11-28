+++
id = "NB-0174"
status = "fixed"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/merge.rs"
commit = "b69870c"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`merge` run inside a mission worktree fails with "cannot merge into minifactory/MIS-0002: it is a mission's branch, not a base" and no fix line. The fix is to run it from the main tree; the message should say so.

Fixed by MIS-0056 (head `b69870c`, valid at review 1, 2026-11-28; commits listed in its review.md).
