+++
id = "NB-0106"
status = "fixed"
source = "MIS-0027 fix round 1, notebook candidate 2"
file = "crates/minifactory-store/src/transport.rs"
commit = "cb3676b"
kind = "question"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

`Store::push` now fails before sending anything when a ref under `refs/minifactory/` cannot be read while it lists them. Before, git reported that ref during the push. The error still reaches `run`'s warning, but its text differs from `sync`'s for the same ref. No test covers it.

A test with a broken loose ref under `refs/minifactory/`, pushed by `run`; small.

Fixed by MIS-0045 (`65aa101`, valid at review 1, 2026-11-27).
