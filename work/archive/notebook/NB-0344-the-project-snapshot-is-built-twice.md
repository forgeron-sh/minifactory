+++
id = "NB-0344"
status = "open"
source = "MIS-0122 fix round 1"
file = "crates/minifactory-cli/src/overview/screen.rs"
commit = "59db2a9"
kind = "debt"
priority = "low"
effort = "S"
+++

`Live` (the view of the starting repository) and `Opened` (a project opened from `view --all`) build the Project page's snapshot the same way, in two places; one helper would keep them from drifting.
