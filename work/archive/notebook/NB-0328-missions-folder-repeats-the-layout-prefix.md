+++
id = "NB-0328"
status = "open"
source = "MIS-0094 review 1"
file = "crates/minifactory-cli/src/initiative.rs"
commit = "764cd38"
kind = "design"
actor = "normal use"
evidence = "read in the code"
disposition = "none"
+++

`MISSIONS_FOLDER` in `initiative.rs` repeats the folder name that `layout::prefix(EntityKind::Mission)` already gives. A change of layout would leave `is_mission_ref` behind; reading the prefix from `layout` removes the copy.
