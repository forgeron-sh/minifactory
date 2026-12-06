+++
id = "NB-0006"
status = "fixed"
source = "MIS-0002 review"
file = "crates/minifactory-model/src/flow.rs"
commit = "f8b02a1"
+++

When a transition spans several entities, the function that applies groups read back from storage should refuse a group that leaves the model in a state only the missing half could exit. Otherwise a non-atomic write leaves the flow stuck. (Addressed by MIS-0003 milestone 1.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `Board::flow_issue` and `FlowIssue` (`minifactory-model/src/flow.rs:535-685`); MIS-0003 milestone 1
