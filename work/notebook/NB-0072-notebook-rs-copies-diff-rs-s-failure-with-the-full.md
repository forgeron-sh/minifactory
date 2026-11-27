+++
id = "NB-0072"
status = "fixed"
source = "MIS-0019 review 1, note 3"
file = "crates/minifactory-cli/src/notebook.rs"
commit = "28cee2f"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`notebook.rs` copies `diff.rs`'s `failure`, with the full `StoreError` match, because `diff.rs` was outside the mission's touches (the coder says so in the report). Two copies must be kept in step when a variant is added; the exhaustive match makes the compiler flag both, so nothing is lost silently.

A later mission could share one "a drive read under its readers rule" helper; small.

Fixed by MIS-0046 (`6250756`, valid at review 1, 2026-11-27).
