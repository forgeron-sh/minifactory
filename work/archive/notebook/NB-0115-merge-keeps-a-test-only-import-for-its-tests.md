+++
id = "NB-0115"
status = "fixed"
source = "MIS-0033 review 1, note 3"
file = "crates/minifactory-cli/src/merge.rs"
commit = "5ca98c6"
kind = "trap"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`merge.rs` keeps a `#[cfg(test)] use std::path::Path;` only because `merge/tests.rs`, outside the mission's `touches`, gets `Path` through `super::*`. A failed `git merge` also reports git's `error:`/`fatal:` lines now, not the last line of stderr or stdout (reported by the coder).

A later mission that touches `merge/tests.rs` gives it its own `use` and drops the cfg import; one line.

Fixed by MIS-0046 (`e5d8cdb`, valid at review 1, 2026-11-27).
