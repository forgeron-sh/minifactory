+++
id = "NB-0024"
status = "fixed"
source = "MIS-0005 review 1, finding 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "eaa33c4"
+++

fetch can flag a mission whose creation group is still being written by another clone. sync must treat this as a state to wait on, not as tampering. (MIS-0006.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `sync` says to sync again (`minifactory-cli/src/sync.rs:110-119`); MIS-0006 milestone 4
