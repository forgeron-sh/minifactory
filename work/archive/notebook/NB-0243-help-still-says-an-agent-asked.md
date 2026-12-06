+++
id = "NB-0243"
status = "fixed"
source = "MIS-0080 review 1, note 4"
file = "crates/minifactory-cli/src/help.rs"
commit = "3483f63"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0093"
+++

`minifactory --help` still lists `answer  Answer a question an agent asked` (`help.rs:31`). After this mission the human asks too. `answer --help` was updated in `cli.rs`; `help.rs` is outside `touches`, so the coder could not change it.

One string in a later mission that touches `help.rs`; trivial.
