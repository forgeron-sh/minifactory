+++
id = "NB-0138"
status = "fixed"
source = "MIS-0038 review 1"
file = "crates/minifactory-cli/src/view/tests.rs"
commit = "899d615"
kind = "improvement"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Fixture::here` changes the process directory under a lock and does not restore it if the closure panics. A drop guard fixes it; a `&Store` variant of `read::board` and `read::show` would remove the need (`read.rs` was outside MIS-0038's touches). Cheap.

Fixed by MIS-0040 (valid at review 1, 2026-11-26).
