+++
id = "NB-0237"
status = "fixed"
source = "MIS-0078 review 1"
file = "crates/minifactory-cli/src/read.rs"
commit = "27f7f01"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "MIS-0093"
+++

`show` prints a note's claims leaf by leaf; two claims print `claims by coder` twice with no separator (from the MIS-0078 coder's report, not reproduced).

A later mission gives each claim its own line; small.
