+++
id = "NB-0020"
status = "fixed"
source = "MIS-0003 reviews 2 and 3"
file = "crates/minifactory-store/src/allocate.rs"
commit = "dd43834"
+++

`Stored` is sealed, but `allocate<I: NumberedId>` still accepts a caller's `NumberedId`, whose `Display` decides what a counter records, so a counter can be moved back. Check every generic bound of a public function, not only the one under review. (Addressed by MIS-0005 milestone 3.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `NumberedId` sealed (`minifactory-model/src/id.rs:110-124`); MIS-0005 milestone 3
