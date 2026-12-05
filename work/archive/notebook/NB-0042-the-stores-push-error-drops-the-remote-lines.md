+++
id = "NB-0042"
status = "fixed"
source = "MIS-0009-review"
file = "crates/minifactory-store/src/transport.rs"
commit = "c1a4ae4"
+++

The reason of a refused push drops the lines that name its cause (remote: lines, porcelain stdout, plain stderr such as "No refs in common"). Keep them in the error. Own mission.

Fixed by MIS-0045 (`65aa101`, valid at review 1, 2026-11-27).
