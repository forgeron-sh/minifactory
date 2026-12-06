+++
id = "NB-0122"
status = "fixed"
source = "MIS-0032 review 3, note 1"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "c1d10f1"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

Even with a check right before `spawn_and_wait`, a signal that lands between that check and the fork is not seen by the new `run`: it was sent to the group before the child existed. The window is then microseconds (1 launch in 270 under stress, and that one started before the signal). Closing it fully means forwarding a signal the watch saw to the child after the spawn, which `spawn_and_wait` in `session.rs` does not offer.

A later mission on `session.rs` could let the caller forward a raised flag to the child. Small.

Fixed by MIS-0036 (valid at review 2, 2026-11-26).
