+++
id = "NB-0128"
status = "fixed"
source = "MIS-0035 review 1, note 1"
file = "crates/minifactory-cli/src/orchestrate.rs"
commit = "b29528a"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

In the queue run, a Ctrl-C that lands after a mission's own stop has been read in `carry` (the `interrupted` check) but before `mission::hold` returns still holds that mission; the run then ends and nothing later starts. Under stress (review 1, `notes/reviews/round-1/stress.txt`), 74 of 216 runs with a signal sent as an unmoving coder ended: 73 during the hold's write, 1 between the check and the hold. The hold is the stop's, not the interrupt's, and is reported truthfully; the mission's line "an interrupt … nothing held", read literally, is false for these. A human decides whether a hold already decided finishes (as a merge under way does, NB-0120).

If it should not: check `watch.raised()` again just before `mission::hold`, which leaves only the in-process write. Small.

Fixed by MIS-0036 (valid at review 2, 2026-11-26).
