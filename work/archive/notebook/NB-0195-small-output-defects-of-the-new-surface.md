+++
id = "NB-0195"
status = "fixed"
source = "MIS-0061 review 1 and 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "bb2c1a2"
kind = "defect"
actor = "human"
evidence = "reproduced"
disposition = "fixed by MIS-0114; the last point was already settled"
+++

Small output defects: `run` with no identifier loses the argument's name in its usage error; `run --dry-run` of a merged mission says it would merge; `list --mission` on an unknown mission prints "no sessions" and exits 0. In `view/model.rs`, the doc of `detail` says both details are the commands' own output, but a mission's is only the board part of `show`, and the line is over 100 columns.

Settled: the last point (the doc of `detail`) was already rewritten before MIS-0114, which fixed the others; the over-long first line in `view/model.rs` is left to MIS-0105.
