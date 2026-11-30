+++
id = "NB-0191"
status = "open"
source = "MIS-0061 review 1"
file = "crates/minifactory-cli/src/cli.rs"
commit = "bb2c1a2"
kind = "question"
actor = "human"
evidence = "read the code"
disposition = "none"
+++

The hidden `run <MIS-ID> --launch <ROLE>` form, kept as the session child of `run`, still lets a human launch one session by hand outside `--step`. Whether it should refuse a human caller is open.
