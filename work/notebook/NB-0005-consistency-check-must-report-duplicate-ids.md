+++
id = "NB-0005"
status = "fixed"
source = "MIS-0002 review"
file = "crates/minifactory-model/src/entity.rs"
commit = "f8b02a1"
+++

A consistency check over a list of records must also report two records with the same identifier, not only two records claiming the same slot. (Addressed by MIS-0003 milestone 1.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `PlanIssue::DuplicateMilestone` (`minifactory-model/src/entity.rs:301`), `SnapshotIssue::DuplicateFix` (`flow.rs:613`); MIS-0003 milestone 1
