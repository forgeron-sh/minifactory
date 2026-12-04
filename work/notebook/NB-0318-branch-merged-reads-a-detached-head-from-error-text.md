+++
id = "NB-0318"
status = "open"
source = "MIS-0095 review 1, note 4 (the coder's candidate)"
file = "crates/minifactory-store/src/merge.rs"
commit = "a554c8b"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`branch_merged` recognises a detached HEAD by `StoreError::Rejected` whose `reason` equals the text "no output", the fallback that `transport::reason()` gives when `git symbolic-ref -q HEAD` exits 1 with nothing on stderr. If that fallback text changes, a detached HEAD becomes an error of `branch_merged`; the existing detached-HEAD test would catch it.

A typed outcome for "git exited 1 quietly" in `git_output`, or a check of HEAD's file before calling git. Small.
