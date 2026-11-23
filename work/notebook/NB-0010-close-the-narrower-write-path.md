+++
id = "NB-0010"
status = "open"
source = "MIS-0003 review"
file = "crates/minifactory-store/src/write.rs"
commit = "e25f871"
+++

A rule enforced on the group path is optional while a per-entity write path accepts the same events. When adding a rule that spans entities, close the narrower path for those events too. (Addressed by the first round of fix of MIS-0003.)
