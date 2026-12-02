+++
id = "NB-0181"
status = "fixed"
source = "MIS-0056 review 1, note 2"
file = "crates/minifactory-store/src/merge.rs"
commit = "b69870c"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0095"
+++

On an unborn branch (`git checkout --orphan`) with a mission branch present, `branch_merged`'s `rev-parse --symbolic-full-name HEAD` fails: `overview` shows the project unreadable and `orchestrate` exits 1. Cheap: read HEAD with `symbolic-ref`, and treat an unborn base as "not merged".
