+++
id = "NB-0021"
status = "fixed"
source = "MIS-0005 reviews 2 to 4"
file = "crates/minifactory-store/src/read.rs"
commit = "eaa33c4"
+++

Decide what a ref is by its identity (the entity its state names), not by whether its state parses as the folder's type. Classify every ref before reading it: an unreadable ref is set aside and reported, and must never stop another entity's board. Review 4 still found two unclassified kinds (a gitlink event.json or state.json, and a state of the ref's own entity that parses but does not validate). Accepted as is on a human's decision: both need a crafted commit.

Fixed at the notebook triage of 2026-11-27 (`work/notebook/TRIAGE-2026-11-27.md`): refs classified by identity and unreadable ones set aside as strays (`minifactory-store/src/read.rs`, `tests/store/unreadable.rs`); MIS-0005, MIS-0008. The two crafted-commit cases the note names were accepted by a human
