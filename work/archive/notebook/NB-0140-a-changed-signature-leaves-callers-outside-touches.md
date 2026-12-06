+++
id = "NB-0140"
status = "fixed"
source = "MIS-0039 review, finding 1"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "fc3203f"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The mission's `touches` omitted `orchestrate.rs`, though its own text asks `orchestrate` to pass its watch to `spawn_and_wait_with`. The coder edited the one call site anyway (7 lines), as any signature change would need.

A later mission-writing check: grep the callers of a changed signature and list them in `touches`. One line in the author's skill.

Fixed by instructions 1.2.0 (2026-11-27): the `touches` self-check of `write-mission` and `write-milestone` asks for every caller of a changed signature.
