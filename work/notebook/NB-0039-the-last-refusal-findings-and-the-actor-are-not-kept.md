+++
id = "NB-0039"
status = "open"
source = "MIS-0007 report"
file = "crates/minifactory-model/src/"
commit = "c91776c"
+++

The findings of the last refusal (round 3) are dropped when the mission goes to problem, and the actor is not recorded in the log. Both are listed in the report as not done.

The findings half is done by MIS-0050 (`422c241`, 2026-11-28): the not valid verdict that sends a mission to problem keeps its findings, read with `minifactory log`. The actor half (`Written-by:`) stays open.
