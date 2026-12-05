+++
id = "NB-0027"
status = "fixed"
source = "MIS-0005 review 1, finding 6"
file = "crates/minifactory-store/src/transport.rs"
commit = "eaa33c4"
+++

A diverged ref blocks every later push of its clone, since the push is atomic, and counters diverge whenever two clones allocate between syncs. sync must fetch before it allocates and must name the diverged ref. (MIS-0006.)

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `exchange` fetches before it pushes and names each diverged ref with its fix (`transport.rs` `exchange`, `sync.rs:94-96, 180-220`); MIS-0006
