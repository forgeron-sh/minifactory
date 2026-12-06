+++
id = "NB-0231"
status = "obsolete"
source = "MIS-0077 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/notes.rs"
commit = "fd925ef"
kind = "trap"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0093"
+++

The code commit fd925ef removed an assertion from `a_move_on_a_note_already_past_it_is_refused` that the tests commit 400bb66 had written: a reviewer with no session writing at the project scope was expected to exit 3. The code exits 1 ("MINIFACTORY_SESSION is not set"), as `question ask` does and checklist line 5 asks, so the expectation was wrong. No existing test was weakened, but a test rewritten in the code commit is a pattern a reviewer must read for; the report did not mention it.

A coder's report could list any change to its own tests made in the code commit. Process only.
