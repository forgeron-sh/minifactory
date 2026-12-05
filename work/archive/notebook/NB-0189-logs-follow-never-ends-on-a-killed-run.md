+++
id = "NB-0189"
status = "fixed"
source = "MIS-0059 review 1, candidate 3"
file = "crates/minifactory-cli/src/logs.rs"
commit = "79136b9"
kind = "question"
actor = "human"
evidence = "read the code"
disposition = "fixed by MIS-0115, DEC-0053"
+++

`logs -f` stops when the session has an end recorded. A session whose `run` was killed has none until it is marked lost, so `logs -f` on it never ends. It could also stop on a stale heartbeat.

Fixed by MIS-0115 (DEC-0053): `logs -f` stops on an ended or lost session, and on a stale one with one warning. It reads and never writes, so the session is not recorded lost.
