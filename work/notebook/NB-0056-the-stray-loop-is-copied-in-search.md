+++
id = "NB-0056"
status = "open"
source = "MIS-0011 review 1, note 2"
file = "crates/minifactory-cli/src/search.rs"
commit = "ede90ae"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`search.rs` `searched` repeats the stray-collecting loop of `read.rs` `listed` (listing strays, `is_about_content` errors pushed as strays, `Ok(None)` skipped). `read.rs` was outside `touches`, so the coder copied it, as the mission asked. The two can drift: a new stray kind handled in one only. Reported by the coder.

A later mission touching both files would move the loop to `shown.rs` and call it from both: one function, no behaviour change.
