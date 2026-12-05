+++
id = "NB-0201"
status = "fixed"
source = "MIS-0062 fix round 1"
file = "crates/minifactory-cli/src/live.rs"
commit = "c03c4ee"
kind = "design"
actor = "human"
evidence = "read the code"
disposition = "fixed by MIS-0115"
+++

The live screen redraws every 500 ms even when nothing changed; double-width characters count as one column when lines are cut, so a CJK line can still wrap; the pty trial of the screen is manual, not a test.

Fixed by MIS-0115: the screen does not write a frame equal to the last one drawn, and a line is cut by display columns (unicode-width), so a double-width line never passes the terminal's width. The pseudo-terminal trial is a test (run_screen.rs, MIS-0073 and MIS-0115).
