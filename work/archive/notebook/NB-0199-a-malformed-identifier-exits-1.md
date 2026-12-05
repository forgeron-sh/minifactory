+++
id = "NB-0199"
status = "fixed"
source = "MIS-0062 review 1, note 4"
file = "crates/minifactory-cli/src/shown.rs"
commit = "c03c4ee"
kind = "question"
actor = "human"
evidence = "reproduced"
disposition = "fixed by MIS-0114, as DEC-0053 decided"
+++

`show nonsense` exits 1, not 2: is a malformed identifier a usage error? Also the line `no drive named notebook` of `notebook` is in no documented keyword list.
