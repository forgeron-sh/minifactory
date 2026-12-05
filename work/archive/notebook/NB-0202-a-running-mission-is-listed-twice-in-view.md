+++
id = "NB-0202"
status = "fixed"
source = "MIS-0063 review 1, candidate 1"
file = "crates/minifactory-cli/src/view/model.rs"
commit = "62a5dda"
kind = "defect"
actor = "human"
evidence = "reproduced"
disposition = "fixed by MIS-0065 at 9d74630"
+++

A mission with a live session shows under RUNNING and again under QUEUED in `view`, since orchestrate's queue still holds it; the base binary did the same. Same root as NB-0194 (`status` counts it twice). Showing it once changes what `view` shows, so it waits for a human ruling.
