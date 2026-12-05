+++
id = "NB-0223"
status = "fixed"
source = "test from scratch 2026-12-01, greet, SES-0009"
file = "crates/minifactory-cli/src/drive.rs"
commit = "09705e6"
kind = "defect"
actor = "normal use"
evidence = "seen in the session log: the merge round coder could not create fixes/1/ in the drive nor append to milestones/MIL-0004/notes.md; cause not established (the drive restored read-only for this phase, or the agent's allowed tools, which list no mkdir)"
disposition = "fixed by MIS-0071 at 3a80ce4"
+++

The coder of a merge round could not write its notes, so its ruling is only in the session log.
