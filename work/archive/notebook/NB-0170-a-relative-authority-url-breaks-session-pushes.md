+++
id = "NB-0170"
status = "fixed"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/run.rs"
commit = "b69870c"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

An authority remote with a relative URL (`../authority.git`) fails every push of a session: the push runs from `.minifactory/worktrees/<MIS>`, where the relative path names nothing. Seen with `orchestrate MIS-0001` in a scratch project; an absolute URL works. Either resolve the URL against the main root, or refuse a relative one at `init` with the fix.

Fixed by MIS-0056 (head `b69870c`, valid at review 1, 2026-11-28; commits listed in its review.md).
