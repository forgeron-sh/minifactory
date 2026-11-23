+++
id = "NB-0045"
status = "open"
source = "MIS-0008-review"
file = "crates/minifactory-store/src/drive.rs"
commit = "66cf5ba"
+++

The store checks that the mission names the drive, not that the drive is Drive::for_mission: a free layout with the reviewer as only writer was accepted. Only the CLI builds the right drive.
