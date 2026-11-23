+++
id = "NB-0048"
status = "open"
source = "MIS-0008-review"
file = "crates/minifactory-cli/src/drive.rs"
commit = "66cf5ba"
+++

For the human. Drive::for_mission makes only the coder and the fixer writers, so the save at review not-valid is skipped in silence when a reviewer runs it and only a human saves. DEC-0004 gives the reviewer the findings, so a decision should say whether the reviewer may write the mission drive.
