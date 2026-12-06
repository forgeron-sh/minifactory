+++
id = "NB-0104"
status = "fixed"
source = "MIS-0027 review 1, note 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "ea00700"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Recorder::write` now appends heartbeats and the end with `Store::append`, without the store lock, so it never waits for a push. That fits `lock.rs`'s rule, which reserves the lock for writes of several refs and for sends. But `run` is now the only command that writes a record outside a `Writer`. A later rule that every write takes the lock would undo the fix for NB-0083 without a test failing on it.

If the convention should last, a decision on which writes need the lock; small.

Fixed by MIS-0052 (`20c44bb`, `ea00700`, valid at review 1, 2026-11-28): a store test and a binary test fail if `Store::append` takes the lock.
