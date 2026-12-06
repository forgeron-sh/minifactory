+++
id = "NB-0009"
status = "fixed"
source = "MIS-0003 review"
file = "crates/minifactory-store/tests/store/sync.rs"
commit = "fe54151"
+++

`receive.denyNonFastForwards` covers `refs/heads/` only. A stock authority, GitHub included, accepts a forced push of `refs/minifactory/*`. What protects these refs is a client that never forces, plus the authority's compare-and-swap against the value it advertised.

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): rule honoured: no push refspec carries `+` (`minifactory-store/src/transport.rs:620-624, 660-661`); the authority's compare-and-swap is tested (`tests/store/sync.rs`)
