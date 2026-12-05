+++
id = "NB-0227"
status = "fixed"
source = "MIS-0072 review"
file = "crates/minifactory-cli/src/live.rs"
commit = "21379a7"
kind = "defect"
actor = "normal use"
evidence = "pty replay by the reviewer; read the code"
disposition = "fixed by MIS-0115"
+++

Three leftovers of MIS-0072: on a stop in the human form there is no blank line before the `✗ run … stopped` line (only a success gets it); the drive folder is fitted at session start only, so a human editing it between sessions after a reviewer finds it read-only; the fixer after a reviewer is covered by the coder's code path, not by a run test of its own. The one-line `pub use` added to minifactory-store/src/lib.rs outside the touches is ratified by the supervisor.

Second and third points fixed by MIS-0115: `run` gives the drive folders it made read-only back to writable when its session ends, and a fixer launched after a reviewer has a run test of its own.

First point fixed by MIS-0115: a stop in the human form has one blank line before its `✗` line (`Screen::stop`).
