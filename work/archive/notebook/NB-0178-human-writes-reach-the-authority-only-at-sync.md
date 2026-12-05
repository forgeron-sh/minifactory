+++
id = "NB-0178"
status = "fixed"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/decision.rs"
commit = "b69870c"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

After `decision accept` or `mission ready`, the authority sees nothing until `sync`. Sessions push their own records (DEC-0020); human gates do not. A second clone, or `orchestrate` on another machine, does not see a ready mission until the human syncs. Either document it in the guide, or have the human gates push.

Fixed by MIS-0056 (head `b69870c`, valid at review 1, 2026-11-28; commits listed in its review.md).
