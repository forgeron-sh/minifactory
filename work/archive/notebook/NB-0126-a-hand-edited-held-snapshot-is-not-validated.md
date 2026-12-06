+++
id = "NB-0126"
status = "fixed"
source = "MIS-0034 review 1, note 1"
file = "crates/minifactory-model/src/progress.rs"
commit = "97aa614"
kind = "defect"
actor = "crafted"
evidence = "reproduced"
disposition = "none"
+++

`MissionSnapshot::validate` does not check that a snapshot is `held` exactly when it has a hold. A hand-edited ref with `held: None` in state `held` cannot be released, and one with `hold.from = Held` releases to `held` with no hold and is stuck. Scratch crate: `apply(Released)` returned `Ok((Held, false))`. Produced by editing a ref by hand; outside `touches` (`progress.rs`).

A later mission adds a `SnapshotIssue` for both cases and calls it from `validate`. Small.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
