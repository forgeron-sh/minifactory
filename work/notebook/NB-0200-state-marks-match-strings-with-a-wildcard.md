+++
id = "NB-0200"
status = "open"
source = "MIS-0062 review 1, note 5"
file = "crates/minifactory-cli/src/ui.rs"
commit = "c03c4ee"
kind = "risk"
actor = "normal use"
evidence = "read the code"
disposition = "none"
+++

`ui::mark` and `kind_word` match state names as strings with a `_` arm, so a new state silently gets `○`. Matching the state enums exhaustively would make a new state a compile error.
