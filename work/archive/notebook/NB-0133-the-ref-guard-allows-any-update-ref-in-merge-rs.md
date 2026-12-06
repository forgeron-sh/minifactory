+++
id = "NB-0133"
status = "fixed"
source = "MIS-0037 review 1, note 3"
file = "crates/minifactory-store/tests/store/append.rs"
commit = "187f744"
kind = "design"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

The guard allows any `update-ref` text in any source file named `merge.rs`, and for any ref, not `refs/heads/` only; a comment or a write to `refs/minifactory/` in `merge.rs` passes it. DEC-0026 and the mission say "`update-ref` on `refs/heads/` only in `merge.rs`". Nothing writes there today.

If tightened, match the exact path `src/merge.rs` and a line that names `refs/heads` or `full`; small.

Fixed by MIS-0039 (valid at review 1, 2026-11-26).
