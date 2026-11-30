+++
id = "NB-0203"
status = "open"
source = "MIS-0063 review 1, candidate 2"
file = "crates/minifactory-cli/src/overview/model.rs"
commit = "62a5dda"
kind = "question"
actor = "human"
evidence = "read the code"
disposition = "none"
+++

The `waiting` count of a `view --all` line leaves out missions whose coder ended mid-way, which `view` now lists under NEEDS YOU, so the two counts can differ. The count is in the plain and JSON forms too.
