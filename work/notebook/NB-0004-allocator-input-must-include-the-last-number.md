+++
id = "NB-0004"
status = "open"
source = "MIS-0002 review"
file = "crates/minifactory-model/src/id.rs"
commit = "f8b02a1"
+++

A pure allocator that takes "the identifiers seen" is safe only if its input includes the last number handed out. Test it with the highest identifier removed, not only a low one. (Addressed by MIS-0003 milestone 1.)
