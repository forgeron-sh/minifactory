+++
id = "NB-0242"
status = "fixed"
source = "MIS-0080 review 1, note 3"
file = "crates/minifactory-cli/src/shown.rs"
commit = "3483f63"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0093"
+++

`show <QST-ID>` of a project-scope human question prints `mission project` and `session -`. Its JSON carries the strings `"mission":"project"` and `"session":"-"`, while the JSON of `question ask` gives `null` for both. A consumer of `show --json` must know `project` is not a mission identifier. The `scope` key already carries `project`. This is the coder's ruling; milestone 1 asks for the plain words, and the JSON of `show` is not specified.

A later mission could give `null` in `show --json` for both keys; small.
