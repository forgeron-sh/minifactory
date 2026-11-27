+++
id = "NB-0101"
status = "fixed"
source = "MIS-0029 review 1, note 2"
file = "crates/minifactory-cli/src/checks.rs"
commit = "120175d"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Two reporting inaccuracies, both from the coder's rulings. An interrupted check that exited 0 shows `"code":1` in the JSON, the code of `checks` and not the check's. A wait or stop error after a successful spawn is reported as `not started`, because `session::spawn_and_wait` does not tell a spawn error from a wait error. Reproduced for the first with a check that traps INT and exits 0: `{"code":1,...,"result":"interrupted"}`.

A later mission could split the error in `session.rs` and give `Interrupted` the real code next to the exit code (small).

Changed by MIS-0036: the code is now the signal's (130 for INT), still not the check's own; stays open.

Fixed by MIS-0047 (`83aa2a6 and 6d9d801`, valid at review 1, 2026-11-27).
