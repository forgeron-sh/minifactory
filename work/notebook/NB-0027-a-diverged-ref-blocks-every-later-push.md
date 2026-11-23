+++
id = "NB-0027"
status = "open"
source = "MIS-0005 review 1, finding 6"
file = "crates/minifactory-store/src/transport.rs"
commit = "eaa33c4"
+++

A diverged ref blocks every later push of its clone, since the push is atomic, and counters diverge whenever two clones allocate between syncs. sync must fetch before it allocates and must name the diverged ref. (MIS-0006.)
