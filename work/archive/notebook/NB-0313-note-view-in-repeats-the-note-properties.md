+++
id = "NB-0313"
status = "open"
source = "MIS-0102 review 1, note 3 (reported by the coder)"
file = "crates/minifactory-cli/src/read.rs"
commit = "a18b38a"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`read::note_view_in` repeats, per note type, the list of properties `notes.rs` keeps private in `Entry` (priority, effort, severity, evidence, actor, level). A property added to a type in one place can be missed in the other, and the ticket would not show it.

A later mission with `notes.rs` in its touches exposes the per-type property list once and has both call it. Small.
