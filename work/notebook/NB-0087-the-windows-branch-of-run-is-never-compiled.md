+++
id = "NB-0087"
status = "open"
source = "MIS-0021 review 1, note 5"
file = "crates/minifactory-cli/src/session.rs"
commit = "dae99e1"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The Windows branch of `spawn_and_wait` (with `tick`) and of `host()` (`COMPUTERNAME`) was compiled neither by the coder nor by this review: there is no Windows target here.

A Windows CI job, or a cross `cargo check`.
