+++
id = "NB-0006"
status = "open"
source = "MIS-0002 review"
file = "crates/minifactory-model/src/flow.rs"
commit = "f8b02a1"
+++

When a transition spans several entities, the function that applies groups read back from storage should refuse a group that leaves the model in a state only the missing half could exit. Otherwise a non-atomic write leaves the flow stuck. (Addressed by MIS-0003 milestone 1.)
