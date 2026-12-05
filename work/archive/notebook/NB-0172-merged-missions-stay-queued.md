+++
id = "NB-0172"
status = "fixed"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "b69870c"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A mission merged by `orchestrate` stays `done` and counts as queued: `overview` shows `queued 2` with everything merged, and `orchestrate` with no argument visits each again ("already merged"). The queue should leave out a mission whose branch is merged into its base.

Fixed by MIS-0056 (head `b69870c`, valid at review 1, 2026-11-28; commits listed in its review.md).
