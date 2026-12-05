+++
id = "NB-0205"
status = "fixed"
source = "MIS-0060 review 1, candidate 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "a73dcc6"
kind = "design"
actor = "human"
evidence = "reproduced"
disposition = "fixed by MIS-0066 at 96907a9 (DEC-0044)"
+++

A session's log is kept in the store just after its end is recorded, not before as MIS-0060 asked, because the end waits on the store lock (DEC-0034). A reader can see an ended session with no log yet, and for good if `run` is killed between the two writes. Whether the end and the log should be one write is a decision to take.
