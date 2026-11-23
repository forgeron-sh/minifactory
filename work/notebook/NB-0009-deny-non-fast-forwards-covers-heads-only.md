+++
id = "NB-0009"
status = "open"
source = "MIS-0003 review"
file = "crates/minifactory-store/tests/store/sync.rs"
commit = "fe54151"
+++

`receive.denyNonFastForwards` covers `refs/heads/` only. A stock authority, GitHub included, accepts a forced push of `refs/minifactory/*`. What protects these refs is a client that never forces, plus the authority's compare-and-swap against the value it advertised.
