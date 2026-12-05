+++
id = "NB-0164"
status = "fixed"
source = "MIS-0048 review 1, note 3"
file = "crates/minifactory-cli/src/notebook.rs"
commit = "8ef1ccb"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`notebook.rs` reads two saves with the same pattern `diff` had (history walk, then one walk per save) and can use `Store::drive_read`. NB-0060 named `diff` only; the report proposes this too.

One small mission, touching `notebook.rs` and its tests.

Fixed by MIS-0049 (`3def143`, valid at review 1, 2026-11-27).
