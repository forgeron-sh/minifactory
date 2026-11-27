+++
id = "NB-0149"
status = "open"
source = "MIS-0043 review 1"
file = "crates/minifactory-cli/src/overview/screen.rs"
commit = "6b015b0"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`overview::screen` repeats `view::run`'s panic hook and `session::Watch` setup. One shared helper would keep the two terminal paths from drifting; cheap.
