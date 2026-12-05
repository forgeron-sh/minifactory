+++
id = "NB-0054"
status = "fixed"
fixed_by = "eeb1c49, MIS-0014"
source = "MIS-0010 review"
file = "crates/minifactory-cli/src/run.rs"
commit = "5801df7"
+++

Round 2 notes on the timeout check: the too-large message says a few centuries where the real limit is about 292 billion years minus the uptime; the clock check runs before the mission and the turn are read, so with an absurd timeout a wrong role or unknown mission gets the timeout refusal first; the deadline starts before the store and config are read; the grace overflow branch has no test.
