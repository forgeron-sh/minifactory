+++
id = "NB-0226"
status = "open"
source = "MIS-0068 reviews 1 and 2"
file = "crates/minifactory-cli/src/view/model.rs"
commit = "11b4715"
kind = "risk"
actor = "maintainer"
evidence = "read the code"
disposition = "later"
+++

Two small design points of the placement rule: the NEEDS YOU count tells a mission from another waiting item by the `MIS-` prefix of the row id (a field on the waiting item would be sturdier), and a live session places a mission under RUNNING with no check that it belongs to the mission's current phase.
