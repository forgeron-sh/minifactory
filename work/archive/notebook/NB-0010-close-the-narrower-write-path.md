+++
id = "NB-0010"
status = "fixed"
source = "MIS-0003 review"
file = "crates/minifactory-store/src/write.rs"
commit = "e25f871"
+++

A rule enforced on the group path is optional while a per-entity write path accepts the same events. When adding a rule that spans entities, close the narrower path for those events too. (Addressed by the first round of fix of MIS-0003.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `append` refuses a flow record with `NeedsGroup` (`minifactory-store/src/write.rs:266-307`, `stored.rs:104-107`); MIS-0003 fix round 1
