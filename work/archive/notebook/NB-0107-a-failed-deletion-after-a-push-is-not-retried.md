+++
id = "NB-0107"
status = "fixed"
source = "MIS-0027 fix round 2, notebook candidate 1; review 3"
file = "crates/minifactory-store/src/transport.rs"
commit = "4a1e3fc"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

When `delete_cleaned_sent` cannot reach the authority (its `ls-remote` or deleting push fails), `Store::push` returns that error, ahead of the push's own result, and the cleaned content may stay on the authority. A later `Store::push` does not delete it: the snapshot leaves the cleaned content out, and `delete_cleaned_sent` only looks at contents that push sent. Only `sync` after a fetch does. In `run` this is one more push warning. When both the push and the deletion fail, the warning shows the deletion's error, not the push's.

The remedy NB-0074 proposes (`push_clean` deletes the content on the authority whether or not its fetch saw it) would not cover this either; a store mission that has `Store::push` also delete the authority's contents of locally cleaned drives would. Small.

Fixed by MIS-0033 (valid at review 1, 2026-11-26), commit 5ca98c6.
