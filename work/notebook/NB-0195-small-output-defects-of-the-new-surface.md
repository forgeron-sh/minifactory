+++
id = "NB-0195"
status = "open"
source = "MIS-0061 review 1 and 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "bb2c1a2"
kind = "defect"
actor = "human"
evidence = "reproduced"
disposition = "none"
+++

Small output defects: `run` with no identifier loses the argument's name in its usage error; `run --dry-run` of a merged mission says it would merge; `list --mission` on an unknown mission prints "no sessions" and exits 0. In `view/model.rs`, the doc of `detail` says both details are the commands' own output, but a mission's is only the board part of `show`, and the line is over 100 columns.
