+++
id = "NB-0026"
status = "fixed"
source = "MIS-0005 review 1, finding 4"
file = "crates/minifactory-store/src/transport.rs"
commit = "eaa33c4"
+++

A junk ref that readers skip can still block writes, and push spreads it to the authority. sync must report it and must not push it silently. (MIS-0006.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `sync` reports junk refs with their `update-ref -d` (`minifactory-cli/src/sync.rs:130-137`); MIS-0006
