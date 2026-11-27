+++
id = "NB-0030"
status = "fixed"
source = "MIS-0006 review"
file = "crates/minifactory-model/src/"
commit = "d858806"
+++

DEC-0010 removed the distinction, but `Role` still parses `human via mcp`. Remove it in a mission that touches the model.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
