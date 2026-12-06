+++
id = "NB-0250"
status = "fixed"
source = "MIS-0084 review 1, note 1"
file = "crates/minifactory-cli/src/shown.rs"
commit = "e3adba8"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "MIS-0093"
+++

`show <QST-ID> --json` of a question at an initiative gives `"mission":"INI-0001"`, while `question ask --json` of the same question gives `"mission":null` and `"scope":"INI-0001"`. Milestone 3 asks for exactly this, so it is no finding; it widens NB-0242 (the `mission` field of `show` holding `project`) to a field that now also holds an initiative identifier.

A later mission settles the JSON of `show` of a question with NB-0242: `mission` null or an `MIS-ID`, `scope` the scope; small.
