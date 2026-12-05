+++
id = "NB-0327"
status = "open"
source = "MIS-0105 review 1"
file = "crates/minifactory-cli/src/view.rs"
commit = "6a00a31"
kind = "trap"
actor = "normal use"
evidence = "read in the code"
disposition = "none"
+++

The default body of `Input::paced` is `let _ = frame;`. It breaks no rule (`frame` is not a fallible result), but a `_frame` parameter says the same without a statement that looks like the banned pattern.
