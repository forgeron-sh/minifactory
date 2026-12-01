+++
id = "NB-0222"
status = "open"
source = "MIS-0069 review"
file = "crates/minifactory-cli/src/run.rs"
commit = "babeda0"
kind = "risk"
actor = "normal use"
evidence = "read the code: the round-3 fixer is guessed as a fixer session that resumed nothing while the mission is at the last round"
disposition = "later; recording the round on the session (a model change) settles it, and the shared deadline's Option<Option<Instant>> would read better as a small enum"
+++

A session does not record its round. When a merge round follows round 3, a fresh fallback of a round 1 or 2 fixer can be left out of the lineage, and an older coder-lineage session is resumed instead.
