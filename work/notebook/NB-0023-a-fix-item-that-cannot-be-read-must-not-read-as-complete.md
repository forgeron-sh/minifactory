+++
id = "NB-0023"
status = "open"
source = "MIS-0005 review 4"
file = "crates/minifactory-store/src/transport.rs"
commit = "eaa33c4"
+++

A mission's own fix item whose latest commit becomes unreadable drops out of its board silently, and the flow then advances past it (MIS-0001 reaches Review with FIX-0002 never done). Before round 3 this failed loudly. A board whose own items cannot all be read must not read as complete. Fix in or before MIS-0007, which writes.
