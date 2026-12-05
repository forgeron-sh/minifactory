+++
id = "NB-0067"
status = "fixed"
source = "MIS-0017 review 1, note 1"
file = "crates/minifactory-cli/src/agents.rs"
commit = "8c9a2ef"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The loop that lists decisions, reads each one and collects strays now exists three times: `read.rs` `listed`, `search.rs` `searched`, `agents.rs` `decisions` (the coder's own candidate). A change to stray handling must be made in three places. Not a defect today.

A later mission moves it into one helper in `shown.rs` or `read.rs` used by the three commands; small, cheap.

Fixed by MIS-0046 (`511827a`, valid at review 1, 2026-11-27).
