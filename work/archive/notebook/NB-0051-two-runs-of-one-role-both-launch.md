+++
id = "NB-0051"
status = "fixed"
fixed_by = "731ca7c, MIS-0021"
source = "MIS-0010 review"
file = "crates/minifactory-cli/src/run.rs"
commit = "5801df7"
+++

Two run of the same role on the same mission both launch, and a launch changes no state. Whether run should refuse a second live session is open, and needs a record of the launch (an event or a lease).
