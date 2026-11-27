+++
id = "NB-0150"
status = "open"
source = "MIS-0043 review 1"
file = "crates/minifactory-cli/src/overview/screen.rs"
commit = "6b015b0"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`view::run`'s mapping of `Exit::Interrupt` to quit, and the raw-mode wiring in `overview::screen`, have no test through a real terminal. MIS-0041 added a pty test for `view` (rustix dev-dependency); the same harness could cover the overview's Ctrl-C confirmation and its signals.
