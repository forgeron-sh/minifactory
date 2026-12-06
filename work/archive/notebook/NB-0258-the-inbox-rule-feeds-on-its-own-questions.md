+++
id = "NB-0258"
status = "fixed"
source = "MIS-0088 review 1, note 2"
file = "crates/minifactory-cli/src/rules.rs"
commit = "cc16c7d"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "fixed by MIS-0094 (DEC-0053)"
+++

The inbox entry a rule writes is an open, non-blocking question, so the same inbox rule selects it once enough missions are done after it. `taken` only excludes notes that an open entry links, and an entry does not link itself. Reproduced: a rule with `types = ["question"]`, `blocking = false` and `missions_since = 1`, then three missions taken to `review valid` one after the other, gives QST-0002 linking QST-0001, QST-0003 linking QST-0002 and QST-0004 linking QST-0003. With DEC-0050's example (`missions_since = 10`), an unanswered entry adds a new one every ten missions. Each set is different, so "once per set" holds. The selection was settled in MIS-0087, which this mission puts out of scope.

A later mission would leave entities that carry a `rule` out of the facts in `rules.rs`, or out of the selection in the model (a few lines and one test). That is for the human to decide.
