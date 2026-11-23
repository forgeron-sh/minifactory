+++
id = "NB-0024"
status = "open"
source = "MIS-0005 review 1, finding 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "eaa33c4"
+++

fetch can flag a mission whose creation group is still being written by another clone. sync must treat this as a state to wait on, not as tampering. (MIS-0006.)
