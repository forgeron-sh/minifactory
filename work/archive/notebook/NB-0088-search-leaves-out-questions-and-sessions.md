+++
id = "NB-0088"
status = "fixed"
fixed_by = "3604b09, MIS-0026"
source = "MIS-0022 review 1, note 1"
file = "crates/minifactory-cli/src/search.rs"
commit = "346325e"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

`search <TEXT>` with no `--type` reads five kinds and leaves out sessions and questions, so a human looking for a question's text finds nothing: `search q3` prints `No match for "q3"`, while `search q3 --type questions` finds QST-0001. The mission does not mention search, so no line is false. Raised by the coder too.

Add `Question` (and perhaps `Session`) to the default kinds of `search`: a few lines and one test.
