+++
id = "NB-0236"
status = "fixed"
source = "MIS-0077 review 1, note 6 (from the coder's report)"
file = "crates/minifactory-cli/src/note.rs"
commit = "9703963"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "MIS-0093"
+++

The six `Kind` impls in `note.rs` (and the six `view` bodies, identical), the six `Stored` impls in `stored.rs`, and the test `Kind` in `tests/store/notes.rs` repeat one shape per type. The mission puts factoring them out of scope.

The hardening mission the mission names; medium.
