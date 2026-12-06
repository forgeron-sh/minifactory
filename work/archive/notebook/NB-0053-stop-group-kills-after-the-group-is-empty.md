+++
id = "NB-0053"
status = "fixed"
fixed_by = "4e20556, MIS-0014"
source = "MIS-0010 review"
file = "crates/minifactory-cli/src/session.rs"
commit = "5801df7"
+++

After the group is found empty, stop_group still sends KILL to the pgid. Harmless unless the pgid is reused in that instant; skipping KILL on ESRCH removes the window. Also, a session that exits 124 by itself cannot be told from a timeout by its exit code alone.
