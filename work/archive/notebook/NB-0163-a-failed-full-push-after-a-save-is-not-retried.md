+++
id = "NB-0163"
status = "fixed"
source = "MIS-0048 review 1, note 2"
file = "crates/minifactory-cli/src/run.rs"
commit = "ebe76be"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

DEC-0020 says a push that fails after a save "is retried at the next heartbeat and at the end". Now the `saved` flag is taken when a push starts, so a full push that fails (an authority offline, or another ref diverged) is not repeated as a full push: the next heartbeat and the end push the session ref alone, and the drive's refs wait for `sync` or the next save. The mission lists the refusal as an accepted risk and the report says so; the text of DEC-0020 and the behaviour now differ.

A human decides: keep the flag until a full push succeeds (small change in `run/push.rs`), or amend DEC-0020.

Fixed by MIS-0049 (`23f4ee9`, valid at review 1, 2026-11-27).
