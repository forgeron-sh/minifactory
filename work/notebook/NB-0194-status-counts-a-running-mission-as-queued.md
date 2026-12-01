+++
id = "NB-0194"
status = "fixed"
source = "MIS-0061 review 1"
file = "crates/minifactory-cli/src/inbox.rs"
commit = "bb2c1a2"
kind = "defect"
actor = "human"
evidence = "reproduced"
disposition = "fixed by MIS-0065 at 9d74630"
+++

`status` prints "1 running, 1 queued" for one running mission: a running mission is counted in the queue too, as `view` does.
