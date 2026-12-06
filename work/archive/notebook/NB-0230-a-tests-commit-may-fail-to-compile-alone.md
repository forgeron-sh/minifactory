+++
id = "NB-0230"
status = "obsolete"
source = "MIS-0074 review 1, note 2"
file = "crates/minifactory-model/src/note/tests.rs"
commit = "c282833"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0093"
+++

The tests commits of MIS-0074 do not compile alone (c282833: `cannot find type Role`), so they show a compile failure, not a run-time one. If the method wants a failing run before code, a mission should ask for stubs; otherwise the skill should say a compile failure counts.
