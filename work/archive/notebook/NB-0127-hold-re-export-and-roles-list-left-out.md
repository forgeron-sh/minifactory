+++
id = "NB-0127"
status = "fixed"
source = "MIS-0034 review 1, note 2"
file = "crates/minifactory-model/src/lib.rs"
commit = "97aa614"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`flow::Hold` is not re-exported with the other flow types, so callers write `minifactory_model::flow::Hold`. `tests/cli/roles.rs` also does not list `mission hold` and `mission release` among the human gates (covered in `held.rs`). Both are the coder's candidates and are cheap.

A later mission adds the re-export and the two lines to the roles test.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
