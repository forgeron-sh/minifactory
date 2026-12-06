+++
id = "NB-0105"
status = "fixed"
source = "MIS-0027 review 2, note 1"
file = "crates/minifactory-store/src/transport.rs"
commit = "c110104"
kind = "risk"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

When `run` gives up on its last push and exits, the `git push` process it started goes on. Since `cb3676b` it sends the refs it read at its start, and no lock is left. If a human cleans a drive in that window and the drive's content had not reached the authority, the abandoned process creates the content there after the clean reported success, as in finding 1 of review 2. A fix inside `Store::push` cannot cover it, since the thread that would check after the push ends with `run`. The mission's accepted risk says the abandoned process "may finish or fail on its own"; read literally, it does not cover a leak of cleaned content. The human decides whether it does.

Either accept it under the mission's risk, or a store mission that makes `push_clean` delete the content on the authority whether or not its fetch saw it (as NB-0074 proposes); small.

Fixed by MIS-0033 (valid at review 1, 2026-11-26), commit 5ca98c6.
