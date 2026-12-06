+++
id = "NB-0171"
status = "fixed"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/merge.rs"
commit = "b69870c"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

DEC-0022 (accepted) says the orchestrator "pushes the mission branch and the base branch to the authority when one is configured". `merge` pushes neither, and `sync` sends only `refs/minifactory/`, so a merged mission reaches the authority only by a manual `git push`. Seen in the rehearsal; `merge.rs` has no push.

Fixed by MIS-0056 (head `b69870c`, valid at review 1, 2026-11-28; commits listed in its review.md).
