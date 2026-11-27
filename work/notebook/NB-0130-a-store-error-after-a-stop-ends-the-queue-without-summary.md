+++
id = "NB-0130"
status = "fixed"
source = "MIS-0035 review 1, note 3"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "b29528a"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

In `carry`, a store that cannot be opened or read after a stop (`crate::init::open()?`, `shown::read(...)?`) ends the whole queue run with that error, without the per-mission summary and without holding the stopped mission; missions already merged are not listed. Loop errors before it are turned into holds, so this is the one path left.

Turn that error into a `NotHeld` fate with the reason and go on, as a failed hold already does. Small.

Fixed by MIS-0047 (`e5e463c`, valid at review 1, 2026-11-27).
