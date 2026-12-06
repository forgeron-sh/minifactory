+++
id = "NB-0039"
status = "fixed"
source = "MIS-0007 report"
file = "crates/minifactory-model/src/"
commit = "d13c7e0"
+++

The findings of the last refusal (round 3) are dropped when the mission goes to problem, and the actor is not recorded in the log. Both are listed in the report as not done.

The findings half is done by MIS-0050 (`422c241`, 2026-11-28): the not valid verdict that sends a mission to problem keeps its findings, read with `minifactory log`. The actor half (`Written-by:`) stays open.

The actor half is fixed by MIS-0055 (`6df7e91`, `d13c7e0`, valid at review 1, 2026-11-28): every store commit carries `Written-by:` (a drive save keeps `Saved-by:`), and `log` shows the actor. The note is fixed.
