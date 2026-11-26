+++
id = "NB-0121"
status = "open"
source = "MIS-0032 review 2, note 2"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "ea0a78d"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The `SigIgn` parser in `orchestrate.rs` duplicates `ignored_signals` in `session.rs` (the fixer's own candidate). A later mission that touches `session.rs` can expose one reader and drop the copy. Small.
