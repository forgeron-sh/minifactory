+++
id = "NB-0100"
status = "fixed"
source = "MIS-0029 review 1, note 1"
file = "crates/minifactory-cli/src/session.rs"
commit = "120175d"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`wait_until` tries the session first and polls again 20 ms later. If an INT, TERM or HUP arrives after the last `try_wait` and the session then ends within that window, the signal is caught and the flag is never read, so the session counts as `Exited` and the signal is lost. In `checks`, the next check would then start although the user pressed Ctrl-C. Not reproduced: the window is at most one poll per check, and the code is shared with `run`.

A later mission could read the flags once more after the session ends (a few lines in `session.rs`, which `run` also uses).

Fixed by MIS-0036 (valid at review 2, 2026-11-26).
