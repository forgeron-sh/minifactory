+++
id = "NB-0159"
status = "open"
source = "MIS-0047 review 1, note 1"
file = "crates/minifactory-cli/src/run.rs"
commit = "5ccc9eb"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`const UNSAVED_SHOWN` was inserted between the doc comment of `struct Recorder` and the struct (`run.rs:1168-1171`). The last doc line of `Recorder` is now "How many unsaved paths the warning names." and the const carries the whole `Recorder` paragraph; `Recorder` has no doc. Found by reading the diff; it breaks no test and no lint. It does not make a mission line false, so it does not block.

A later mission moves the const above the doc comment (one hunk, cheap).
