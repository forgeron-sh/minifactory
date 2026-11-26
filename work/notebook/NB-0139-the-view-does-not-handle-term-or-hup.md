+++
id = "NB-0139"
status = "fixed"
source = "MIS-0038 review 1"
file = "crates/minifactory-cli/src/view.rs"
commit = "899d615"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

SIGTERM and SIGHUP are not handled by `minifactory view`, so a terminal killed that way keeps the alternate screen until the shell resets it. DEC-0027 lists q and Ctrl-C only. A watch as in DEC-0026 would restore it; small.

Fixed by MIS-0040 (valid at review 1, 2026-11-26).
