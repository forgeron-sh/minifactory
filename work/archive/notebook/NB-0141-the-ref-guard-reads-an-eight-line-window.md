+++
id = "NB-0141"
status = "fixed"
source = "MIS-0039 review, finding 2"
file = "crates/minifactory-store/tests/store/append.rs"
commit = "fc3203f"
kind = "risk"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`base_move` judges an `update-ref` line in `src/merge.rs` by whether `refs/heads` or `&full` appears in the next eight lines. A new `update-ref` on another ref placed within eight lines of an existing `&full` would pass. The report states this limit.

Tighten if the file grows: parse the argument list instead of a window. Small.

Fixed by MIS-0041 (`22d2b91`, valid at review 1, 2026-11-27).
