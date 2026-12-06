+++
id = "NB-0206"
status = "fixed"
source = "MIS-0060 review 1, candidate 3"
file = "crates/minifactory-cli/src/sync.rs"
commit = "a73dcc6"
kind = "design"
actor = "human"
evidence = "read the code"
disposition = "MIS-0095"
+++

`Named` has no log variant, so `sync` reports a diverged `refs/minifactory/logs/` ref with no fix line of its own.
