+++
id = "NB-0178"
status = "open"
source = "demo rehearsal 2026-11-28"
file = "crates/minifactory-cli/src/decision.rs"
commit = "d9bb6c2"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

After `decision accept` or `mission ready`, the authority sees nothing until `sync`. Sessions push their own records (DEC-0020); human gates do not. A second clone, or `orchestrate` on another machine, does not see a ready mission until the human syncs. Either document it in the guide, or have the human gates push.
