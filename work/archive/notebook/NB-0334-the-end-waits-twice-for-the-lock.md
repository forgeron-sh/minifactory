+++
id = "NB-0334"
status = "open"
source = "MIS-0113 review 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "88c1798"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

With the drive folder kept (the usual session), the NB-0213 scenario takes 21 s and prints two lock warnings, DRV-0002 not saved then the log not kept: the end waits for the store lock twice, 10 s each. The MIS-0113 test removes the drive folder to stay near 11 s. Whether the writes of the end share one deadline is for the human.
