+++
id = "NB-0337"
status = "open"
source = "MIS-0114 review 1"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "0b3822d"
kind = "design"
actor = "normal use"
evidence = "read in the code"
disposition = "none"
+++

The `already-merged` lines, plain and human, are written in `orchestrate.rs` and again in `merge.rs`; MIS-0114 could not reuse `merge::already_merged` because `merge.rs` was outside its touches. Exposing them from `merge.rs` keeps one wording.
