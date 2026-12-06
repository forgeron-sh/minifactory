+++
id = "NB-0137"
status = "fixed"
source = "MIS-0038 review 1"
file = "crates/minifactory-cli/src/view/model.rs"
commit = "899d615"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`inbox::gather` returns the entities it could not read (strays), and `inbox` prints them; the view drops them, so a store with an unreadable entity shows fewer waiting items in the view than `inbox` prints. A footer count would show them; cheap.

Fixed by MIS-0040 (valid at review 1, 2026-11-26).
