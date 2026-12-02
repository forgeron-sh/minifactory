+++
id = "NB-0221"
status = "open"
source = "test from scratch 2026-12-01, greet"
file = "crates/minifactory-cli/src/live.rs"
commit = "9d24088"
kind = "defect"
actor = "normal use"
evidence = "seen: `carrying MIS-0002` followed by `MIS-0002  Farewell` twice"
disposition = "not reproduced by the MIS-0070 coder nor its reviewer (pty, 5 sizes, 206 columns, TERM=xterm-256color); the sequence with --step before run is untried; waiting on a full capture from the human"
+++

When `run` carries a second mission, the live screen prints its title line twice.
