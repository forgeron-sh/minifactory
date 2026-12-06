+++
id = "NB-0197"
status = "fixed"
source = "MIS-0062 review 1, note 2"
file = "crates/minifactory-cli/src/read.rs"
commit = "c03c4ee"
kind = "design"
actor = "human"
evidence = "read the code"
disposition = "fixed by MIS-0115"
+++

Human `show` prints its field lines (`touches: …`, `lane: …`) dimmed as before, not as the aligned columns of the prototype.

Fixed by MIS-0115: the human `show` of a mission prints touches, lane, difficulty and model as one row each, the name dimmed in a column of the width of `difficulty` and two spaces, as the board of the DEC-0041 prototype does; the plain and JSON forms are unchanged. Other entity kinds keep their detail line.
