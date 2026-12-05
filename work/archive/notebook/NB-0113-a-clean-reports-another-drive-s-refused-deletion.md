+++
id = "NB-0113"
status = "fixed"
source = "MIS-0033 review 1, note 1"
file = "crates/minifactory-store/src/transport.rs"
commit = "5ca98c6"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`push_clean` now deletes on the authority the content of every cleaned drive, in one atomic push, as the mission asks. If the authority refuses the deletion of another cleaned drive's content, a clean of this drive reports `CleanNotPushed` with `sent: true` for a refusal that is not about this drive; its event is already on the authority and the content ref stays here.

A later mission could delete this drive's content alone first, then the rest; small.

Fixed by MIS-0045 (`65aa101`, valid at review 1, 2026-11-27).
