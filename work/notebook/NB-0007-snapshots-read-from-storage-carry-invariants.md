+++
id = "NB-0007"
status = "fixed"
source = "MIS-0002 review"
file = "crates/minifactory-model/src/flow.rs"
commit = "f8b02a1"
+++

Snapshots read from storage carry invariants that the event fold guarantees and deserialization does not. Decide which ones a reader checks. (Addressed by MIS-0003 milestone 1: round at most 3, hashes present from "tests written" on, items of an opened round and of the same mission.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `SnapshotIssue` round, hashes, fix round and mission checks (`minifactory-model/src/progress.rs:327-345`, `flow.rs:581-615`); MIS-0003 milestone 1
