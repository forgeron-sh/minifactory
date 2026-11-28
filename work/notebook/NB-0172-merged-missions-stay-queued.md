+++
id = "NB-0172"
status = "open"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "d9bb6c2"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

A mission merged by `orchestrate` stays `done` and counts as queued: `overview` shows `queued 2` with everything merged, and `orchestrate` with no argument visits each again ("already merged"). The queue should leave out a mission whose branch is merged into its base.
