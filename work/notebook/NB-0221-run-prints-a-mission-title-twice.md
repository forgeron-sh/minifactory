+++
id = "NB-0221"
status = "open"
source = "test from scratch 2026-12-01, greet"
file = "crates/minifactory-cli/src/live.rs"
commit = "9d24088"
kind = "defect"
actor = "normal use"
evidence = "seen: `carrying MIS-0002` followed by `MIS-0002  Farewell` twice"
disposition = "later"
+++

When `run` carries a second mission, the live screen prints its title line twice.
