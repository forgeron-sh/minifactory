+++
id = "NB-0075"
status = "fixed"
source = "MIS-0018 review 1, note 3 (coder's report)"
file = "crates/minifactory-cli/src/drive.rs"
commit = "3e3b621"
kind = "defect"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

`minifactory drive status` on a cleaned drive does not say it was cleaned and compares the folder against a head that no longer exists. The mission does not name `status`, so it is outside the checklist.

A later mission adds the cleaned time to `drive status` text and JSON; small.

Fixed by MIS-0046 (`913ff2b`, valid at review 1, 2026-11-27).
