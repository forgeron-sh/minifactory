+++
id = "NB-0222"
status = "fixed"
source = "MIS-0069 review"
file = "crates/minifactory-cli/src/run.rs"
commit = "babeda0"
kind = "risk"
actor = "normal use"
evidence = "read the code: the round-3 fixer is guessed as a fixer session that resumed nothing while the mission is at the last round"
disposition = "fixed by MIS-0115"
+++

A session does not record its round. When a merge round follows round 3, a fresh fallback of a round 1 or 2 fixer can be left out of the lineage, and an older coder-lineage session is resumed instead.

Fixed by MIS-0115: a session records the mission's round (`round`, set when it starts) and the coder's lineage counts a fixer by it. Sessions recorded before keep the guess, with its weakness.
