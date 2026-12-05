+++
id = "NB-0143"
status = "fixed"
source = "MIS-0040 review 1, note 2"
file = "crates/minifactory-cli/src/view.rs"
commit = "d15b082"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`Keys::next` and the real terminal wiring have no test in the suite: the signal path and `slices` are unit-tested, and the end-to-end TERM run is a manual `script(1)` run in the report, which I did not repeat. The mission allows this when a pty needs a new dependency.

A later mission would add a pty test if a dependency is accepted; medium.

Fixed by MIS-0041 (`e8bd03c`, valid at review 1, 2026-11-27).
