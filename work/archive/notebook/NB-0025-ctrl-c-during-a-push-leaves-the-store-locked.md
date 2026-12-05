+++
id = "NB-0025"
status = "fixed"
source = "MIS-0005 review 1, finding 3"
file = "crates/minifactory-store/src/lock.rs"
commit = "eaa33c4"
disposition = "MIS-0095, DEC-0053"
+++

Ctrl-C or SIGTERM during a push leaves minifactory.lock behind and the store reports Locked. The CLI must say which file to remove, and ideally release the lock on a signal. (MIS-0006.)
