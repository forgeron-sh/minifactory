+++
id = "NB-0121"
status = "fixed"
source = "MIS-0032 review 2, note 2"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "ea0a78d"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The `SigIgn` parser in `orchestrate.rs` duplicates `ignored_signals` in `session.rs` (the fixer's own candidate). A later mission that touches `session.rs` can expose one reader and drop the copy. Small.

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): `orchestrate.rs:21, 694` uses `session::ignored_signals`; MIS-0036 milestone 1 (`a7ac07d`)
