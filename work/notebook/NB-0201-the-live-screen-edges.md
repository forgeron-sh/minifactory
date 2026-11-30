+++
id = "NB-0201"
status = "open"
source = "MIS-0062 fix round 1"
file = "crates/minifactory-cli/src/live.rs"
commit = "c03c4ee"
kind = "design"
actor = "human"
evidence = "read the code"
disposition = "none"
+++

The live screen redraws every 500 ms even when nothing changed; double-width characters count as one column when lines are cut, so a CJK line can still wrap; the pty trial of the screen is manual, not a test.
