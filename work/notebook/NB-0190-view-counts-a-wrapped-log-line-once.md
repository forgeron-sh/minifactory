+++
id = "NB-0190"
status = "open"
source = "MIS-0059 review 1, candidate 4"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "79136b9"
kind = "design"
actor = "human"
evidence = "read the code"
disposition = "none"
+++

`view` keeps as many log lines as the panel has rows, counting a wrapped line once, so a long line pushes the newest lines out of sight. The trim belongs where the detail is laid out (`app.rs`), which was outside the mission's touches.
